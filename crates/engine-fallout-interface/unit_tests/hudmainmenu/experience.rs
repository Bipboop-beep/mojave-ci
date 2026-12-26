use super::*;

#[test]
fn xp_meter_inactive_mode_hides_six_tiles_then_zero_alpha_blocks_display() {
    use std::cell::Cell;
    use std::rc::Rc;

    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x2000);
    e.map(0x011a_0000, 0x2000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let player = e.mem.alloc(4);
    e.mem.set_u32(0x011d_ea3c, player);
    let mut tiles = [0_u32; 6];
    for (index, offset) in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec].into_iter().enumerate() {
        tiles[index] = e.mem.alloc(4);
        e.mem.set_u32(menu.addr() + offset, tiles[index]);
    }
    e.register_double(0x00a0_0940, |_, words| Ret {
        eax: match words {
            [0x0107_37fc, value] if *value == u32::MAX => 0x1111,
            [0x0107_37f4, value] if *value == u32::MAX => 0x2222,
            _ => panic!("unexpected XP trait name"),
        },
        ..Ret::default()
    });
    e.register_double(0x0095_3c20, move |_, words| {
        assert_eq!(words, &[player]);
        Ret::default()
    });
    e.register_double(0x0046_4e10, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: 0x3333,
            ..Ret::default()
        }
    });
    e.register_double(0x008d_51f0, |_, words| {
        assert_eq!(words, &[0x3333]);
        Ret::default()
    });
    let menu_mode = Rc::new(Cell::new(true));
    let menu_mode_for_double = menu_mode.clone();
    e.register_double(0x0070_2360, move |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: u32::from(menu_mode_for_double.get()),
            ..Ret::default()
        }
    });
    e.register_double(0x0070_23c0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x400,
            ..Ret::default()
        }
    });
    e.register_double(0x0044_ddc0, |_, words| {
        assert_eq!(words, &[0x011f_2250]);
        Ret::default()
    });
    e.register_double(0x0070_1740, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x1c8]);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert!(tiles.contains(&words[0]));
        assert_eq!(words[1..], [0xfa3, 0]);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        assert_eq!(words, &[tiles[0], 0xfa9, 0.0_f32.to_bits(), 1]);
        Ret::default()
    });
    e.register_double(0x00a0_7dc0, move |_, words| {
        assert_eq!(words, &[tiles[0], 0xfa9]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_update_xp_meter(&mut e, menu);
    assert_eq!(e.mem.u32(0x011d_9e84), 0x1111);
    assert_eq!(e.mem.u32(0x011d_9e80), 0x2222);
    assert_eq!(e.mem.u32(0x011a_010c) & 1, 1);
    assert_eq!(e.mem.u8(menu.addr() + 0x204), 0);
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x0070_0320)
            .count(),
        6
    );
    menu_mode.set(false);
    hud_main_menu_update_xp_meter(&mut e, menu);
    assert_eq!(e.mem.u8(menu.addr() + 0x204), 1);
}

