use super::*;

#[test]
fn radiation_sound_ignores_updates_before_hud_creation() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.call_log = Some(vec![]);
    hud_main_menu_set_radiation_level(&mut e, 1.0, 2.0);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn radiation_sound_passes_pending_words_to_sound_factory() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(tile(menu, 0x13), 0x5130);
    e.register_double(0x00ad_8ce0, |_, _| Ret::default());
    e.register_double(0x0045_3a70, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x6200,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_7550, |_, words| {
        assert_eq!(words.len(), 4);
        assert_eq!(words[0], 0x6200);
        assert_ne!(words[1], 0);
        assert_eq!(words[2..], [0x0107_3498, 0x11]);
        Ret {
            eax: 0x6300,
            ..Ret::default()
        }
    });
    e.register_double(0x0041_8900, |_, words| {
        assert_eq!(words[1], 0x6300);
        Ret::default()
    });
    e.register_double(0x0048_3710, |_, _| Ret::default());
    e.register_double(0x00ad_8830, |_, words| {
        assert_eq!(words[1], 0);
        Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, _| Ret {
        st0: 1_000_000.0,
        ..Ret::default()
    });
    e.register_double(0x0082_5c00, |_, _| Ret::default());
    hud_main_menu_set_radiation_level(&mut e, 0.0, 1.0);
}

#[test]
fn target_type_clears_tracking_flags_for_null_target() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(tile(menu, 0x3e), 0x4000);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.register_double(0x00a0_11b0, |_, _| Ret::default());
    hud_main_menu_set_target_type(&mut e, Ptr::NULL, true);
    assert_eq!(e.mem.u8(0x011d_96ba), 0);
    assert_eq!(e.mem.u8(0x011d_96b9), 1);
}

#[test]
fn positive_radiation_sets_expiry_sum_and_activity_marker() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0107_3000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(tile(menu, 0x13), 0x5130);
    e.mem.set_f64(0x0107_3490, 250.0);
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 100,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_update_radiation_meter_conditions(&mut e, menu, 2.0, 3.0);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls.iter().any(|(address, words)| *address == 0x00a0_12d0
        && words == &args![0x5130_u32, 0x100a_u32, 350.0_f32, 1_u32]));
    assert!(calls.iter().any(|(address, words)| *address == 0x00a0_12d0
        && words == &args![0x5130_u32, 0x1009_u32, 5.0_f32, 1_u32]));
    assert!(calls.iter().any(|(address, words)| *address == 0x0070_0320
        && words == &args![0x5130_u32, 0x100b_u32, 1_u32]));
}

#[test]
fn status_icon_high_tier_uses_shared_blink_alpha_without_advancing() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let threshold = e.mem.alloc(4);
    e.mem.set_f32(threshold, 5.0);
    e.mem.set_f32(0x011d_9b04, 0.75);
    e.register_double(0x0040_3e20, move |_, words| {
        assert_eq!(words, &[0x011d_07fc]);
        Ret {
            eax: threshold,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    fn_00773e90(&mut e, Ptr::NULL, Ptr::new(0x4444), 6.0, false);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls
        .iter()
        .any(|(address, words)| *address == 0x0070_0320
            && words == &args![0x4444_u32, 0xff4_u32, 2_u32]));
    assert!(calls.iter().any(|(address, words)| *address == 0x00a0_12d0
        && words == &args![0x4444_u32, 0xfa9_u32, 0.75_f32, 1_u32]));
    assert!(!calls.iter().any(|(address, _)| *address == 0x0082_5c00));
}

#[test]
fn radiation_meter_skips_finished_idle_state() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011a_0000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(tile(menu, 0x13), 0x5130);
    e.mem.set_u32(0x011a_0120, 4);
    e.register_double(0x00a0_11b0, |_, _| Ret::default());
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 100,
        ..Ret::default()
    });
    e.register_double(0x0050_98e0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_update_radiation_meter(&mut e, menu);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 3);
}

