use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::{
    distant_terrain::{streaming, DISTANT_TERRAIN},
    scene,
};

#[test]
fn end_texture_morph() {
    Diff::new(entry!(0x006f_f380, streaming::end_texture_morph(Ptr)))
        .family(&DISTANT_TERRAIN)
        .family(&scene::SCENE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let node = e.mem.alloc(0x58);
            let source = e.mem.alloc(0x30);
            let target = e.mem.alloc(0x100);
            let table = e.mem.alloc(0xf4);
            e.mem.set_u32(node + 0x10, source);
            e.mem.set_u32(node + 0x54, 0xaabb_ccff);
            e.mem
                .set_u32(source + 0x2c, if c.word(0) == 0 { 0 } else { target });
            e.mem.set_u32(target, table);
            e.mem.set_u32(table + 0xf0, 0x0321_0030);
            e.mem.set_u32(target + 0xf0, 0xffff_ffff);
            e.mem.set_u32(target + 0xf4, 0xffff_ffff);
            e.register_double(0x0321_0030, |_, _| Ret::default());
            vec![node]
        })
        .run()
        .assert_same();
}

#[test]
fn queue_objects() {
    Diff::new(entry!(0x006f_f4c0, streaming::queue_objects(Ptr)))
        .family_with_doubles(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let parent = e.mem.alloc(0x28);
            let root = e.mem.alloc(0x30);
            let child = e.mem.alloc(0x30);
            e.mem.set_u32(parent, 0x1234);
            e.mem.set_u32(parent + 0x24, 1);
            for node in [root, child] {
                e.mem.set_u32(node, parent);
                e.mem.set_u32(node + 4, 1);
                e.mem.set_u32(node + 8, 0x8000_ffff);
                e.mem.set_u32(node + 0x14, 0x9876);
            }
            e.mem.set_u32(root + 4, c.word(0));
            if c.word(1) == 0 {
                e.mem.set_u32(root + 0x14, 0);
            }
            e.mem.set_u32(root + 0x28, child);
            e.register_double(0x0059_bb30, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x24),
                ..Ret::default()
            });
            e.register_double(0x006f_6270, |_, _| Ret::default());
            vec![root]
        })
        .run()
        .assert_same();
}
fn tree_fixture(e: &mut engine_core::Engine, mode: u32) -> (u32, u32) {
    e.map(0x011d_8000, 4096);
    e.map(0x0120_2000, 4096);
    e.mem
        .set_u32(0x011d_8598, if mode == 0 { u32::MAX } else { mode });
    e.mem.set_u32(0x0120_2d98, 0x7654);
    let block = e.mem.alloc(0x4c);
    let owner = e.mem.alloc(4);
    let cell = e.mem.alloc(4);
    let task = e.mem.alloc(0x48);
    let table = e.mem.alloc(0x24);
    e.mem.set_u32(owner, cell);
    e.mem.set_u32(cell, 0x9876);
    e.mem.set_u32(task, table);
    e.mem.set_u32(table + 0x20, 0x0321_0040);
    if mode != 0 {
        e.mem.set_u32(block, task);
    }
    e.mem.set_u32(block + 0x48, 0xaabb_ccdd);
    for addr in [
        0x0052_8cb0,
        0x006f_9870,
        0x006f_9680,
        0x006f_96b0,
        0x0043_8660,
        0x0040_4eb0,
        0x0040_4ee0,
        0x0321_0040,
        0x006f_86e0,
        0x0084_54f0,
        0x0044_ac40,
        0x0043_8690,
        0x006f_9b80,
        0x006f_9940,
        0x006f_98a0,
        0x0044_cbf0,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: if mode == 0 { 0 } else { task },
        ..Ret::default()
    });
    e.register_double(0x006f_9360, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(0x006f_74f0, move |e, a| {
        // Isolate submission even for the allocation-failure path.
        e.mem.set_u32(a[0], if mode == 0 { task } else { a[1] });
        Ret::default()
    });
    (block, owner)
}
const TREE_CALLS: &[u32] = &[
    0x0052_8cb0,
    0x0043_8660,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0084_54f0,
    0x0044_ac40,
    0x0043_8690,
    0x0044_cbf0,
    0x0040_1000,
    0x006f_74f0,
];
#[test]
fn construct_tree_block() {
    Diff::new(entry!(0x006f_7540,streaming::construct_tree_block(Ptr,u32,u32,i16,i16)->Ptr))
        .family_with_doubles(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .goes_by_address(TREE_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0xffff, 0x8000, 0x7fff]),
        ])
        .setup(|e, c| {
            let (block, owner) = tree_fixture(e, c.word(0));
            vec![block, owner, 4, c.word(1), !c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_tree_block() {
    Diff::new(entry!(0x006f_76b0, streaming::destroy_tree_block(Ptr)))
        .family_with_doubles(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .goes_by_address(TREE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![tree_fixture(e, c.word(0)).0])
        .run()
        .assert_same();
}
#[test]
fn clear_hidden_trees() {
    Diff::new(entry!(0x006f_7780, streaming::clear_hidden_trees(Ptr)))
        .goes_by_address(TREE_CALLS)
        .setup(|e, _| vec![tree_fixture(e, 1).0])
        .run()
        .assert_same();
}