#[test]
fn xp_meter_level_up_popup_preserves_sound_and_tile_sequence() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x2000);
    e.map(0x011a_0000, 0x2000);
    e.map(0x0101_0000, 0x10000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x011d_979c, 255.0);
    e.mem.set_u32(0x011a_010c, 2);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let meter = e.mem.alloc(4);
    let popup = e.mem.alloc(4);
    e.mem.set_u32(menu.addr() + 0xd8, meter);
    e.mem.set_u32(menu.addr() + 0xf0, popup);
    let player = e.mem.alloc(4);
    e.mem.set_u32(0x011d_ea3c, player);
    e.register_double(0x00a0_0940, |_, words| Ret {
        eax: match words[0] {
            0x0107_37fc => 0x1111,
            0x0107_37f4 => 0x2222,
            _ => panic!("unexpected XP trait"),
        },
        ..Ret::default()
    });
    e.register_double(0x0095_3c20, move |_, words| {
        assert_eq!(words, &[player]);
        Ret::default()
    });
    e.register_double(0x0046_4e10, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: 0x3333,
            ..Ret::default()
        }
    });
    e.register_double(0x008d_51f0, |_, words| {
        assert_eq!(words, &[0x3333]);
        Ret::default()
    });
    e.register_double(0x0070_2360, |_, words| {
        assert!(words.is_empty());
        Ret::default()
    });
    e.register_double(0x0044_ddc0, |_, words| {
        assert_eq!(words, &[0x011f_2250]);
        Ret::default()
    });
    e.register_double(0x0070_1740, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x1c8]);
        Ret::default()
    });
    e.register_double(0x00a0_11b0, move |_, words| {
        assert!(words == [meter, 0xfa9] || words == [popup, 0xfa9]);
        Ret::default()
    });
    e.register_double(0x00a0_7fc0, move |_, words| {
        assert!(words == [meter, 0xfa9] || words == [popup, 0xfa9]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x005c_7870, move |_, words| {
        assert_eq!(words, &[player]);
        Ret::default()
    });
    e.register_double(0x00a0_1230, move |_, words| {
        assert_eq!(words, &[popup, 0x100e]);
        Ret::default()
    });
    e.register_double(0x0045_3a70, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x4444,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_7550, |_, words| {
        assert_eq!(words[0], 0x4444);
        assert_ne!(words[1], 0);
        assert_eq!(words[2..], [0x0107_37d0, 0x121]);
        Ret {
            eax: 0x5555,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_8830, |_, words| {
        assert_eq!(words, &[0x5555, 0]);
        Ret::default()
    });
    e.register_double(0x0048_3710, |_, _| Ret::default());
    e.register_double(0x00a0_12d0, move |_, words| {
        assert_eq!(words, &[popup, 0xfa9, 0, 1]);
        Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert_eq!(
            words,
            &[popup, 0xfa9, 0, 255.0_f32.to_bits(), 0.5_f32.to_bits(), 0]
        );
        Ret::default()
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, &[0x011d_4324]);
        Ret {
            eax: 0x6666,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, move |_, words| {
        assert_eq!(words, &[popup, 0xfc4, 0x6666, 1]);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert!(words == [popup, 0xfa3, 1] || words == [popup, 0x100e, 1]);
        Ret::default()
    });
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 250,
            ..Ret::default()
        }
    });
    e.register_double(0x0071_5c60, move |_, words| {
        assert_eq!(words, &[popup, 0x100d, 250]);
        Ret::default()
    });
    hud_main_menu_update_xp_meter(&mut e, menu);

    // 0077d928 / 0077d944: with the level-up deferred and hidden (flags 4 | 8), the
    // finished and zero-alpha reads take the popup tile at this+0xf0, not the meter.
    e.mem.set_u32(0x011a_010c, 0xc);
    e.mem.set_u8(menu.addr() + 0x204, 0);
    e.register_double(0x00a0_11b0, move |_, words| {
        assert!(words == [meter, 0xfa9] || words == [popup, 0xfa9]);
        Ret {
            st0: if words[0] == meter { 1.0 } else { 0.0 },
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_7fc0, move |_, words| {
        assert!(words == [meter, 0xfa9] || words == [popup, 0xfa9]);
        Ret {
            eax: u32::from(words[0] == popup),
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert_eq!(words, &[popup, 0x100e, 0]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_update_xp_meter(&mut e, menu);
    assert_eq!(e.mem.u8(menu.addr() + 0x204), 1);
    assert_eq!(e.mem.u32(0x011a_010c), 8);
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls.last().unwrap(),
        &(0x0070_0320, args![popup, 0x100e_u32, 0_u32].to_vec())
    );
}

#[test]
fn xp_gain_start_interpolates_previous_total_then_populates_six_tiles() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x2000);
    e.map(0x0101_0000, 0x10000);
    e.mem.set_u32(0x011d_9e84, 0x1111);
    e.mem.set_u32(0x011d_9e80, 0x2222);
    e.mem.set_f32(0x011d_979c, 255.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    let menu = e.new_object::<HUDMainMenu>();
    let mut tiles = [0_u32; 6];
    for (index, offset) in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec].into_iter().enumerate() {
        tiles[index] = e.mem.alloc(4);
        e.mem.set_u32(menu.addr() + offset, tiles[index]);
    }
    let player = e.mem.alloc(0xa8);
    e.mem.set_u32(0x011d_ea3c, player);
    e.put_vtable(0x0300_7000, &[0, 0, 0, 0x0300_7010]);
    e.mem.set_u32(player + 0xa4, 0x0300_7000);
    e.register_double(0x0041_a250, |_, _| Ret::default());
    e.register_double(0x0045_3a70, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x4444,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_7550, |_, words| {
        assert_eq!(words[0], 0x4444);
        assert_ne!(words[1], 0);
        assert_eq!(words[2..], [0x0107_37e0, 0x121]);
        Ret {
            eax: 0x5555,
            ..Ret::default()
        }
    });
    e.register_double(0x0041_8900, |_, words| {
        assert_eq!(words[1], 0x5555);
        Ret::default()
    });
    e.register_double(0x0048_3710, |_, _| Ret::default());
    e.register_double(0x00ad_8830, |_, words| {
        assert_eq!(words[1], 0);
        Ret::default()
    });
    e.register_double(0x0300_7010, move |_, words| {
        assert_eq!(words, &[player + 0xa4, 0x18]);
        Ret {
            st0: 150.0,
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 150,
        ..Ret::default()
    });
    e.register_double(0x0087_f9f0, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0064_8b50, |_, words| Ret {
        eax: match words {
            [1] => 100,
            [2] => 200,
            _ => panic!("unexpected required XP level"),
        },
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, move |_, words| {
        assert_eq!(words[0], tiles[3]);
        Ret {
            st0: match words[1] {
                0x1111 => 0.0,
                0x2222 => 1.0,
                _ => panic!("unexpected XP meter trait"),
            },
            ..Ret::default()
        }
    });
    e.register_double(0x004b_3ab0, |_, words| {
        assert_eq!(
            words,
            &[
                0.0_f32.to_bits(),
                1.0_f32.to_bits(),
                100.0_f32.to_bits(),
                200.0_f32.to_bits(),
                130.0_f32.to_bits()
            ]
        );
        Ret {
            st0: 0.4,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_4010, |_, words| {
        assert_eq!(words, &[0.4_f32.to_bits(), 0]);
        Ret {
            st0: 0.4,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_ebd0, |_, words| {
        assert_eq!(words, &[0.4_f32.to_bits(), 1.0_f32.to_bits()]);
        Ret {
            st0: 0.4,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        if words[0] == tiles[3] && words[1] == 0xfa1 {
            assert_eq!(words[2..], [0.4_f32.to_bits(), 1]);
        } else {
            assert!(tiles.contains(&words[0]));
            assert_eq!(words[1..], [0xfa9, 0, 1]);
        }
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert!(tiles.contains(&words[0]));
        assert_eq!(words[1..], [0xfa3, 1]);
        Ret::default()
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, &[0x011d_3bd4]);
        Ret {
            eax: 0x6666,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, move |e, words| {
        assert!(tiles.contains(&words[0]));
        assert_eq!(words[1], 0xfc4);
        assert_eq!(words[3], 1);
        if words[0] == tiles[1] {
            e.mem.set_u32(0x011d_9e7c, 7);
        } else if words[0] == tiles[4] {
            e.mem.set_u32(0x011d_9e78, 8);
        }
        Ret::default()
    });
    e.register_double(0x0040_6d00, |_, words| {
        assert_eq!(words[1], 16);
        assert!(words[2] == 0x0107_34b0 || words[2] == 0x0102_0774);
        Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert!(tiles.contains(&words[0]));
        assert_eq!(
            words[1..],
            [0xfa9, 0, 255.0_f32.to_bits(), 2.0_f32.to_bits(), 0]
        );
        Ret::default()
    });
    e.call_log = Some(vec![]);
    xp_start_gain(&mut e, menu, 20, false);
    let formatted: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0040_6d00)
        .map(|(_, words)| words[3])
        .collect();
    assert_eq!(formatted, vec![20, 7, 8]);
}

#[test]
fn xp_animation_fades_all_six_tiles_after_position_and_meter_finish() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_0000, 0x10000);
    e.mem.set_u32(0x011d_9e84, 0x1111);
    e.mem.set_u32(0x011d_9e80, 0x2222);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    let menu = e.new_object::<HUDMainMenu>();
    let mut tiles = [0_u32; 6];
    for (index, offset) in [0xd8, 0xdc, 0xe0, 0xe4, 0xe8, 0xec].into_iter().enumerate() {
        tiles[index] = e.mem.alloc(4);
        e.mem.set_u32(menu.addr() + offset, tiles[index]);
    }
    e.register_double(0x00a0_7f30, move |_, words| {
        assert_eq!(words, &[tiles[3], 0xfa1]);
        Ret::default()
    });
    e.register_double(0x00a0_11b0, move |e, words| {
        if words == [tiles[0], 0xfa9] {
            let reads = e.mem.u32(0x011d_9e90);
            e.mem.set_u32(0x011d_9e90, reads + 1);
            if reads == 1 {
                e.mem.set_f32(0x0101_62c0, 3.0);
            }
        }
        Ret {
            st0: if words == [tiles[3], 0x1111] {
                0.0
            } else if words == [tiles[3], 0x2222] {
                1.0
            } else if words[1] == 0xfa9 && tiles.contains(&words[0]) {
                80.0
            } else {
                panic!("unexpected XP animation trait")
            },
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_7fc0, move |_, words| {
        assert!(words == [tiles[3], 0xfa1] || words == [tiles[0], 0xfa9]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1230, move |_, words| {
        assert_eq!(words, &[tiles[3], 0x100f]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert_eq!(words, &[tiles[3], 0x100f, 0]);
        Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert!(tiles.contains(&words[0]));
        let duration = if words[0] == tiles[0] {
            2.0_f32
        } else {
            3.0_f32
        };
        assert_eq!(
            words[1..],
            [0xfa9, 80.0_f32.to_bits(), 0, duration.to_bits(), 0]
        );
        Ret::default()
    });
    e.call_log = Some(vec![]);
    xp_animate_current(&mut e, menu, true, true, false, false);
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x00a0_7c60)
            .count(),
        6
    );
}

#[test]
fn clear_xp_meter_resets_shared_state_with_or_without_hud() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011a_0000, 0x2000);
    e.mem.set_u32(0x011a_010c, 8);
    hud_main_menu_clear_xp_meter_finished_moving(&mut e);
    assert_eq!(e.mem.u32(0x011a_010c), 1);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u8(menu.addr() + 0x204, 1);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011a_010c, 4);
    hud_main_menu_clear_xp_meter_finished_moving(&mut e);
    assert_eq!(e.mem.u8(menu.addr() + 0x204), 0);
    assert_eq!(e.mem.u32(0x011a_010c), 1);
}
