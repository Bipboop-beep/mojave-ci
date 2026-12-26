use super::*;

fn mock_hud_xml(e: &mut Engine) {
    e.register_double(0x004b_7210, |_, _| Ret {
        eax: 0x1010,
        ..Ret::default()
    });
    e.register_double(0x0070_6f20, |_, _| Ret {
        eax: 0x3ec,
        ..Ret::default()
    });
    e.register_double(0x00a0_9030, |_, _| Ret::default());
    e.register_double(0x00a0_1530, |_, _| Ret {
        st0: 4.0,
        ..Ret::default()
    });
    e.register_double(0x0071_3d70, |_, _| Ret {
        eax: 0x2020,
        ..Ret::default()
    });
    e.register_double(0x0045_38a0, |_, words| {
        assert_eq!(words, &[0x2020, 0]);
        Ret::default()
    });
    e.register_double(0x0058_6150, |_, words| {
        assert_eq!(words, &[0x1010]);
        Ret {
            eax: 0x3030,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1b00, |_, words| {
        assert_eq!(words, &[0x3030, 0x0107_343c]);
        Ret {
            eax: 0x4040,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_3c90, |_, words| {
        assert_eq!(words, &[0x4040]);
        Ret::default()
    });
    e.register_double(0x0045_38c0, |_, words| {
        assert_eq!(words, &[0x2020]);
        Ret::default()
    });
}

#[test]
fn create_unlocks_when_xml_does_not_produce_menu() {
    let mut e = Engine::new();
    mock_hud_xml(&mut e);
    e.call_log = Some(vec![]);
    assert_eq!(hud_main_menu_create(&mut e), Ptr::NULL);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0071_3d70)
            .count(),
        2
    );
    assert_eq!(calls.last().unwrap().0, 0x0045_38c0);
}

#[test]
fn missing_hud_template_releases_the_partial_menu_before_unlocking() {
    let (mut e, menu) = destructor_engine();
    mock_hud_xml(&mut e);
    e.mem.set_u32(0x011d_96c0, 0);
    e.map(0x0101_d000, 0x1000);
    e.map(0x0107_3000, 0x1000);
    e.mem.set_cstr(0x0107_3400, b"Absent");
    let table = e.mem.alloc(0x38);
    e.mem.set_u32(menu.addr(), table);
    e.mem.set_u32(table, 0x0f00_0040);
    e.mem.set_u32(table + 0x34, 0x0f00_0044);
    e.register_double(0x00a0_3c90, move |_, _| Ret {
        eax: menu.addr(),
        ..Ret::default()
    });
    e.register_double(0x0f00_0044, |_, _| Ret {
        eax: 0x3ec,
        ..Ret::default()
    });
    e.register_double(0x00a1_dc70, |e, words| {
        e.mem.set_u32(words[0] + 4, words[1]);
        Ret::default()
    });
    e.register_double(0x0072_6070, |e, words| Ret {
        eax: e.mem.u32(words[0] + 4),
        ..Ret::default()
    });
    e.map(0x011f_3000, 0x1000);
    e.map(0x4000, 0x1000);
    e.mem.set_u32(0x4040, 0x4080);
    e.mem.set_u32(0x4040 + 0x3c, menu.addr());
    e.mem.set_u32(0x4080, 0x0f00_0048);
    e.register_double(0x0f00_0048, |e, words| {
        assert_eq!(words, &[0x4040, 1]);
        e.call(0x00a1_eff0, &args![words[0]]);
        Ret::default()
    });
    e.register_double(0x0f00_0040, move |e, words| {
        assert_eq!(words, &[menu.addr(), 1]);
        assert_eq!(e.mem.u32(menu.addr() + 4), 0, "root still attached");
        hud_main_menu_scalar_deleting_destructor(e, menu, 1);
        Ret::default()
    });
    for address in [
        0x0071_5d40,
        0x0071_5da0,
        0x0071_77c0,
        0x0071_7820,
        0x00ec_62c0,
        0x00a0_0940,
        0x00a0_11b0,
        0x00a0_12d0,
        0x0040_1030,
        0x00a1_e130,
        0x009f_f690,
        0x009f_f340,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x00a0_8b20, |_, _| Ret {
        eax: 0x5000,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, words| {
        assert_eq!(words, &[0x5000, 0xfa8, 1], "SetInt on missing tile");
        Ret::default()
    });
    e.register_double(0x00a1_ddb0, move |_, words| {
        assert_eq!(words, &[menu.addr(), 0x5000, 0x0107_3400, 0]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    assert_eq!(hud_main_menu_create_checked(&mut e), Ptr::NULL);
    assert_eq!(current_hud(&e), 0);
    let cleanup: Vec<_> = e
        .call_log
        .unwrap()
        .into_iter()
        .map(|(addr, _)| addr)
        .filter(|addr| matches!(*addr, 0x0f00_0048 | 0x0040_1030 | 0x0045_38c0))
        .collect();
    assert_eq!(cleanup, [0x0f00_0048, 0x0040_1030, 0x0045_38c0]);
}

#[test]
fn failed_render_distinguishes_absent_empty_and_populated_templates() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>().addr();
    let hud = HudLayout {
        menu,
        checked: true,
    };
    let template = e.mem.alloc(0x14);
    let name = e.mem.alloc(16);
    e.mem.set_cstr(name, b"Center");
    e.mem.set_u32(template, name);
    let node = e.mem.alloc(8);
    e.mem.set_u32(menu + 0xc, node);
    e.mem.set_u32(node, template);
    assert_eq!(hud.template_items(&e, b"Other"), None);
    assert_eq!(hud.template_items(&e, b"Center"), Some(0));
    e.mem.set_u32(template + 0x10, 4);
    assert_eq!(hud.template_items(&e, b"Center"), Some(4));
}

#[test]
fn only_checked_layout_rejects_missing_named_tiles() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>().addr();
    e.mem.set_u32(0x011d_96c0, menu);
    let name = e.mem.alloc(8);
    e.mem.set_cstr(name, b"Missing");
    e.register_double(0x00a0_9030, |_, _| Ret::default());
    e.register_double(0x00a0_8b20, |_, _| Ret::default());
    for checked in [true, false] {
        let hud = HudLayout { menu, checked };
        assert_eq!(hud.lookup(&mut e, 0x118, name).is_none(), checked);
        assert_eq!(hud.child(&mut e, 0x88, 0x130, name).is_none(), checked);
    }
}

#[test]
fn create_maximum_depth_reads_and_sets_the_xml_tile() {
    // 0076fac0 / 0076fada / 0076fafd: ECX = [EBP-0x14], the tile 00a01b00 read.
    // JNP sets on the first match; JP skips unless the second compare is equal.
    let mut e = Engine::new();
    e.map(0x0107_0000, 0x1000);
    e.mem.set_f64(0x0107_04f0, 1.0);
    e.mem.set_f64(0x0107_04e8, 2.0);
    for (kind, gets, sets) in [
        (1.0, 1, true),
        (2.0, 2, true),
        (3.0, 2, false),
        (f64::NAN, 2, false),
    ] {
        e.register_double(0x00a0_11b0, move |_, words| {
            assert_eq!(words, &[0x4040, 0xfa7]);
            Ret {
                st0: kind,
                ..Ret::default()
            }
        });
        e.register_double(0x00a0_12d0, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        create_maximum_depth(&mut e, 0x4040, 4.0);
        let calls = e.call_log.take().unwrap();
        assert_eq!(
            calls
                .iter()
                .filter(|(address, _)| *address == 0x00a0_11b0)
                .count(),
            gets
        );
        let set = calls.iter().find(|(address, _)| *address == 0x00a0_12d0);
        if sets {
            assert_eq!(
                set.unwrap().1,
                args![0x4040_u32, 0xfad_u32, 4.0_f32, 1_u32].to_vec()
            );
        } else {
            assert!(set.is_none());
        }
    }
}

#[test]
fn create_subtitles_sit_above_the_info_box() {
    // 0076dfa0-0076e000: the subtitle tile (hud+0x13c) gets y = info box (hud+0x138)
    // y - subtitle height - 50.
    let mut e = Engine::new();
    e.map(0x0100_0000, 0x0080_0000);
    e.map(0x011d_9000, 0x1000);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_e2c0, 50.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.register_double(0x00a0_9030, |_, _| Ret {
        eax: 0x3ec,
        ..Ret::default()
    });
    e.register_double(0x00a0_8b20, |_, words| Ret {
        eax: words[1],
        ..Ret::default()
    });
    e.register_double(0x00a1_ddb0, |_, words| Ret {
        eax: words[2],
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match (words[0], words[1]) {
            (0x0107_3110, 0xfa2) => 300.0,
            (0x0107_30d4, 0xfa2) => 999.0,
            (0x0107_30d4, 0xfb0) => 20.0,
            _ => 1.0,
        },
        ..Ret::default()
    });
    for address in [
        0x00a0_12d0,
        0x0070_0320,
        0x00a0_1860,
        0x0040_3df0,
        0x00a0_1350,
        0x00ec_62c0,
        0x005b_d5b0,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x00a1_b020, |_, words| Ret {
        eax: words[1],
        ..Ret::default()
    });
    let dimensions = HudDimensions {
        screen_width: 1280,
        screen_height: 720,
        bracket_width: 0,
        bracket_height: 0,
        original_x: 0,
        total_width: 0,
        image_width: 0,
    };
    e.call_log = Some(vec![]);
    let hud = HudLayout {
        menu: menu.addr(),
        checked: true,
    };
    create_info_subtitles(&mut e, hud, dimensions).unwrap();
    let calls = e.call_log.take().unwrap();
    let y = calls
        .iter()
        .find(|(address, words)| {
            *address == 0x00a0_12d0 && words[0] == 0x0107_30d4 && words[1] == 0xfa2
        })
        .unwrap();
    assert_eq!(
        y.1,
        args![0x0107_30d4_u32, 0xfa2_u32, 230.0_f32, 1_u32].to_vec()
    );
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_11b0 && words == &args![0x0107_3110_u32, 0xfa2_u32]
    }));
    assert!(!calls.iter().any(|(address, words)| {
        *address == 0x00a0_11b0 && words == &args![0x0107_30d4_u32, 0xfa2_u32]
    }));
}

#[test]
fn damage_threshold_uses_exact_clamp_arity_and_clears_second_perk_output_late() {
    let mut e = Engine::new();
    e.map(0x011c_a000, 0x1000);
    e.mem.set_u32(0x011c_a278, 0x7000);
    let player: Ptr = Ptr::new(e.mem.alloc(0x200));
    let target: Ptr = Ptr::new(e.mem.alloc(0x200));
    let process = e.mem.alloc(0x20);
    let target_table = e.mem.alloc(0x20);
    let process_table = e.mem.alloc(0x200);
    e.mem.set_u32(target.addr() + 0xa4, target_table);
    e.mem.set_u32(target_table + 0x0c, 0x0f00_0001);
    e.mem.set_u32(process, process_table);
    e.mem.set_u32(process_table + 0x148, 0x0f00_0002);
    e.register_double(0x0f00_0001, move |_, words| {
        assert_eq!(words, &[target.addr() + 0xa4, 0x4c]);
        Ret {
            st0: 10.0,
            ..Ret::default()
        }
    });
    e.register_double(0x0f00_0002, move |_, words| {
        assert_eq!(words, &[process]);
        Ret::default()
    });
    e.register_double(0x0040_4010, |_, words| {
        assert_eq!(words.len(), 2);
        let value = if words[0] == 0 {
            f32::from_bits(words[1])
        } else {
            assert_eq!(words[1], 0.0_f32.to_bits());
            f32::from_bits(words[0])
        };
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    });
    e.register_double(0x008d_8520, move |_, words| {
        assert_eq!(words, &[player.addr()]);
        Ret {
            eax: process,
            ..Ret::default()
        }
    });
    e.register_double(0x005e_58f0, move |e, words| {
        assert_eq!(words.len(), 5);
        if words[0] == 0x3a {
            assert_eq!(words[1], player.addr());
            assert_eq!(words[2], 0x7000);
            assert_eq!(words[3], target.addr());
            assert_eq!(e.mem.f32(words[4]), 0.0);
            e.mem.set_f32(words[4], 2.0);
            e.mem.set_f32(words[4] + 4, 9.0);
        } else {
            assert_eq!(words[0], 0x38);
            assert_eq!(words[1], target.addr());
            assert_eq!(words[2], player.addr());
            assert_eq!(words[3], 0x7000);
            assert_eq!(e.mem.f32(words[4]), 0.0);
            e.mem.set_f32(words[4], 3.0);
        }
        Ret::default()
    });
    assert_eq!(fn_007700f0(&mut e, player, target), 11.0);
}

#[test]
fn create_ddt_icons_use_distinct_offsets_and_hardcore_child_order() {
    let mut e = Engine::new();
    e.map(0x0100_0000, 0x0080_0000);
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    for (address, value) in [
        (0x0102_0998, 5.0),
        (0x0102_40b8, 16.0),
        (0x0102_f070, 32.0),
        (0x0107_2f00, 165.0),
        (0x0106_c948, 150.0),
        (0x0102_0758, 10.0),
    ] {
        e.mem.set_f64(address, value);
    }
    e.register_double(0x00a0_9030, |_, _| Ret {
        eax: 0x3ec,
        ..Ret::default()
    });
    e.register_double(0x00a0_8b20, |_, words| Ret {
        eax: words[1],
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    let hud = HudLayout {
        menu: menu.addr(),
        checked: true,
    };
    create_ddt_and_hardcore(&mut e, hud, 75.0).unwrap();
    let calls = e.call_log.as_ref().unwrap();
    let x = |tile, expected: f32| {
        let value = calls
            .iter()
            .find(|(address, words)| {
                *address == 0x00a0_12d0 && words[0] == tile && words[1] == 0xfa1
            })
            .unwrap()
            .1[2];
        assert_eq!(f32::from_bits(value), expected);
    };
    x(0x0107_2f38, 7.0);
    x(0x0107_2f28, -30.0);
    x(0x0107_2f08, -163.0);
    x(0x0107_2eec, 151.0);
    let children: Vec<_> = calls
        .iter()
        .filter(|(address, words)| *address == 0x00a0_8b20 && words[0] == 0x0107_2eec)
        .map(|(_, words)| words[1])
        .collect();
    assert_eq!(
        children,
        vec![
            0x0106_75c0,
            0x0106_75b8,
            0x0106_37d4,
            0x0105_afd0,
            0x0107_2ee4
        ]
    );
}