#[test]
fn quest_text_update_queues_normal_priority_with_stored_fonts() {
    let mut e = Engine::new();
    let update = e.mem.alloc(0x324);
    e.register_double(0x0040_1000, move |_, words| {
        assert_eq!(words, &[0x324]);
        Ret {
            eax: update,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d30, |_, _| Ret::default());
    e.register_double(0x0076_baa0, move |_, words| {
        assert_eq!(words, &[update]);
        Ret::default()
    });
    fn_0076b960(&mut e, Ptr::new(1), Ptr::new(2), 0, 750, 5, 6, Ptr::new(3));
    assert_eq!(e.mem.u32(update + 0x210), 750);
    assert_eq!(e.mem.u32(update + 0x214), 0);
    assert_eq!(e.mem.u32(update + 0x218), 5);
    assert_eq!(e.mem.u32(update + 0x21c), 6);
}

#[test]
fn heading_between_locations_uses_three_float_output_and_degrees() {
    let mut e = Engine::new();
    e.map(0x0102_f000, 0x1000);
    e.mem.set_f64(0x0102_f248, 57.295_776_367_187_5);
    e.register_double(0x0043_9ef0, |e, words| {
        assert_eq!(words.len(), 3);
        assert_eq!(words[0], 0x2222);
        assert_eq!(words[2], 0x1111);
        e.mem.set_f32(words[1], 0.0);
        e.mem.set_f32(words[1] + 4, 1.0);
        e.mem.set_f32(words[1] + 8, 9.0);
        Ret::default()
    });
    e.register_double(0x004b_1460, |_, words| {
        assert_eq!(words, &[0.0_f32.to_bits()]);
        Ret {
            st0: 1.0,
            ..Ret::default()
        }
    });
    e.register_double(0x004b_1480, |_, words| Ret {
        st0: f64::from(f32::from_bits(words[0])),
        ..Ret::default()
    });
    let heading =
        hud_main_menu_heading_between_locations(&mut e, Ptr::new(0x1111), Ptr::new(0x2222));
    assert_eq!(heading, 57.295_776_f32 as f64);
}

#[test]
fn status_mode_refreshes_five_labels_and_all_three_limb_icons() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    let player = e.mem.alloc(0x200);
    let table = e.mem.alloc(0x20);
    e.mem.set_u32(player + 0xa4, table);
    e.mem.set_u32(table + 8, 0x0f00_0010);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, player);
    let threshold = e.mem.alloc(4);
    e.mem.set_f32(threshold, 0.0);
    e.register_double(0x0040_3df0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x0064_6800, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    e.register_double(0x0f00_0010, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0040_3e20, move |_, _| Ret {
        eax: threshold,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    // The blink of the last limb icon (00773e3e pushes 1): its clock, settings and clamp.
    e.map(0x0101_0000, 0x2_0000);
    e.map(0x011f_6000, 0x1000);
    e.register_double(0x0082_5c00, |_, _| Ret::default());
    e.register_double(0x0053_30e0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_update_status_mode_ui(&mut e, menu, true);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0040_3df0)
            .count(),
        5
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0064_6800)
            .count(),
        6
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0f00_0010)
            .count(),
        4
    );
    // 00773cf2..00773e40: GetActorValue gets only the id after `this`.
    let ids: Vec<&[u32]> = calls
        .iter()
        .filter(|(address, _)| *address == 0x0f00_0010)
        .map(|(_, words)| &words[1..])
        .collect();
    assert_eq!(ids, [&[0x36][..], &[0x49], &[0x4b], &[0x4a]]);
    // Status mode: only the 0x4a icon advances the shared blink.
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0082_5c00)
            .count(),
        1
    );
}

