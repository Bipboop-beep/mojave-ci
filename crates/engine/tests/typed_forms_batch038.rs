use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::creature;

const LEVEL: Input = Input::Of(&[0, 1, 3, 0x7fff, 0x8000, 0xffff, 0x10002]);
const FACTOR: Input = Input::Of(&[0x3fc0_0000, 0xbfe0_0000, 0x7f80_1234, 0x7f80_0000]);
const LEVEL_CALLS: &[u32] = &[0x0046_1560, 0x0047_ded0];

fn creature_data(e: &mut Engine, level: u32, factor: u32) -> u32 {
    let base = e.mem.alloc(0x180);
    e.mem.set_u8(base + 0x12d, 254);
    e.mem.set_u32(base + 0xb4, 0x8001_ffff);
    let setting = e.mem.alloc(4);
    e.mem.set_u32(setting, factor);
    e.register_double(0x0046_1560, move |_, _| (level != 0).into_ret());
    e.register_double(0x0047_ded0, move |_, _| level.into_ret());
    e.register_double(0x0040_3e20, move |_, _| setting.into_ret());
    base
}

#[test]
fn creature_health_and_fatigue_wrap_at_sixteen_bits() {
    Diff::new(entry!(0x005f_8e90,creature::health(Ptr)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LEVEL_CALLS)
        .inputs(&[LEVEL])
        .setup(|e, c| vec![creature_data(e, c.word(0), 0) + 0xb0])
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_8f10,creature::fatigue(Ptr)->u16))
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[0x004a_8ae0])
        .inputs(&[LEVEL])
        .setup(|e, c| {
            e.register_double(0x004a_8ae0, |_, _| 0x1234_abceu32.into_ret());
            vec![creature_data(e, c.word(0), 0) + 0x30]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_skill_chops_and_wraps_the_level_bonus() {
    Diff::new(entry!(0x005f_8f70,creature::combat_skill(Ptr)->u8))
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[0x0040_3e20])
        .inputs(&[LEVEL, FACTOR])
        .setup(|e, c| vec![creature_data(e, c.word(0), c.word(1))])
        .run()
        .assert_same();
}

#[test]
fn creature_damage_uses_cached_hand_to_hand_state_or_queries_model() {
    Diff::new(entry!(0x005f_8d70,creature::attack_damage(Ptr)->u16))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[
            0x0040_3e20,
            0x0084_3150,
            0x0045_16b0,
            0x0047_ff30,
            0x00ec_62c0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 3, 0xffff]),
            FACTOR,
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let base = creature_data(e, c.word(1), c.word(2));
            let part = base + 0x10c;
            e.mem.set_u8(
                part + 0x50,
                match mode {
                    0 => 0,
                    1 => 1,
                    _ => 255,
                },
            );
            let table = e.mem.alloc(0x18);
            e.mem.set_u32(part - 0x30, table);
            e.mem.set_u32(table + 0x14, 0x00ab_3200);
            for address in [0x011c_b6a0, 0x011c_3f2c] {
                e.map(address, 4);
                e.set_global::<u32>(address, base);
            }
            let list = e.mem.alloc(8);
            if mode == 6 {
                e.mem.set_u32(list, 1);
            }
            e.register_double(0x0084_3150, move |_, _| (mode != 2).into_ret());
            e.register_double(0x0045_16b0, move |_, _| (mode == 3).into_ret());
            e.register_double(0x00ab_3200, |_, _| 0x5000u32.into_ret());
            e.register_double(0x0060_0700, move |_, _| {
                if mode == 4 { 0 } else { list }.into_ret()
            });
            e.register_double(0x0047_ff30, |_, _| 0x1234_fffeu32.into_ret());
            e.register_double(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                (engine_core::x87::fistp_chop64(value) as u64).into_ret()
            });
            vec![part]
        })
        .goes_by_address(&[0x0060_0700])
        .run()
        .assert_same();
}

