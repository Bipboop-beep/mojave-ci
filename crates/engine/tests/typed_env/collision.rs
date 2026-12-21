use super::*;
use env::collision;

fn attachment(e: &mut Engine, owner: u32) -> u32 {
    let object = e.mem.alloc(20);
    let table = e.mem.alloc(0x90);
    e.mem.set_u32(object, table);
    e.mem.set_u32(object + 4, 2);
    e.mem.set_u32(object + 8, owner);
    e.mem.set_u32(table + 0x8c, 0x0f01_8100);
    e.register_double(0x0f01_8100, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    object
}
#[test]
fn set_collision() {
    Diff::new(entry!(0x0062_bc90, collision::set_collision(Ptr, Ptr)))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            super::view_tests::reference_counts(e);
            let node = e.mem.alloc(32);
            let object = attachment(e, if c.word(0) == 0 { node } else { 0 });
            if c.word(2) != 0 {
                e.mem.set_u32(node + 28, object);
            }
            let next = match c.word(1) {
                0 => 0,
                1 => object,
                _ => attachment(e, 0),
            };
            vec![node, next]
        })
        .run()
        .assert_same();
}

fn tree(e: &mut Engine, mode: u32) -> (u32, u32) {
    let root = e.mem.alloc(0xb0);
    let child = e.mem.alloc(0xb0);
    let table = e.mem.alloc(16);
    let slots = e.mem.alloc(8);
    e.mem.set_u32(root, table);
    e.mem.set_u32(child, table);
    e.mem.set_u32(root + 0xa0, slots);
    e.mem.set_u16(root + 0xa6, 2);
    e.mem.set_u32(slots + 4, child);
    e.mem.set_u32(table + 12, 0x0f01_8110);
    e.register_double(0x0f01_8110, move |_, a| {
        u32::from(a[0] == root && mode > 1).into_ret()
    });
    (if mode == 0 { 0 } else { root }, child)
}
#[test]
fn remove_havok() {
    Diff::new(entry!(0x0062_bc10, collision::remove_havok(Ptr)))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            super::view_tests::reference_counts(e);
            let (root, child) = tree(e, c.word(0));
            let object = attachment(e, child);
            if root != 0 && c.word(1) != 0 {
                e.mem.set_u32(root + 28, object);
            }
            e.mem.set_u32(child + 28, object);
            e.mem.set_u32(object + 4, 3);
            vec![root]
        })
        .run()
        .assert_same();
}

#[test]
fn inspect_havok() {
    Diff::new(entry!(0x0062_bd00, collision::inspect_havok(Ptr, Ptr, Ptr)))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
        .family(&engine_core::typed::leaf::LEAVES)
        .translation_calls_plainly(&[0x0065_3290])
        .goes_by_address(&[0x004a_e6a0])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 6, 10, 23]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            let (root, child) = tree(e, c.word(0));
            let table = e.mem.alloc(48);
            let object = e.mem.alloc(56);
            let holder = e.mem.alloc(12);
            let body = e.mem.alloc(12);
            let link = e.mem.alloc(20);
            let counts = e.mem.alloc(8);
            e.mem.set_u32(counts, u32::MAX);
            e.mem.set_u32(counts + 4, 7);
            e.mem.set_u32(table + 8, 0x0f01_8120);
            e.mem.set_u32(table + 4, 0x0f01_8124);
            e.mem.set_u32(table + 44, 0x0f01_8128);
            e.register_double(0x0f01_8120, |_, _| 0x0120_43f8u32.into_ret());
            e.register_double(0x0f01_8124, |_, _| 5u32.into_ret());
            e.register_double(0x0f01_8128, |_, _| 7u32.into_ret());
            e.mem.set_u32(link, table);
            e.mem.set_u32(link + 16, body);
            e.mem.set_u32(holder + 8, object);
            e.mem.set_u32(object, table);
            e.mem.set_u32(object + 12, c.word(1));
            e.mem.set_u32(object + 16, table);
            e.mem.set_u32(object + 52, object * c.word(2));
            e.register_double(0x004a_e6a0, move |_, a| {
                assert_eq!(a, [body]);
                holder.into_ret()
            });
            if root != 0 {
                e.mem.set_u32(root + 28, link);
            }
            e.mem.set_u32(child + 28, link);
            vec![root, counts, counts + 4 * c.word(3)]
        })
        .run()
        .assert_same();
}
