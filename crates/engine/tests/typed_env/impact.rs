use super::*;
use env::impact;

#[test]
fn contact_damage() {
    Diff::new(entry!(0x0062_be90, impact::contact_damage(f32, f32) -> f32))
        .family(&engine_typed::game_update::GAME_UPDATE)
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x7f80_0001]),
            Input::Of(&[
                0x8000_0000,
                0x4120_0000,
                0x4120_0001,
                0x41a0_0000,
                0x41f0_0000,
                0x447a_0001,
                0x7f80_0000,
                0xff80_0001,
            ]),
            Input::Flag,
        ])
        .setup(|e, c| {
            e.map(0x0101_3000, 4096);
            e.map(0x011c_e000, 8192);
            e.mem.set_f32(0x0101_3974, 1000.);
            for (address, value) in [
                (0x011c_fb38, 1.),
                (0x011c_e714, 2.),
                (0x011c_fa88, 3.),
                (0x011c_f600, 0.5),
                (0x011c_f92c, 1.25),
                (0x011c_e978, 2.),
                (0x011c_fd64, 10.),
                (0x011c_e154, 20.),
                (0x011c_e7a4, 30.),
                (0x011c_f2fc, -1.25),
                (0x011c_e984, 0.3),
            ] {
                e.mem.set_f32(address + 4, value);
            }
            if c.word(2) != 0 {
                e.mem.set_u32(0x011c_f604, 0x7f80_0123);
                e.mem.set_u32(0x011c_e158, 0xff80_0123);
            }
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tree_mass() {
    Diff::new(entry!(0x0062_c300, impact::tree_mass(Ptr) -> f32))
        .family(&env::ENV)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .translation_calls_plainly(&[0x0065_3290])
        .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0x3f80_0000, 0x3f80_0001, 0x8000_0000, 0x7f80_0011]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let root = e.mem.alloc(0xb0);
            let table = e.mem.alloc(16);
            let children = e.mem.alloc(0xb0);
            let slots = e.mem.alloc(12);
            e.mem.set_u32(table + 12, 0x0f01_5400);
            e.mem.set_u32(table + 8, 0x0f01_5404);
            e.register_double(0x0f01_5400, move |_, a| {
                (if mode >= 3 && a[0] == root {
                    children
                } else {
                    0
                })
                .into_ret()
            });
            e.register_double(0x0f01_5404, |_, _| 0x0120_43f8u32.into_ret());
            e.mem.set_u32(children + 0xa0, slots);
            e.mem
                .set_u16(children + 0xa6, if mode == 4 { 3 } else { 0 });
            for (i, bits) in [c.word(1), 0x4b80_0000, 0xcb80_0000]
                .into_iter()
                .enumerate()
            {
                let node = if i == 0 { root } else { e.mem.alloc(0xb0) };
                if i != 0 {
                    e.mem.set_u32(slots + 4 * i as u32, node);
                }
                e.mem.set_u32(node, table);
                let collision = e.mem.alloc(20);
                let body = e.mem.alloc(12);
                let entity = e.mem.alloc(4);
                e.mem
                    .set_u32(node + 28, if mode == 1 { 0 } else { collision });
                e.mem.set_u32(collision, table);
                e.mem
                    .set_u32(collision + 16, if mode == 2 { 0 } else { body });
                e.mem.set_u32(body + 8, entity);
                e.mem.set_u32(entity, bits);
            }
            e.register_double(0x004b_4ea0, |e, a| e.mem.f32(a[0]).into_ret());
            vec![if mode == 0 { 0 } else { root }]
        })
        .goes_by_address(&[0x004b_4ea0])
        .run()
        .assert_same();
}

#[test]
fn scale_impulse() {
    Diff::new(entry!(0x0062_b520,impact::scale_impulse(f32,Ptr,bool)->f32))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::havok::HAVOK)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .translation_calls_plainly(&[
            0x0043_b560,
            0x0043_b540,
            0x0043_b5b0,
            0x0043_b5f0,
            0x0043_b5d0,
        ])
        .inputs(&[
            Input::Of(&[0x7f80_1234, 0x8000_0000, 0x3f80_0001]),
            Input::Of(&[0, 1, 8, 10, 14, 20, 29]),
            Input::Flag,
            Input::Of(&[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x7fc0_0001]),
        ])
        .setup(|e, c| {
            e.map(0x011d_0000, 8192);
            for (i, p) in [
                0x011d_0574,
                0x011d_0d50,
                0x011d_1068,
                0x011d_0f30,
                0x011d_0d2c,
                0x011d_070c,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_f32(p + 4, i as f32 + 0.125);
            }
            e.mem.set_f32(0x011d_1288, 2.0);
            let body = e.mem.alloc(12);
            let held = e.mem.alloc(48);
            e.mem.set_u32(body + 8, held);
            e.mem.set_u32(held + 44, c.word(1));
            let amount = f32::from_bits(c.word(3));
            e.register_double(0x004b_4ea0, move |_, a| {
                assert_eq!(a, [held]);
                amount.into_ret()
            });
            vec![c.word(0), if c.word(1) == 0 { 0 } else { body }, c.word(2)]
        })
        .goes_by_address(&[0x004b_4ea0])
        .run()
        .assert_same();
}