#[test]
fn creature_sound_can_be_local_absent_or_inherited() {
    Diff::new(entry!(0x005f_92d0,creature::pick_sound(Ptr,u32)->u32))
        .family(&engine_typed::forms::FORMS)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0047_6be0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[2, 22, u32::MAX])])
        .setup(|e, c| {
            let base = e.mem.alloc(0x160);
            let parent = e.mem.alloc(0x160);
            let sounds = e.mem.alloc(0x58);
            let node = e.mem.alloc(8);
            let item = e.mem.alloc(8);
            e.mem.set_u32(item, 0x1234);
            e.mem.set_u8(item + 4, 100);
            e.mem.set_u32(node, item);
            e.mem.set_u32(sounds + 8, node);
            let owner = if c.word(0) == 3 {
                e.mem.set_u32(base + 0x128, parent);
                parent
            } else {
                base
            };
            if c.word(0) != 0 {
                e.mem.set_u32(owner + 0x34, 0x100);
            }
            if c.word(0) >= 2 {
                e.mem.set_u32(owner + 0x128, sounds);
            }
            e.map(0x011c_4b4c, 4);
            e.mem.set_u32(0x011c_4b4c, 1);
            e.register_double(0x0047_6be0, |_, _| 30u32.into_ret());
            vec![base, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_humanoid_kind_uses_low_byte() {
    Diff::new(entry!(0x005f_bf20,creature::is_humanoid(Ptr)->bool))
        .goes_by_address(&[0x0059_f3a0])
        .inputs(&[Input::Of(&[0, 2, 3, 4, 5, 6, 7, 8, 255, 0x103])])
        .setup(|e, c| {
            let kind = c.word(0);
            e.register_double(0x0059_f3a0, move |_, _| kind.into_ret());
            vec![e.mem.alloc(0x160)]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_save_orders_references_and_quiets_only_float_fields() {
    const CALLS: &[u32] = &[
        0x0048_55a0,
        0x0048_7010,
        0x0048_91d0,
        0x0048_d330,
        0x0047_bd70,
        0x0047_cac0,
        0x0047_7f20,
        0x0048_3710,
        0x0048_5e20,
        0x0048_58f0,
        0x0048_5910,
        0x005f_03a0,
        0x0048_5680,
    ];
    Diff::new(entry!(0x005f_7c20, creature::save(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0040_1500, 0x0046_1580, 0x005f_9100, 0x005f_91d0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .goes_by_address(&[0x0048_9ba0])
        .setup(|e, c| {
            let base = e.mem.alloc(0x160);
            let table = e.mem.alloc(0x18c);
            e.mem.set_u32(base, table);
            let target = if c.word(0) & 1 != 0 { base } else { 0 };
            e.mem.set_u32(base + 0xc, 0x1234);
            for offset in [0x14c, 0x158] {
                e.mem.set_u32(base + offset, target);
            }
            for offset in [0x134, 0x13c, 0x138, 0x148, 0x154] {
                e.mem.set_u32(base + offset, 0x7f80_1234);
            }
            for (slot, at) in [(0x188, 0x00ab_3300), (0x180, 0x00ab_3400)] {
                e.mem.set_u32(table + slot, at);
                e.register_double(at, move |_, _| target.into_ret());
            }
            for &at in CALLS {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0048_9ba0, |_, _| Ret::default());
            let swap = c.word(1);
            let local = c.word(0) & 2;
            e.register_double(0x0040_1500, move |_, _| swap.into_ret());
            e.register_double(0x0046_1580, move |_, _| local.into_ret());
            for at in [0x005f_9100, 0x005f_91d0] {
                e.register_double(at, move |_, _| target.into_ret());
            }
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_initialization_handles_unresolved_self_and_inherited_sounds() {
    const COMPONENTS: &[u32] = &[
        0x0048_cd90,
        0x0048_1bb0,
        0x0047_f4c0,
        0x0047_d8b0,
        0x0047_8be0,
        0x0056_5210,
        0x0048_4ab0,
    ];
    Diff::new(entry!(0x005f_9340, creature::init_item(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(COMPONENTS)
        .goes_by_address(&[
            0x0040_13e0,
            0x0046_1580,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x00ec_43fb,
            0x0050_5000,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let mode = c.word(0);
            let base = e.mem.alloc(0x160);
            let other = e.mem.alloc(0x160);
            let table = e.mem.alloc(0x190);
            for object in [base, other, base + 0xb0] {
                e.mem.set_u32(object, table);
            }
            for (slot, at) in [
                (0x130, 0x00ab_3500),
                (0x188, 0x00ab_3600),
                (0x18c, 0x00ab_3700),
                (0x10, 0x00ab_3800),
            ] {
                e.mem.set_u32(table + slot, at);
            }
            e.mem.set_u32(
                base + 0x34,
                if mode & 1 == 0 { u32::MAX } else { 0x0084_0070 },
            );
            for offset in [0x128, 0x140, 0x144, 0x14c, 0x158] {
                if mode >= 2 {
                    e.mem.set_u32(base + offset, offset);
                }
            }
            for &at in COMPONENTS {
                e.register_double(at, |_, _| Ret::default());
            }
            for at in [0x0048_d400, 0x0047_beb0, 0x005b_5e40] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x00ab_3500, |_, a| (a[0] + 8).into_ret());
            e.register_double(0x00ab_3600, |e, a| e.mem.u32(a[0] + 0x140).into_ret());
            e.register_double(0x00ab_3700, |e, a| {
                e.mem.set_u32(a[0] + 0x140, a[1]);
                Ret::default()
            });
            e.register_double(0x00ab_3800, move |_, _| (mode & 1).into_ret());
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x0046_1580, move |_, _| (mode == 6).into_ret());
            e.register_double(0x0059_bb30, move |_, _| (mode == 4).into_ret());
            e.register_double(0x0048_4e60, |_, _| 0x9000u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word | 0x1000_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, _| {
                match mode {
                    2 => 0,
                    3 => base,
                    _ => other,
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0050_5000, |_, _| 0x1234u32.into_ret());
            vec![base]
        })
        .goes_by_address(&[0x0048_d400, 0x0047_beb0])
        .goes_by_address(&[0x0059_bb30])
        .run()
        .assert_same();
}

#[test]
fn creature_worn_items_reset_process_and_restore_save_state() {
    Diff::new(entry!(
        0x005f_9e00,
        creature::init_default_worn(Ptr, u32, u32, u8, u8)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x0046_23f0,
        0x0057_1b50,
        0x004b_f220,
        0x004b_fe50,
        0x00ec_43fb,
        0x004c_7400,
        0x005f_a120,
        0x0044_59e0,
        0x008c_26e0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let reference = e.mem.alloc(0x70);
        let process = e.mem.alloc(4);
        let table = e.mem.alloc(0x188);
        e.mem.set_u32(reference, table);
        e.mem.set_u32(process, table);
        if mode >= 2 {
            e.mem.set_u32(reference + 0x68, process);
        }
        for slot in [0x100u32, 0x168, 0x16c, 0x164, 0x160, 0x184] {
            let at = 0x00ab_4000 + slot;
            e.mem.set_u32(table + slot, at);
            e.register_double(at, move |_, _| (mode & 1).into_ret());
        }
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 8, 0x9000);
        let game = e.mem.alloc(4);
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, game);
        e.mem.set_u8(game, 7);
        e.register_double(0x0046_23f0, |e, a| {
            let old = e.mem.u8(a[0]);
            e.mem.set_u8(a[0], a[1] as u8);
            old.into_ret()
        });
        e.register_double(0x00ec_43fb, move |_, _| {
            if mode == 0 { 0 } else { reference }.into_ret()
        });
        e.register_double(0x004b_f220, move |_, _| {
            if mode == 0 { 0 } else { 0x8000u32 }.into_ret()
        });
        e.register_double(0x004c_7400, move |e, a| {
            assert_eq!(e.mem.u32(a[2]), 0);
            if mode == 1 { 0 } else { item }.into_ret()
        });
        e.register_double(0x005f_a120, move |_, _| (mode != 2).into_ret());
        e.register_double(0x0057_5400, move |_, _| (mode == 3).into_ret());
        for at in [0x0057_1b50, 0x004b_fe50, 0x0044_59e0, 0x008c_26e0] {
            e.register_double(at, |_, _| Ret::default());
        }
        vec![e.mem.alloc(0x160), reference, 0x1234, c.word(1), c.word(2)]
    })
    .goes_by_address(&[0x0057_5400])
    .run()
    .assert_same();
}

#[test]
fn creature_template_selection_masks_and_component_groups() {
    const CALLS: &[u32] = &[
        0x009c_0070,
        0x0047_cd40,
        0x0047_dd30,
        0x005f_91d0,
        0x005f_9210,
        0x005f_0640,
        0x005f_9100,
        0x005f_9140,
        0x0048_9430,
        0x0048_9db0,
        0x0047_fb50,
        0x0050_eaa0,
        0x0047_86e0,
        0x0044_1110,
        0x0050_f9a0,
        0x0050_f9c0,
        0x0047_e1c0,
        0x0059_f3a0,
        0x005f_bdb0,
        0x005f_9b50,
        0x005f_8bd0,
        0x0047_d370,
        0x0047_dfe0,
        0x0046_1560,
        0x005d_1070,
        0x0047_d390,
        0x0047_de40,
        0x0047_d3b0,
        0x0047_de70,
        0x0048_0000,
        0x0048_7240,
        0x0047_fe30,
        0x008f_21d0,
        0x0047_e270,
        0x0047_e010,
        0x005f_8f70,
        0x005f_a2c0,
        0x0082_1640,
        0x0056_7470,
        0x0080_3a90,
        0x0082_1660,
        0x0048_cce0,
        0x0048_1c80,
        0x0048_70f0,
        0x0047_ca20,
        0x0048_d630,
        0x0047_bdd0,
        0x0047_f1e0,
        0x0047_f2d0,
        0x0047_cdd0,
        0x0040_1170,
        0x0047_cca0,
        0x005f_7230,
        0x0050_5000,
        0x0081_26e0,
        0x0047_d1a0,
        0x0070_37c0,
        0x0047_cd90,
        0x0047_ccc0,
        0x005f_7900,
    ];
    const COMPONENTS: &[u32] = &[
        0x005f_9210,
        0x005f_0640,
        0x005f_9100,
        0x005f_9140,
        0x0048_9430,
        0x0048_9db0,
        0x0047_fb50,
        0x0050_eaa0,
        0x0047_86e0,
        0x0044_1110,
        0x0050_f9a0,
        0x0050_f9c0,
        0x0047_e1c0,
        0x0059_f3a0,
        0x005f_bdb0,
        0x005f_9b50,
        0x005f_8bd0,
        0x0047_d370,
        0x0047_dfe0,
        0x005d_1070,
        0x0047_d390,
        0x0047_de40,
        0x0047_d3b0,
        0x0047_de70,
        0x0048_0000,
        0x0048_7240,
        0x0047_fe30,
        0x008f_21d0,
        0x0047_e270,
        0x0047_e010,
        0x005f_8f70,
        0x005f_a2c0,
        0x0080_3a90,
        0x0048_cce0,
        0x0048_1c80,
        0x0048_70f0,
        0x0047_ca20,
        0x0048_d630,
        0x0047_bdd0,
        0x0047_f1e0,
        0x0047_f2d0,
        0x0050_5000,
        0x0081_26e0,
        0x0070_37c0,
        0x0047_cd90,
        0x0047_ccc0,
        0x005f_7900,
    ];
    Diff::new(entry!(
        0x005f_b450,
        engine_typed::forms::creature_template::apply(Ptr, u32)
    ))
    .goes_by_address(CALLS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 0x3ff, 0x42, 0x80]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let flags = c.word(1);
        let dst = e.mem.alloc(0x160);
        let src = e.mem.alloc(0x160);
        let table = e.mem.alloc(0x190);
        for object in [dst, src] {
            e.mem.set_u32(object, table);
            e.mem.set_u32(object + 0x30, table);
        }
        e.mem.set_u32(dst + 0x34, 0x5500_00aa);
        e.mem.set_u32(src + 0x34, 0x1234_5678);
        for slot in [
            0x10u32, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x180, 0x184, 0x188, 0x18c,
        ] {
            let at = 0x00ab_5000 + slot;
            e.mem.set_u32(table + slot, at);
            e.register_double(at, move |_, _| {
                if slot == 0x64 {
                    0.75f64.into_ret()
                } else {
                    (slot + 0x100).into_ret()
                }
            });
        }
        for &at in COMPONENTS {
            e.register_double(at, move |_, _| (at & 0xff).into_ret());
        }
        for at in [
            0x005f_9b30,
            0x005f_8bb0,
            0x009c_0070,
            0x005f_9ad0,
            0x005f_9af0,
            0x0050_7780,
            0x005f_9b10,
        ] {
            e.register_double(at, move |_, _| (at & 0xff).into_ret());
        }
        e.register_double(0x005f_7230, move |e, a| {
            e.mem.set_u32(a[0], table);
            e.mem.set_u32(a[0] + 0x30, table);
            a[0].into_ret()
        });
        e.register_double(0x0059_bb30, move |_, a| {
            if (mode == 1 || mode == 4) && (a[0] == dst + 0x30 || mode == 4) {
                src
            } else {
                0
            }
            .into_ret()
        });
        e.register_double(0x0047_cdd0, move |_, _| (mode == 3).into_ret());
        e.register_double(0x0040_1170, move |_, _| {
            if mode == 3 { 0x12bu32 } else { 0x2b }.into_ret()
        });
        e.register_double(0x0047_cca0, |_, _| false.into_ret());
        e.register_double(0x0047_cd40, move |_, a| {
            (flags & (1 << a[1]) != 0).into_ret()
        });
        e.register_double(0x005f_91d0, move |_, _| {
            if mode == 1 { src } else { 0 }.into_ret()
        });
        e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
        e.register_double(0x0047_dd30, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        e.register_double(0x0046_1560, |_, _| 0x102u32.into_ret());
        e.register_double(0x0047_d1a0, move |e, a| {
            e.mem.set_u16(a[1], 0x4321);
            (mode & 1).into_ret()
        });
        for at in [0x0082_1640, 0x0056_7470, 0x0082_1660] {
            e.register_double(at, |_, _| 1.0000000596046448f64.into_ret());
        }
        vec![dst + 0x30, if matches!(mode, 2 | 3) { src } else { 0 }]
    })
    .goes_by_address(&[
        0x0050_7780,
        0x0059_bb30,
        0x005f_8bb0,
        0x005f_9ad0,
        0x005f_9af0,
        0x005f_9b10,
        0x005f_9b30,
        0x0071_7e50,
    ])
    .run()
    .assert_same();
}

#[test]
fn creature_load_retries_sound_chunks_and_converts_old_records() {
    const LOAD_CALLS: &[u32] = &[
        0x0047_26b0,
        0x0040_1660,
        0x0040_3570,
        0x0040_1680,
        0x0047_2890,
        0x0047_27f0,
        0x0040_3d30,
        0x0040_1000,
        0x0040_e690,
        0x0040_e780,
        0x0046_2230,
        0x0048_17f0,
        0x0047_f0b0,
        0x0047_cb90,
        0x0047_d800,
        0x0047_f500,
        0x006e_cd40,
        0x0048_cd90,
        0x0047_81e0,
        0x0048_7050,
        0x0048_d290,
        0x0047_2840,
        0x0048_3170,
        0x0047_faa0,
        0x0048_61f0,
        0x005f_8bd0,
        0x005f_9140,
        0x0047_2660,
        0x0048_5110,
        0x0048_4ab0,
        0x005f_9210,
        0x0047_26f0,
        0x008f_21d0,
    ];
    const TAGS: &[&[u8; 4]] = &[
        b"EDID", b"OBND", b"FULL", b"MODL", b"MODT", b"SCRI", b"CNTO", b"COED", b"COED", b"SPLO",
        b"EITM", b"EAMT", b"AIDT", b"PKID", b"ACBS", b"SNAM", b"INAM", b"VTCK", b"TPLT", b"DSTD",
        b"DEST", b"KFFZ", b"NIFZ", b"NIFT", b"DATA", b"RNAM", b"TNAM", b"WNAM", b"BNAM", b"ZNAM",
        b"PNAM", b"CNAM", b"LNAM", b"CSCR", b"NAM4", b"NAM5", b"NAM0", b"NAM1", b"CSDT", b"CSDI",
        b"CSDF", b"XXXX",
    ];
    Diff::new(entry!(0x005f_7ec0,engine_typed::forms::creature_load::load(Ptr,Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LOAD_CALLS)
        .inputs(&[
            Input::Of(&[0, 3, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .goes_by_address(&[0x0048_92d0, 0x0048_9ce0, 0x005f_0480])
        .setup(|e, c| {
            let version = c.word(0);
            let value = c.word(1);
            let form = e.mem.alloc(0x160);
            let file = e.mem.alloc(12);
            let table = e.mem.alloc(0x190);
            e.mem.set_u32(form, table);
            e.map(0x011c_b5f8, 4);
            e.set_global::<u32>(0x011c_b5f8, 0);
            for slot in [0xe0u32, 0x134, 0x18c, 0x130] {
                let at = 0x00ab_6000 + slot;
                e.mem.set_u32(table + slot, at);
                e.register_double(at, |_, _| 0x9000u32.into_ret());
            }
            for at in [
                0x0048_5110,
                0x0048_4ab0,
                0x0048_61f0,
                0x0046_2230,
                0x0040_e780,
                0x0047_f500,
                0x006e_cd40,
                0x0048_cd90,
                0x0047_81e0,
                0x0048_92d0,
                0x0048_7050,
                0x005f_8bb0,
                0x005f_8bd0,
                0x0050_3210,
                0x0047_d800,
                0x0048_d290,
                0x0048_9ce0,
                0x0050_3240,
                0x005f_9140,
                0x0047_cb90,
                0x0048_3170,
                0x0047_faa0,
                0x005b_5e40,
            ] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0047_2660, move |_, _| {
                if version == 0 { 0 } else { 0x12bu32 }.into_ret()
            });
            e.register_double(0x0047_26b0, move |e, _| {
                let index = e.mem.u32(file) as usize;
                TAGS.get(index)
                    .map_or(0, |t| u32::from_le_bytes(**t))
                    .into_ret()
            });
            e.register_double(0x0047_26f0, move |e, _| {
                let index = e.mem.u32(file) + 1;
                e.mem.set_u32(file, index);
                (index < TAGS.len() as u32 || value == 0).into_ret()
            });
            e.register_double(0x0040_1660, move |_, _| {
                if value % 2 == 0 { 4u32 } else { 8 }.into_ret()
            });
            e.register_double(0x0040_3570, move |_, _| version.into_ret());
            e.register_double(0x0040_1680, move |_, _| (value & 1).into_ret());
            e.register_double(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, 0);
                }
                a[0].into_ret()
            });
            e.register_double(0x0047_2890, move |e, a| {
                e.mem.set_u8(a[1], value as u8);
                if matches!(a[2], 8 | 20 | 24) {
                    e.mem.set_u8(a[1] + 1, 6);
                    e.mem.set_u8(a[1] + 4, 0xff);
                }
                true.into_ret()
            });
            e.register_double(0x0047_27f0, move |e, a| {
                e.mem.set_u32(a[1], value);
                true.into_ret()
            });
            e.register_double(0x0047_2840, |e, a| {
                e.mem.set_u16(a[1], 0xabcd);
                true.into_ret()
            });
            e.register_double(0x0048_17f0, |e, _| e.mem.alloc(12).into_ret());
            e.register_double(0x0040_1000, move |e, a| {
                if value == 0 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register_double(0x0040_e690, |_, a| a[0].into_ret());
            e.register_double(0x0047_f0b0, |e, a| {
                for i in 0..20 {
                    let v = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, v);
                }
                Ret::default()
            });
            e.register_double(0x005f_9210, |_, _| 0x4000u32.into_ret());
            e.register_double(0x005f_0480, move |e, _| {
                let attempts = e.mem.u32(file + 4);
                assert!(attempts < 4);
                e.mem.set_u32(file + 4, attempts + 1);
                (attempts != 0 || value == 0).into_ret()
            });
            e.register_double(0x008f_21d0, move |_, _| value.into_ret());
            e.mem.set_u32(form + 0xc, 123);
            vec![form, file]
        })
        .goes_by_address(&[0x0050_3210, 0x0050_3240, 0x005f_8bb0])
        .run()
        .assert_same();
}

const ACTIVATION_CALLS: &[u32] = &[
    0x00ec_43fb,
    0x0040_3df0,
    0x0070_9470,
    0x005d_43c0,
    0x0041_ca90,
    0x0093_44a0,
    0x0041_cb10,
    0x0041_cb70,
    0x0041_c930,
    0x0067_0f90,
    0x0086_7d60,
    0x0056_6950,
    0x0049_3bb0,
    0x0087_f3d0,
    0x0075_4d90,
    0x0097_fa10,
    0x0089_4d60,
    0x008b_06d0,
    0x0041_81e0,
    0x0049_97b0,
    0x008a_ce90,
    0x0041_d8a0,
    0x008a_8e50,
    0x0081_5b00,
    0x008a_7a90,
    0x0045_3a70,
    0x00ad_8780,
    0x008b_3bb0,
    0x008b_b520,
    0x0093_36c0,
    0x0083_c7b0,
    0x0083_c7e0,
    0x0057_b7c0,
    0x0070_2640,
    0x0061_a2d0,
    0x0061_b320,
    0x005c_90d0,
    0x0043_7bd0,
    0x004f_8960,
    0x0059_f3a0,
    0x008a_6650,
    0x0089_8ff0,
];

fn activation_world(e: &mut Engine, mode: u32, hook: u32) -> Vec<u32> {
    let creature = e.mem.alloc(0x160);
    let actor = e.mem.alloc(0x200);
    let who = e.mem.alloc(0x200);
    let process = e.mem.alloc(0x80);
    let other = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x620);
    let dialogue = e.mem.alloc(0x20);
    let position = e.mem.alloc(12);
    let package = e.mem.alloc(0xa0);
    let base = e.mem.alloc(0x60);
    let data = e.mem.alloc(0x20);
    e.mem.set_u8(data + 14, 21);
    e.mem.set_u32(dialogue + 12, 0x444);
    e.mem.set_u32(position, 0x7f80_1234);
    e.mem.set_u32(position + 4, 0x8000_0000);
    for object in [actor, who, process, other, base + 0x30] {
        e.mem.set_u32(object, table);
    }
    if mode != 1 {
        e.mem.set_u32(actor + 0x68, process);
    }
    e.mem.set_u32(who + 0x68, other);
    e.map(0x011d_ea3c, 4);
    e.set_global::<u32>(0x011d_ea3c, if matches!(mode, 8..=10) { 0 } else { who });
    e.map(0x0101_62c0, 4);
    e.set_global::<u32>(0x0101_62c0, 0x7f80_1234);
    for slot in [
        0x2e8u32, 0x52c, 0x22c, 0x610, 0x27c, 0x5a0, 0x28c, 0x48, 0x230, 0x428, 0x17c, 0x33c, 0x1c,
        0x110, 0x214, 0x4d4, 0x294, 0x2c8, 0x4bc, 0x280, 0x3fc, 0x288, 0x1f4,
    ] {
        let at = 0x00ab_7000 + slot;
        e.mem.set_u32(table + slot, at);
        e.register_double(at, move |_, _| {
            match slot {
                0x2e8 => u32::from(mode == 2),
                0x52c => u32::from(mode == 3),
                0x610 => u32::from(mode == 4),
                0x22c => u32::from(matches!(mode, 7 | 8)),
                0x27c | 0x428 => package,
                0x1c => u32::from(matches!(mode, 11 | 12)),
                0x110 => u32::from(mode == 12),
                0x214 => u32::from(mode == 16),
                0x4d4 => data,
                0x2c8 => who,
                0x4bc if mode == 17 => 9,
                0x280 | 0x3fc => 1,
                0x1f4 => position,
                _ => 0,
            }
            .into_ret()
        });
    }
    e.register_double(0x00ec_43fb, move |_, a| {
        if mode == 0 || a[2] == 0x0118_3108 {
            0
        } else {
            a[0]
        }
        .into_ret()
    });
    e.register_double(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(0x0041_cb10, move |_, _| package.into_ret());
    e.register_double(0x0041_ca90, move |_, _| {
        if mode == 8 { 15u32 } else { 0 }.into_ret()
    });
    e.register_double(0x0041_cb70, |_, _| 0x8888u32.into_ret());
    e.register_double(0x0067_0f90, |_, _| true.into_ret());
    e.register_double(0x0086_7d60, |_, _| 0x107u32.into_ret());
    e.register_double(0x0043_7bd0, move |_, _| (mode == 5).into_ret());
    e.register_double(0x008a_6650, move |_, _| matches!(mode, 6 | 20).into_ret());
    e.register_double(0x0097_fa10, move |_, _| (mode == 20).into_ret());
    e.register_double(0x008b_06d0, move |_, _| (mode == 9).into_ret());
    e.register_double(0x0041_81e0, move |_, _| base.into_ret());
    e.register_double(0x0049_97b0, |_, _| true.into_ret());
    e.register_double(0x0089_8ff0, move |_, _| (mode != 13).into_ret());
    e.register_double(0x0056_6950, move |_, _| {
        assert!(hook < 2);
        matches!(mode, 13 | 14).into_ret()
    });
    e.register_double(0x0075_4d90, |_, _| true.into_ret());
    e.register_double(0x0061_a2d0, move |_, _| {
        if mode == 15 { 0 } else { 0x7777u32 }.into_ret()
    });
    e.register_double(0x0061_b320, move |e, _| {
        if mode == 18 {
            e.set_global::<u32>(0x011d_ea3c, actor);
        }
        if mode == 19 {
            e.set_global::<u32>(0x011d_ea3c, 0);
        }
        dialogue.into_ret()
    });
    e.register_double(0x0061_9df0, move |_, _| (mode == 21).into_ret());
    e.register_double(0x0083_c7b0, |_, _| true.into_ret());
    e.register_double(0x0093_44a0, move |_, _| package.into_ret());
    e.register_double(0x0041_d8a0, move |_, _| data.into_ret());
    for at in [
        0x0041_c930,
        0x004f_8960,
        0x0059_f3a0,
        0x0040_3df0,
        0x0055_d520,
        0x00ec_623a,
        0x0070_52f0,
        0x0089_4d60,
        0x0087_f3d0,
        0x0049_3bb0,
        0x008a_ce90,
        0x0083_c7e0,
        0x0057_b7c0,
        0x008b_3bb0,
        0x008a_8e50,
        0x0045_3a70,
        0x00ad_8780,
        0x0081_5b00,
        0x008a_7a90,
        0x009c_8950,
        0x0070_2640,
        0x008b_b520,
        0x0093_36c0,
        0x005c_90d0,
    ] {
        e.register_double(at, |_, _| Ret::default());
    }
    e.register_double(0x0070_9470, move |_, a| {
        assert_eq!(a.len(), 6);
        if a[0] == 8 {
            assert!(matches!(mode, 13 | 14));
            assert_ne!(hook, 2);
        }
        Ret::default()
    });
    if hook != 0 {
        let site = if mode == 13 { 0x005f_b122 } else { 0x005f_a977 };
        e.mem.set_u32(actor + 0x150, hook);
        e.mem.set_u32(actor + 0x154, actor);
        e.on_site_for_test(site, |e, a| {
            assert_eq!(a.len(), 1);
            assert_eq!(e.mem.u32(a[0] + 0x154), a[0]);
            match e.mem.u32(a[0] + 0x150) {
                1 => None,
                2 => Some(0x100),
                _ => Some(0x101),
            }
        });
    }
    vec![creature, actor, who, 0x1234, 0x6000, 7]
}

#[test]
fn creature_activation_dialogue_package_and_both_g54_sites() {
    Diff::new(entry!(0x005f_a330,engine_typed::forms::creature_activation::activate(Ptr,u32,u32,u32,u32,u32)->bool))
 .family(&engine_core::typed::leaf::LEAVES)
 .goes_by_address(ACTIVATION_CALLS)
 .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21]),Input::Of(&[0,1,2,3])])
 .setup(|e,c|{
    let mode=c.word(0);
    activation_world(e,mode,if matches!(mode,13|14){c.word(1)}else{0})
 }).goes_by_address(&[0x0055_d520, 0x0061_9df0, 0x009c_8950]).run().assert_same();
}