#[test]
fn enemy_health_reloads_hud_tile_after_name_callback() {
    let (mut e, meter) = meter_engine();
    e.map(0x011d_e000, 0x1000);
    let original_menu = e.new_object::<HUDMainMenu>();
    let replacement_menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, original_menu.addr());
    e.mem.set_u32(original_menu.addr() + 0x80, meter.addr());
    e.mem.set_u32(original_menu.addr() + 0x84, 0x3000);
    e.mem.set_u32(replacement_menu.addr() + 0x84, 0x4000);
    let enemy: Ptr = Ptr::new(e.mem.alloc(0x200));
    let values_table = e.mem.alloc(0x20);
    e.mem.set_u32(enemy.addr() + 0xa4, values_table);
    e.mem.set_u32(values_table, 0x0f00_0020);
    e.mem.set_u32(values_table + 8, 0x0f00_0021);
    e.register_double(0x0f00_0020, |_, words| {
        assert_eq!(words[1], 0x10);
        Ret {
            eax: 100,
            ..Ret::default()
        }
    });
    e.register_double(0x0f00_0021, |_, words| {
        assert_eq!(words[1], 0x10);
        Ret {
            eax: 25,
            ..Ret::default()
        }
    });
    e.register_double(0x0047_7ba0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    e.register_double(0x005e_58f0, |e, words| {
        assert_eq!(words[0..2], [0x2f, 0]);
        e.mem.set_f32(words[2], 0.0);
        Ret::default()
    });
    e.register_double(0x0055_d520, move |e, words| {
        assert_eq!(words, &[enemy.addr()]);
        e.mem.set_u32(0x011d_96c0, replacement_menu.addr());
        Ret {
            eax: 0x9090,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words, &[0x4000, 0xfc4, 0x9090, 1]);
        Ret::default()
    });
    hud_main_menu_update_enemy_health(&mut e, original_menu, enemy);
    assert_eq!(e.mem.f32(0x011d_97b8), 0.25);
}

#[test]
fn sneak_update_uses_detail_label_without_starting_alert_fade() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, 0x1234);
    e.mem.set_u32(tile(menu, 0x18), 0x1818);
    e.register_double(0x0095_3c50, |e, words| {
        assert_eq!(words[0], 0x1234);
        e.mem.set_u8(words[1], 1);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, &[0x011d_4804]);
        Ret {
            eax: 0x9090,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words, &[0x1818, 0xfc4, 0x9090, 1]);
        Ret::default()
    });
    e.register_double(0x00a0_8070, |_, _| Ret::default());
    e.register_double(0x00a0_7fc0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_update_sneak(&mut e, menu);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls
        .iter()
        .any(|(address, words)| *address == 0x0070_0320
            && words == &args![0x1818_u32, 0xff4_u32, 2_u32]));
    assert!(calls.iter().any(|(address, words)| *address == 0x0070_0320
        && words == &args![0x1818_u32, 0x1004_u32, 0_u32]));
    assert!(!calls.iter().any(|(address, _)| *address == 0x00a0_7c60));
}

#[test]
fn idle_timeout_uses_x87_invalid_conversion_and_quiets_fade_inputs() {
    assert_eq!(fistp_i64_low(f64::INFINITY), 0);
    assert_eq!(fistp_i64_low(f64::NEG_INFINITY), 0);
    assert_eq!(fistp_i64_low(f64::NAN), 0);
    assert_eq!(fistp_i64_low(1.9), 1);
    assert_eq!(fistp_i64_low(-1.9), u32::MAX);
    assert_eq!(
        quiet_f32(f32::from_bits(0x7f80_0001)).to_bits(),
        0x7fc0_0001
    );
}

/// 00774090: the transition branch fades each radiation tile from its own alpha
/// (007744c5..0077458c), and the bar position clamps with 00404010(bounded, 0.0)
/// (0077433f, 007743b9).
#[test]
fn radiation_transition_fades_each_tile_from_its_own_alpha() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    e.map(0x011a_0000, 0x1000);
    e.map(0x0101_0000, 0x10000);
    e.map(0x0107_3000, 0x1000);
    e.mem.set_f32(0x0101_622c, 0.5);
    e.mem.set_f32(0x011d_979c, 0.75);
    e.mem.set_u32(0x011a_0120, 2);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    for (id, item) in [
        (0x11, 0x5110_u32),
        (0x12, 0x5120),
        (0x13, 0x5130),
        (0x14, 0x5140),
        (0x3d, 0x53d0),
    ] {
        e.mem.set_u32(tile(menu, id), item);
    }
    let player = e.mem.alloc(0x100);
    e.mem.set_u32(0x011d_ea3c, player);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(player + 0xa4, table);
    e.mem.set_u32(table + 8, 0x0300_0008);
    e.register_double(0x0300_0008, |_, _| Ret {
        eax: 7,
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match (words[0], words[1]) {
            (0x5110, 0xfa9) => 0.125,
            (0x5120, 0xfa9) => 0.25,
            (0x5130, 0xfa9) => 0.375,
            (0x5140, 0xfa9) => 0.5,
            _ => 0.0,
        },
        ..Ret::default()
    });
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 100,
        ..Ret::default()
    });
    e.register_double(0x0050_98e0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0040_ebd0, |_, _| Ret {
        st0: 7.0,
        ..Ret::default()
    });
    for address in [
        0x00a0_7fc0,
        0x00a0_1230,
        0x0040_4010,
        0x004b_3ab0,
        0x00ec_62c0,
        0x0064_7b70,
        0x0040_6d00,
        0x00a0_1350,
        0x00a0_12d0,
        0x0070_0320,
        0x00a0_7c60,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    hud_main_menu_update_radiation_meter(&mut e, menu);
    let log = e.call_log.as_ref().unwrap();
    let of = |address: u32| -> Vec<Vec<u32>> {
        log.iter()
            .filter(|(a, _)| *a == address)
            .map(|(_, words)| words.clone())
            .collect()
    };
    assert_eq!(
        of(0x00a0_7c60),
        [
            (0x5110_u32, 0.125_f32),
            (0x5120, 0.25),
            (0x5130, 0.375),
            (0x5140, 0.5)
        ]
        .iter()
        .map(|&(item, start)| args![item, 0xfa9_u32, start, 0.75_f32, 0.5_f32, 0_u32].to_vec())
        .collect::<Vec<_>>()
    );
    assert_eq!(of(0x0040_4010), vec![args![7.0_f32, 0.0_f32].to_vec(); 2]);
}

