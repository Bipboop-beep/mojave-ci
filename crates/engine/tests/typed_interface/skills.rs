use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::skills;

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn reset_preserves_class_tags_and_refreshes_the_current_menu() {
    Diff::new(entry!(0x0075_43c0, skills::reset_skill(u32, u32)))
        .goes_by_address(&[
            0x00a0_1230,
            0x0088_4350,
            0x005a_5f40,
            0x0070_0320,
            0x00a0_12d0,
            0x0075_45a0,
        ])
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x011d_9000, 4096);
            e.map(0x011d_e000, 4096);
            let menu = e.mem.alloc(0x60);
            let next = e.mem.alloc(0x60);
            e.mem.set_u8(menu + 0x54, c.word(1) as u8);
            e.mem.set_u8(next + 0x54, 0);
            e.mem.set_u32(next + 0x48, u32::MAX);
            e.set_global(0x011d_920c, menu);
            e.set_global(0x011d_ea3c, 0x4141u32);
            e.set_global(0x011d_9220, 0x4422u32);
            e.set_global(0x011d_9224, 0x4433u32);
            let tagged = c.word(0);
            let mode = c.word(2);
            e.register_double(0x00a0_1230, move |_, _| answer(tagged));
            e.register_double(0x0088_4350, |_, _| answer(0x1414));
            e.register_double(0x005a_5f40, move |e, _| {
                if mode == 2 {
                    e.set_global(0x011d_920c, next);
                }
                answer(u32::from(mode != 0))
            });
            e.register_double(0x0070_0320, |e, _| {
                e.set_global(0x011d_9224, 0x4444u32);
                answer(0)
            });
            for at in [0x00a0_12d0, 0x0075_45a0] {
                e.register_double(at, |_, _| answer(0));
            }
            vec![0x4142, 38]
        })
        .run()
        .assert_same();
}

#[test]
fn skill_selection_checks_membership_and_initializes_the_trait_once() {
    Diff::new(entry!(0x0075_4a00,skills::select_skill(Ptr,u32,i32)->bool))
        .goes_by_address(&[
            0x0072_4430,
            0x0072_42f0,
            0x00a0_0940,
            0x00a0_1230,
            0x0070_0320,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, u32::MAX]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            e.map(0x011d_9000, 4096);
            let state = c.word(0);
            let selected = c.word(2);
            e.set_global(0x011d_92b0, 0x10 | c.word(3));
            e.set_global(0x011d_92ac, 0xabcdu32);
            e.register_double(0x0072_4430, move |_, _| answer(u32::from(state != 0)));
            e.register_double(0x0072_42f0, move |_, _| answer(u32::from(state == 3)));
            e.register_double(0x00a0_0940, |_, _| answer(0x1234));
            e.register_double(0x00a0_1230, move |e, _| {
                e.set_global(0x011d_92ac, 0x2222u32);
                answer(selected)
            });
            e.register_double(0x0070_0320, |_, _| answer(0));
            vec![0x1234, if state == 1 { 0 } else { 0x5678 }, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn points_use_the_current_category_and_pluralize_only_non_singular_counts() {
    Diff::new(entry!(0x0075_3d20, skills::update_points(Ptr)))
        .goes_by_address(&[
            0x0040_3df0,
            0x0040_6d00,
            0x00a0_1350,
            0x0040_6d50,
            0x0070_0320,
        ])
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 0x8000_0000])])
        .setup(|e, c| {
            let menu = e.mem.alloc(0x60);
            e.mem.set_u32(menu + 0x28, c.word(0));
            e.mem.set_u32(menu + 0x48, c.word(1));
            e.mem.set_u32(menu + 0x4c, 2);
            e.mem.set_u32(menu + 0x2c, 1);
            e.mem.set_u32(menu + 0x3c, 2);
            e.register_double(0x0040_3df0, |_, a| answer(a[0] + 4));
            e.register_double(0x0040_6d00, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                answer(0)
            });
            e.register_double(0x00a0_1350, move |e, a| {
                if a[0] == 1 {
                    let kind = e.mem.u32(menu + 0x28);
                    e.mem.set_u32(menu + 0x28, kind ^ 1);
                } else {
                    e.mem.set_u32(menu + 0x3c, 3);
                }
                answer(0)
            });
            for at in [0x0040_6d50, 0x0070_0320] {
                e.register_double(at, |_, _| answer(0));
            }
            vec![menu]
        })
        .run()
        .assert_same();
}

