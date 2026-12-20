use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ret,
};
use engine_typed::interface::credits;

#[test]
fn closing_after_end_game_prompts_only_for_an_eligible_matching_save() {
    Diff::new(entry!(0x0075_f750, credits::close()))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0046_dce0,
            0x004a_4080,
            0x0044_a670,
            0x0085_1330,
            0x0084_6b10,
            0x0075_f8c0,
            0x004b_75a0,
            0x0040_3df0,
            0x004c_69f0,
            0x0070_3e80,
            0x0075_f6f0,
            0x0075_f600,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            let mode = c.word(0);
            for page in [0x011c_3000, 0x011d_a000, 0x011d_e000, 0x011d_9000] {
                e.map(page, 4096);
            }
            e.set_global(0x011c_3f3c, 0x3311u32);
            e.set_global(0x011d_aac0, 0x4422u32);
            let saves = e.mem.alloc(0x34);
            e.set_global(0x011d_e134, saves);
            e.mem.set_u32(saves + 0x30, 0x1234);
            let nodes = e.mem.alloc(16);
            let files = e.mem.alloc(8);
            e.mem.set_u32(saves, if mode == 3 { 0 } else { nodes });
            e.mem.set_u32(nodes, if mode == 4 { 0 } else { files });
            e.mem.set_u32(nodes + 4, nodes + 8);
            e.mem.set_u32(nodes + 8, files + 4);
            e.mem.set_u32(nodes + 12, 0);
            e.mem.set_u32(files, 0x8800);
            e.mem.set_u32(files + 4, 0x9900);
            for (address, eax) in [
                (0x0046_dce0, 0),
                (0x004a_4080, 0x100 + u32::from(mode != 0)),
                (0x0044_a670, u32::from(mode != 1)),
                (0x0075_f8c0, u32::from(mode != 6)),
                (0x004c_69f0, 0x1111),
                (0x0070_3e80, 0),
                (0x0075_f6f0, 0),
                (0x0075_f600, 0),
            ] {
                e.register_double(address, move |_, _| Ret {
                    eax,
                    ..Ret::default()
                });
            }
            e.register_double(0x0085_1330, move |e, _| {
                if mode == 2 {
                    e.set_global(0x011d_e134, 0u32);
                }
                e.set_global(0x011d_aac0, 0xbbccu32);
                Ret::default()
            });
            e.register_double(0x0084_6b10, move |_, a| Ret {
                eax: 0x100 + u32::from(mode != 5 && a[0] != files),
                ..Ret::default()
            });
            e.register_double(0x004b_75a0, move |_, a| Ret {
                eax: u32::from(mode == 8 && a[1] == 0x9900),
                ..Ret::default()
            });
            e.register_double(0x0040_3df0, |_, a| Ret {
                eax: a[0] + 4,
                ..Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_pauses_checks_input_swaps_backgrounds_and_closes_past_the_diameter() {
    use engine_core::Ptr;
    Diff::new(entry!(0x0075_f910, credits::idle(Ptr)))
        .family(&leaf::LEAVES)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .goes_by_address(&[
            0x0087_7720,
            0x0070_0320,
            0x00a2_3a50,
            0x00a2_4660,
            0x0084_d030,
            0x0043_b1b0,
            0x00a0_1350,
            0x0043_c490,
            0x0040_3e20,
            0x0044_0460,
            0x0043_d410,
            0x00a5_9c60,
            0x0046_dce0,
            0x004a_4080,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 0x3f00_0000, 0x7f80_1234]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            for page in [
                0x011c_3000,
                0x011d_a000,
                0x011d_e000,
                0x011d_9000,
                0x0101_2000,
            ] {
                e.map(page, 4096);
            }
            e.set_global(0x011d_ea0c, 0x4400u32);
            e.set_global(0x011d_94fc, u8::from(mode == 1));
            e.set_global(0x0101_2060, 0.0f64);
            e.set_global(0x011d_94e8, 2.0f32);
            let menu = e.mem.alloc(0x80);
            let root = e.mem.alloc(0x64);
            let position = root + 0x58;
            e.mem.set_u32(root + 0x20, 0x7777);
            e.mem
                .set_f32(position + 8, if c.word(2) == 0 { 1.0 } else { 2.0 });
            e.mem.set_u32(menu + 0x28, 0x5511);
            e.mem.set_u32(menu + 0x2c, 0x6622);
            e.mem.set_u32(menu + 0x30, if mode == 5 { 0 } else { root });
            e.mem.set_u32(menu + 0x64, 0x7722);
            e.mem.set_u32(menu + 0x68, u32::from(mode != 6));
            e.mem.set_f32(menu + 0x74, 3.0);
            e.mem.set_u32(menu + 0x78, c.word(1));
            e.mem.set_u32(menu + 0x7c, u32::from(mode == 7));
            for (address, eax) in [
                (0x0087_7720, 0x7711),
                (0x0070_2680, u32::from(mode == 0)),
                (0x00a2_3a50, 0x100 * u32::from(mode == 2)),
                (0x00a2_4660, u32::from(mode == 3)),
                (0x0071_7a40, 2 * u32::from(mode == 4)),
                (0x0043_b1b0, 0x8877),
                (0x0043_c490, position),
                (0x0040_3e20, 0x011d_94e8),
            ] {
                e.register_double(address, move |_, _| Ret {
                    eax,
                    ..Ret::default()
                });
            }
            for address in [
                0x0070_0320,
                0x00a0_1350,
                0x0043_d410,
                0x00a5_9c60,
                0x0046_dce0,
                0x004a_4080,
                0x0075_f6f0,
                0x0075_f600,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x0044_0460, |e, a| {
                let height = e.mem.u32(a[1] + 8);
                e.mem.set_u32(a[0] + 0x60, height);
                Ret::default()
            });
            e.register_double(0x0084_d030, |_, a| Ret {
                st0: if a[0] == 0x7777 { 1.0 } else { 0.5 },
                ..Ret::default()
            });
            vec![menu]
        })
        .run()
        .assert_same();
}

#[test]
fn creation_checks_class_and_tiles_before_scheduling_backgrounds_and_recentering() {
    Diff::new(entry!(0x0075_f2a0,credits::create()->bool))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0075_fb90])
        .goes_by_address(&[
            0x00a0_9030,
            0x004b_7210,
            0x00a0_1530,
            0x0058_6150,
            0x00a0_1b00,
            0x00a0_3c90,
            0x0075_f5f0,
            0x00ec_43fb,
            0x00a1_dc70,
            0x0073_af60,
            0x00a0_11b0,
            0x00a0_12d0,
            0x0070_23a0,
            0x0070_0320,
            0x0043_c490,
            0x0040_3e20,
            0x0043_b1b0,
            0x00a0_1350,
            0x004d_c200,
            0x004d_c1f0,
            0x0056_c7f0,
            0x0044_0460,
            0x0043_d410,
            0x00a5_9c60,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
        .setup(|e, c| {
            let mode = c.word(0);
            let wide = c.word(1) != 0;
            for page in [0x0107_0000, 0x0107_2000, 0x0101_d000, 0x011d_9000] {
                e.map(page, 4096);
            }
            e.set_global(0x0107_04f0, 6006.0f64);
            e.set_global(0x0107_04e8, 102.0f64);
            e.set_global(0x0101_de30, 0.75f64);
            e.set_global(0x0107_23a8, 214.0f64);
            e.set_global(0x011d_94e8, 2.5f32);
            let menu = e.mem.alloc(0x80);
            let table = e.mem.alloc(0x38);
            let tile = e.mem.alloc(16);
            let point = e.mem.alloc(12);
            e.mem.set_f32(point + 8, -7.0);
            e.mem.set_f32(point, 3.5);
            e.mem.set_u32(menu, table);
            e.mem.set_u32(menu + 4, tile);
            e.mem.set_u32(menu + 0x28, tile);
            e.mem.set_u32(menu + 0x2c, tile);
            e.mem.set_u32(menu + 0x30, 0x1234);
            e.mem.set_u32(menu + 0x64, 0x5588);
            e.mem.set_u32(menu + 0x68, if mode == 5 { 3 } else { 0 });
            e.mem.set_u32(menu + 0x70, 201);
            e.mem.set_u32(table, 0x00ff_a000);
            e.mem.set_u32(table + 0x34, 0x00ff_a010);
            for (address, eax) in [
                (0x00a0_9030, if wide { menu } else { 0 }),
                (0x00ff_a010, if mode == 1 { 0 } else { 0x417 }),
                (0x0075_f5f0, 0x417),
                (0x004b_7210, 0x3000),
                (0x0058_6150, 0x2000),
                (0x00a0_1b00, tile),
                (0x00a0_3c90, if mode == 0 { 0 } else { menu }),
                (0x0073_af60, u32::from(mode != 2)),
                (0x0070_23a0, 0x103),
                (0x0043_c490, point),
                (0x0040_3e20, 0x011d_94e8),
                (0x0043_b1b0, 0x8822),
                (0x004d_c200, if wide { 5 } else { 3 }),
                (0x004d_c1f0, 4),
                (0x0056_c7f0, 0x7766),
            ] {
                e.register_double(address, move |_, _| Ret {
                    eax,
                    ..Ret::default()
                });
            }
            for address in [
                0x00ff_a000,
                0x00a1_dc70,
                0x005b_5e40,
                0x00a0_12d0,
                0x0070_0320,
                0x0075_fb90,
                0x00a0_1350,
                0x0043_d410,
                0x00a5_9c60,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x00ec_43fb, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register_double(0x00a0_1530, |_, _| Ret {
                st0: 45.123456,
                ..Ret::default()
            });
            e.register_double(0x00a0_11b0, move |_, _| Ret {
                st0: match mode {
                    3 => 6006.0,
                    4 => 102.0,
                    _ => f64::NAN,
                },
                ..Ret::default()
            });
            e.register_double(0x0044_0460, move |e, a| {
                let x = e.mem.u32(a[1]);
                e.mem.set_u32(point, x);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}