/// 007738c0 (00773906 TEST AH,0x41 / JNZ): a NaN sum takes the fade-out branch.
#[test]
fn radiation_level_fades_the_sound_for_a_nan_sum() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.register_double(0x00ad_8ce0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00ad_8da0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_set_radiation_level(&mut e, f32::NAN, 0.0);
    let sound = menu.addr() + 0x1ac;
    assert_eq!(
        e.call_log.as_ref().unwrap(),
        &vec![
            (0x00ad_8ce0, args![sound].to_vec()),
            (0x00ad_8da0, args![sound, 500_u32].to_vec()),
        ]
    );
}

/// 0077eaf0 (0077ed12 TEST AH,0x41 / JNZ): a NaN limb ratio takes the format 01073830;
/// it is not broken (0077ed87 TEST AH,0x44 / JP).
#[test]
fn crippled_guy_nan_limb_takes_the_low_format() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x011a_0000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.map(0x0102_0000, 0x1000);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_0998, 5.0);
    let hud = e.new_object::<HUDMainMenu>();
    let player = e.mem.alloc(0xa8);
    e.mem.set_u32(0x011d_ea3c, player);
    let mut list_slots = [0_u32; 3];
    list_slots[2] = 0x0300_9408;
    e.put_vtable(0x0300_9400, &list_slots);
    e.mem.set_u32(player + 0x94, 0x0300_9400);
    let mut value_slots = [0_u32; 9];
    value_slots[3] = 0x0300_a40c;
    value_slots[8] = 0x0300_a420;
    e.put_vtable(0x0300_a400, &value_slots);
    e.mem.set_u32(player + 0xa4, 0x0300_a400);
    e.register_double(0x0300_9408, |_, _| Ret::default());
    e.register_double(0x0300_a420, |_, _| Ret {
        st0: 100.0,
        ..Ret::default()
    });
    e.register_double(0x0300_a40c, |_, words| Ret {
        st0: if words[1] == 0x19 { f64::NAN } else { 100.0 },
        ..Ret::default()
    });
    for address in [
        0x00ec_62c0,
        0x0040_6d00,
        0x00a0_1350,
        0x0070_0320,
        0x00a0_7c60,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    hud_main_menu_show_crippled_guy(&mut e, hud);
    let log = e.call_log.as_ref().unwrap();
    let formats: Vec<u32> = log
        .iter()
        .filter(|(a, words)| *a == 0x0040_6d00 && words[2] != 0x0107_3868)
        .map(|(_, words)| words[2])
        .collect();
    assert_eq!(
        formats,
        vec![
            0x0107_3830,
            0x0107_3850,
            0x0107_3850,
            0x0107_3850,
            0x0107_3850,
            0x0107_3850
        ]
    );
    let states: Vec<u32> = log
        .iter()
        .filter(|(a, _)| *a == 0x0070_0320)
        .map(|(_, words)| words[2])
        .collect();
    assert_eq!(states, vec![1; 6]);
}