#[test]
fn gamepad_rechecks_highlight_and_dispatches_visible_children() {
    Diff::new(entry!(0x0075_4150,skills::gamepad(Ptr,i32,u32)->bool))
        .goes_by_address(&[0x00a0_3eb0, 0x00a0_1230, 0x00a0_b110])
        .inputs(&[
            Input::Of(&[2, 3, 4, 9, 10, 11]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let menu = e.mem.alloc(0x80);
            let table = e.mem.alloc(0x3c);
            e.mem.set_u32(menu, table);
            e.mem.set_u32(menu + 0x58, table);
            e.mem.set_u32(menu + 0x28, c.word(1));
            e.mem.set_u32(menu + 0x60, 0);
            for off in [4, 12, 0x38] {
                e.mem.set_u32(table + off, 0x00ff_a000 + off);
            }
            let mode = c.word(2);
            e.register_double(0x00ff_a004, move |e, _| {
                let step = e.mem.u32(menu + 0x60);
                e.mem.set_u32(menu + 0x60, step + 1);
                answer(if mode == 0 { 0 } else { 0x1111 + step })
            });
            e.register_double(0x00ff_a00c, |_, _| answer(0));
            e.register_double(0x00ff_a038, move |_, _| answer(0x100 | (mode & 1)));
            e.register_double(0x00a0_3eb0, move |_, _| {
                answer(if mode == 1 { 0 } else { 0x2222 })
            });
            e.register_double(0x00a0_1230, move |_, _| answer(u32::from(mode == 3)));
            e.register_double(0x00a0_b110, |_, _| answer(0));
            vec![menu, c.word(0), 0x7fc0_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn character_click_enforces_skill_limits_and_updates_attribute_parents() {
    Diff::new(entry!(0x0075_3ea0, skills::click(Ptr, i32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .goes_by_address(&[
            0x007e_1110,
            0x0075_4950,
            0x0075_4930,
            0x0088_4350,
            0x005a_5f40,
            0x0040_3e20,
            0x00a0_12d0,
            0x0070_6f30,
            0x0070_0320,
            0x0075_45a0,
            0x00a0_11b0,
            0x0075_37b0,
            0x0073_14c0,
            0x0040_3df0,
            0x0040_6d00,
            0x0040_6d50,
            0x00a0_1350,
        ])
        .inputs(&[
            Input::Of(&[5, 6, 9, 10, 11, 12]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, c| {
            let mode = c.word(1);
            e.map(0x011d_9000, 4096);
            e.map(0x011d_e000, 4096);
            let menu = e.mem.alloc(0x90);
            let tile = e.mem.alloc(0x30);
            let bonus = e.mem.alloc(4);
            e.mem.set_u32(bonus, 0x7f80_1234);
            e.mem.set_u32(tile + 0x28, 0x4560);
            e.mem.set_u32(menu + 4, 0x5555);
            e.mem.set_u32(menu + 0x28, mode & 1);
            e.mem.set_u32(menu + 0x2c, 0x3333);
            e.mem.set_u32(menu + 0x3c, 0x4444);
            e.mem.set_u32(menu + 0x48, if mode == 0 { 3 } else { 1 });
            e.mem.set_u32(menu + 0x4c, 3);
            e.mem.set_u8(menu + 0x54, u8::from(mode >= 3));
            e.mem.set_u32(menu + 0x80, u32::from(mode >= 2));
            e.set_global(0x011d_9218, 0x1234u32);
            e.set_global(0x011d_9224, 0x4321u32);
            e.set_global(0x011d_ea3c, 0x3456u32);
            e.register_double(0x0075_4950, move |e, _| answer(e.mem.u32(menu + 0x80)));
            e.register_double(0x0075_4930, move |e, _| {
                let tag = e.mem.u32(menu + 0x80);
                e.mem.set_u32(menu + 0x80, tag ^ 1);
                answer(0)
            });
            e.register_double(0x005a_5f40, move |_, _| answer(mode & 1));
            e.register_double(0x0040_3e20, move |_, _| answer(bonus));
            e.register_double(0x00a0_11b0, move |_, _| Ret {
                st0: if mode == 5 { f64::NAN } else { 1.499_999_99 },
                ..Ret::default()
            });
            e.register_double(0x00a0_12d0, move |e, _| {
                e.mem.set_u32(tile + 0x28, 0x4564);
                answer(0)
            });
            e.register_double(0x0073_14c0, move |e, _| {
                if mode == 4 {
                    e.mem.set_u32(menu + 0x28, 1);
                }
                answer(0)
            });
            for at in [
                0x007e_1110,
                0x0088_4350,
                0x0070_6f30,
                0x0070_0320,
                0x0075_45a0,
                0x0075_37b0,
                0x0040_3df0,
                0x0040_6d00,
                0x0040_6d50,
                0x00a0_1350,
            ] {
                e.register_double(at, |_, _| answer(17));
            }
            vec![menu, c.word(0), tile]
        })
        .run()
        .assert_same();
}

#[test]
fn skill_list_filters_hidden_values_and_accounts_for_tagged_bonuses() {
    Diff::new(entry!(0x0075_3b10, skills::init_skills(Ptr)))
        .goes_by_address(&[
            0x0075_a0d0,
            0x00a0_12d0,
            0x004b_7210,
            0x0071_8630,
            0x0066_ecf0,
            0x0066_ec10,
            0x0040_6d70,
            0x0066_e950,
            0x0075_4690,
            0x0070_7e10,
            0x0070_0320,
            0x0088_4350,
            0x005a_5f40,
            0x0040_3e20,
            0x0075_45a0,
        ])
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            for page in [0x011d_9000, 0x011d_e000, 0x0102_2000] {
                e.map(page, 4096);
            }
            let menu = e.mem.alloc(0x90);
            let player = e.mem.alloc(0xb0);
            let table = e.mem.alloc(0x38);
            let bonus = e.mem.alloc(4);
            let count = c.word(2);
            e.mem.set_u32(menu, table);
            e.mem.set_u32(menu + 0x58, table);
            e.mem.set_u32(player + 0xa4, table);
            e.mem.set_u32(menu + 0x30, 0x5678);
            e.mem.set_u32(menu + 0x48, u32::MAX);
            e.mem.set_u8(menu + 0x54, c.word(0) as u8);
            e.mem.set_u8(menu + 0x55, c.word(1) as u8);
            e.mem.set_f32(bonus, 15.25);
            e.set_global(0x011d_ea3c, player);
            e.set_global(0x0102_243c, 12.5f32);
            for off in [0x10, 0x20, 0x24] {
                e.mem.set_u32(0x011d_9200 + off, 0x1000 + off);
            }
            for off in [0x1c, 0x20, 0x34] {
                e.mem.set_u32(table + off, 0x00ff_a000 + off);
            }
            e.register_double(0x00ff_a01c, |_, a| answer(47 + a[1]));
            e.register_double(0x0066_ecf0, move |_, _| answer(count));
            e.register_double(0x0066_ec10, |_, a| answer(32 + a[1]));
            e.register_double(0x0040_6d70, |_, a| answer(u32::from(a[0] == 33)));
            e.register_double(0x0066_e950, |_, a| answer(0x5000 + a[0]));
            e.register_double(0x0075_4690, |_, a| answer(0x6000 + a[1]));
            e.register_double(0x005a_5f40, |_, a| answer(u32::from(a[1] == 32)));
            e.register_double(0x0040_3e20, move |_, _| answer(bonus));
            for at in [
                0x00ff_a020,
                0x00ff_a034,
                0x0075_a0d0,
                0x00a0_12d0,
                0x004b_7210,
                0x0071_8630,
                0x0070_7e10,
                0x0070_0320,
                0x0088_4350,
                0x0075_45a0,
            ] {
                e.register_double(at, |_, _| answer(0x418));
            }
            vec![menu]
        })
        .run()
        .assert_same();
}

#[test]
fn create_validates_inputs_before_deleting_and_checks_each_tile() {
    Diff::new(entry!(0x0075_3420,skills::create(i32,i32,u8,u8)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .goes_by_address(&[
            0x00a0_9030,
            0x004b_7210,
            0x0058_6150,
            0x00a0_1b00,
            0x00a0_3c90,
            0x00a1_dc70,
            0x00a0_11b0,
            0x00a0_1530,
            0x00a0_12d0,
            0x00a0_1860,
            0x0070_0320,
            0x0040_3df0,
            0x00a0_1350,
            0x0040_6d00,
            0x0040_6d50,
            0x0066_e9f0,
            0x0066_e9b0,
            0x00a1_dc20,
            0x0066_ecf0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let mode = c.word(1);
            for page in [0x011d_9000, 0x0107_0000, 0x0102_2000] {
                e.map(page, 4096);
            }
            let menu = e.mem.alloc(0x90);
            let vt = e.mem.alloc(0x38);
            let root = e.mem.alloc(12);
            e.mem.set_u32(menu, vt);
            e.mem.set_u32(menu + 4, root);
            e.mem.set_u32(menu + 0x58, vt);
            for offset in [0, 0x20, 0x34] {
                e.mem.set_u32(vt + offset, 0x00ff_a000 + offset);
            }
            for i in 0..7 {
                e.mem.set_u32(
                    menu + 0x2c + 4 * i,
                    if mode == 3 && i == 5 { 0 } else { 0x5000 + i },
                );
            }
            e.mem.set_u32(menu + 0x48, 1);
            e.set_global(0x0107_04f0, 6006.0f64);
            e.set_global(0x0107_04e8, 102.0f64);
            e.set_global(0x0102_243c, 12.0f32);
            e.set_global(0x011d_9218, 0x1234u32);
            e.set_global(0x011d_921c, 0x1235u32);
            e.register_double(0x00a0_9030, move |_, _| answer(menu));
            e.register_double(0x00a0_1b00, move |_, _| answer(root));
            e.register_double(0x00a0_3c90, move |_, _| {
                answer(if mode == 1 { 0 } else { menu })
            });
            e.register_double(0x00ff_a034, move |_, _| {
                answer(if mode == 2 { 0x402 } else { 0x418 })
            });
            e.register_double(0x00a0_11b0, move |_, _| Ret {
                st0: match mode {
                    4 => 6006.0,
                    5 => 102.0,
                    _ => f64::NAN,
                },
                ..Ret::default()
            });
            e.register_double(0x00a0_1530, |_, _| Ret {
                st0: 5.25,
                ..Ret::default()
            });
            e.register_double(0x0066_ecf0, |_, _| answer(0));
            for at in [
                0x00ff_a000,
                0x00ff_a020,
                0x004b_7210,
                0x0058_6150,
                0x00a1_dc70,
                0x005b_5e40,
                0x00a0_12d0,
                0x00a0_1860,
                0x0070_0320,
                0x0040_3df0,
                0x00a0_1350,
                0x0075_39a0,
                0x0075_a0d0,
                0x0071_8630,
                0x0040_6d00,
                0x0040_6d50,
                0x007d_6e90,
                0x007e_1110,
                0x0066_e9f0,
                0x0066_e9b0,
                0x00a1_dc20,
            ] {
                e.register_double(at, |_, _| answer(0x7777));
            }
            vec![c.word(0), if mode == 0 { 0 } else { 3 }, 1, 1]
        })
        .run()
        .assert_same();
}
