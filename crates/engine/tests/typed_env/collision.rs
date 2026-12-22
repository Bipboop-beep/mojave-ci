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

#[test]
fn local_point() {
    Diff::new(entry!(0x0062_bfb0,collision::local_point(Ptr,Ptr)->Ptr))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
        .family(&engine_typed::dispatch::DISPATCH)
        // The inverse transform calls these matrix helpers directly in the translation.
        .translation_calls_plainly(&[0x0047_6930, 0x0047_6980, 0x0047_69c0])
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[
            0x004b_5260,
            0x0043_7c10,
            0x00c8_d390,
            0x0045_8620,
            0x0047_6b70,
            0x0043_b300,
            0x00c8_d280,
            0x0046_1130,
            0x0052_4c40,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x8000_0000, 0x4040_0000, 0x7f80_1234]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let node = e.mem.alloc(0xb0);
            let out = e.mem.alloc(12);
            let link = e.mem.alloc(20);
            let body = e.mem.alloc(32);
            e.mem.set_u32(link + 8, if mode == 3 { 0 } else { node });
            e.mem.set_u32(link + 16, if mode == 1 { 0 } else { body });
            e.map(0x011f_4000, 4096);
            e.map(0x0104_e000, 4096);
            e.set_global(0x0104_e2b4, 0.55f32.to_bits());
            e.set_global(0x0104_e2b8, 0.45f32.to_bits());
            for i in 0..3 {
                e.mem.set_u32(0x011f_426c + 4 * i, 0x7f80_1000 + i);
            }
            e.register_double(0x004b_5260, move |_, a| {
                assert_eq!(a, [node]);
                if mode == 0 { 0 } else { link }.into_ret()
            });
            e.register_double(0x0043_7c10, |_, a| a[0].into_ret());
            let x = c.word(1);
            e.register_double(0x00c8_d390, move |e, a| {
                assert_eq!(a[0], body);
                for (i, bits) in [
                    x,
                    0xc080_0000,
                    0x3f80_0000,
                    0,
                    0x4110_0000,
                    0x40a0_0000,
                    0x4040_0000,
                ]
                .into_iter()
                .enumerate()
                {
                    e.mem.set_u32(a[1] + 4 * i as u32, bits);
                }
                Ret::default()
            });
            e.register_double(0x0045_8620, |e, a| {
                for i in [0, 4, 8] {
                    e.mem.set_u32(a[0] + i, e.mem.u32(a[1] + i));
                }
                a[0].into_ret()
            });
            e.register_double(0x0047_6b70, |_, a| {
                (f32::from_bits(a[0]) * 0.75 + f32::from_bits(a[1]) * 0.25).into_ret()
            });
            e.register_double(0x0043_b300, move |_, a| {
                assert_eq!(a, [0x0126_83c8, body]);
                (mode == 4).into_ret()
            });
            for address in [0x0056_ded0, 0x00c8_d280] {
                e.register_double(address, |_, _| Ret::default());
            }
            let world = e.mem.alloc(52);
            for offset in [0, 16, 32, 48] {
                e.mem.set_f32(world + offset, 1.0);
            }
            e.mem.set_f32(world + 36, 3.0);
            e.register_double(0x0046_1130, move |_, _| world.into_ret());
            e.register_double(0x0062_4ad0, move |e, a| {
                for offset in [0, 16, 32] {
                    e.mem.set_f32(a[0] + offset, 1.0);
                }
                e.mem.set_f32(a[0] + 36, 7.0);
                a[0].into_ret()
            });
            e.register_double(0x0052_4c40, |e, a| {
                for offset in [0, 4, 8] {
                    let result = e.mem.f32(a[0] + 36 + offset) + e.mem.f32(a[2] + offset);
                    e.mem.set_f32(a[1] + offset, result);
                }
                a[1].into_ret()
            });
            vec![out, node]
        })
        .goes_by_address(&[0x0056_ded0, 0x0062_4ad0])
        .run()
        .assert_same();
}

#[test]
fn explosion() {
    Diff::new(entry!(
        0x0062_b660,
        collision::explosion(Ptr, Ptr, f32, Ptr)
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family(&engine_typed::scripts::SCRIPTS)
    .family(&engine_typed::ai::AI)
    .translation_calls_plainly(&[
        0x0065_3290,
        0x0043_b560,
        0x0043_b540,
        0x0043_b5b0,
        0x0043_b5f0,
        0x0043_b5d0,
    ])
    .goes_by_address(&[0x0062_40b0, 0x0062_7920, 0x0056_0dc0, 0x0056_16d0])
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3, 6, 9, 10, u32::MAX]),
        Input::Of(&[1, 5, 7, 9, 12, 16, 17]),
        Input::Of(&[0x3f80_1234, 0x7f80_0123]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let source = e.mem.alloc(20);
        e.mem.set_u32(source + 16, c.word(1));
        let origin = e.mem.alloc(16);
        let root = e.mem.alloc(32);
        let child = e.mem.alloc(32);
        let children = e.mem.alloc(0xb0);
        let slots = e.mem.alloc(8);
        e.mem.set_u32(children + 0xa0, slots);
        e.mem.set_u16(children + 0xa6, 2);
        e.mem.set_u32(slots + 4, child);
        let table = e.mem.alloc(0xf4);
        let link = e.mem.alloc(20);
        let body = e.mem.alloc(12);
        let rigid = e.mem.alloc(0x200);
        e.mem.set_u32(link + 16, body);
        e.mem.set_u32(body + 8, rigid);
        e.mem.set_u32(rigid + 44, c.word(2) << 8);
        for object in [root, child, link, body] {
            e.mem.set_u32(object, table);
        }
        e.mem.set_u32(child + 28, link);
        if mode == 1 {
            e.mem.set_u32(root + 28, link);
        }
        e.mem.set_u32(table + 8, 0x0f01_8250);
        e.mem.set_u32(table + 12, 0x0f01_8254);
        e.mem.set_u32(table + 0xf0, 0x0f01_8258);
        e.register_double(0x0f01_8250, |_, _| 0x0120_43f8u32.into_ret());
        e.register_double(0x0f01_8254, move |_, a| {
            if a[0] == root && mode == 2 {
                children
            } else {
                0
            }
            .into_ret()
        });
        e.register_double(0x0f01_8258, |e, a| {
            for (i, v) in [3.0, 4.0, 0.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(a[1] + 4 * i as u32, v);
            }
            Ret::default()
        });
        e.map(0x0119_a000, 4096);
        e.mem.set_f32(0x0119_acc8 + 4 * c.word(2), 0.25);
        e.map(0x0101_1000, 4096);
        e.map(0x0101_6000, 8192);
        e.mem.set_f32(0x0101_6088, 1.5);
        e.mem.set_f32(0x0101_6248, 0.5);
        e.mem.set_f32(0x0101_7718, 3.0);
        e.register_double(0x0056_0dc0, move |_, a| {
            assert_eq!(a, [rigid]);
            (rigid + 0x100).into_ret()
        });
        e.register_double(0x0056_16d0, move |e, a| {
            assert_eq!(a[0], rigid);
            let mut bytes = [0; 16];
            e.mem.read(a[1], &mut bytes);
            e.mem.write(rigid + 0x100, &bytes);
            Ret::default()
        });
        vec![
            if mode == 0 { 0 } else { root },
            origin,
            c.word(3),
            if c.word(1) == 0 { 0 } else { source },
        ]
    })
    .run()
    .assert_same();
}
