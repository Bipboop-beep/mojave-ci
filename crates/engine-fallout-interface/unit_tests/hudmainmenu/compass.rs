use super::*;

#[test]
fn compass_angle_uses_both_value_vectors_and_wraps_either_side() {
    for (direction, expected_positive) in [(0.0, true), (4.0, true), (f64::NAN, false)] {
        let mut e = Engine::new();
        e.map(0x011d_e000, 0x1000);
        e.map(0x0101_f000, 0x1000);
        e.map(0x0102_f000, 0x1000);
        e.map(0x0107_3000, 0x1000);
        e.mem.set_f64(0x0101_ff58, -std::f64::consts::PI);
        e.mem.set_f64(0x0101_ff48, 2.0 * std::f64::consts::PI);
        e.mem.set_f64(0x0101_ff40, std::f64::consts::PI);
        e.mem.set_f64(0x0102_f248, 57.295_776);
        e.mem.set_f64(0x0107_34f8, 1.45);
        let player = e.mem.alloc(4);
        e.mem.set_u32(0x011d_ea3c, player);
        let mut slots = [0_u32; 0xb0];
        slots[0x2bc / 4] = 0x0300_1234;
        e.put_vtable(0x0300_0000, &slots);
        e.mem.set_u32(player, 0x0300_0000);
        e.register_double(0x0043_9ef0, |e, words| {
            assert_eq!(words.len(), 3);
            assert_eq!(words[2], words[0] + 12);
            assert_eq!(e.mem.f32(words[0]), 1.0);
            assert_eq!(e.mem.f32(words[0] + 4), 2.0);
            assert_eq!(e.mem.f32(words[2]), 4.0);
            assert_eq!(e.mem.f32(words[2] + 4), 5.0);
            e.mem.set_f32(words[1], -3.0);
            e.mem.set_f32(words[1] + 4, -3.0);
            e.mem.set_f32(words[1] + 8, -3.0);
            Ret {
                eax: words[1],
                ..Ret::default()
            }
        });
        e.register_double(0x004b_1550, move |e, words| {
            assert_eq!(e.mem.f32(words[0]), -3.0);
            Ret {
                st0: direction,
                ..Ret::default()
            }
        });
        let heading = if direction == 0.0 { 4.0 } else { 0.0 };
        e.register_double(0x0300_1234, move |_, words| {
            assert_eq!(words.len(), 2);
            assert_eq!(words[1], 0);
            Ret {
                st0: heading,
                ..Ret::default()
            }
        });
        let result = hud_main_menu_get_compass_angle(&mut e, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0);
        if expected_positive {
            assert!((189.0..191.0).contains(&result));
        } else {
            assert!(result.is_nan());
        }
    }
}

#[test]
fn blink_tile_clamps_period_then_handles_cap_and_negative_alpha() {
    let mut e = Engine::new();
    e.map(0x011d_1000, 0x5000);
    e.map(0x011d_9000, 0x2000);
    e.map(0x0102_1000, 0x1000);
    e.mem.set_f64(0x0102_1928, 3.0);
    e.mem.set_f32(0x011d_979c, 1.0);
    for (address, value) in [
        (0x011d_1d54, 9),
        (0x011d_30d8, 3),
        (0x011d_4d44, 5),
        (0x011d_2bd4, 7),
        (0x011d_3c94, 8),
        (0x011d_30f0, 9),
        (0x011d_24f0, 3),
        (0x011d_46cc, 4),
        (0x011d_3924, 5),
    ] {
        e.mem.set_i32(address, value);
    }
    let tile = e.mem.alloc(0x40);
    e.mem.set_f32(tile + 0x14, 3.0);
    e.register_double(0x00a0_0940, |_, words| {
        assert_eq!(words, &[0x0107_3500, u32::MAX]);
        Ret {
            eax: 0x1200,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_d4d0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x004b_3ab0, move |e, words| {
        let count = e.mem.u32(tile + 0x20);
        e.mem.set_u32(tile + 0x20, count + 1);
        if count == 0 {
            assert_eq!(f32::from_bits(words[4]), 81.0);
            assert_eq!(f32::from_bits(words[2]), 81.0);
        } else {
            assert_eq!(f32::from_bits(words[4]), 20.0);
            assert_eq!(f32::from_bits(words[2]), 25.0);
        }
        Ret {
            st0: if count == 2 { 3.0 } else { 0.5 },
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_11b0, move |e, words| {
        assert_eq!(words[0], tile);
        let value = match words[1] {
            0x1200 => e.mem.f32(tile + 0x14),
            0xfa9 => e.mem.f32(tile + 0x10),
            0x100e => e.mem.f32(tile + 0x18),
            _ => panic!("unexpected tile trait"),
        };
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_12d0, move |e, words| {
        assert_eq!(words[0], tile);
        assert_eq!(words.len(), 4);
        match words[1] {
            0xfa9 => e.mem.set_f32(tile + 0x10, f32::from_bits(words[2])),
            0x100e => e.mem.set_f32(tile + 0x18, f32::from_bits(words[2])),
            _ => panic!("unexpected tile trait"),
        }
        Ret::default()
    });
    e.register_double(0x0070_0320, move |e, words| {
        assert_eq!(&words[..2], &[tile, 0x1200]);
        e.mem.set_f32(tile + 0x14, words[2] as f32);
        Ret::default()
    });
    e.register_double(0x0084_d030, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 100,
        ..Ret::default()
    });
    blink_tile(&mut e, Ptr::new(tile), 100.0, 0.5);
    assert_eq!(e.mem.u32(0x011d_9e58) & 1, 1);
    assert_eq!(e.mem.u32(0x011d_9e54), 0x1200);
    assert_eq!(e.mem.f32(tile + 0x10), 0.5);
    assert_eq!(e.mem.f32(tile + 0x14), 3.0);
    e.mem.set_f32(tile + 0x10, 0.0);
    e.mem.set_f32(tile + 0x14, 1.0);
    blink_tile(&mut e, Ptr::new(tile), 20.0, 0.5);
    assert_eq!(e.mem.u32(tile + 0x20), 3);
    assert_eq!(e.mem.f32(tile + 0x10), 0.0);
    assert_eq!(e.mem.f32(tile + 0x14), 0.0);
    assert_eq!(e.mem.f32(tile + 0x18), 103.0);
}

#[test]
fn compass_reloads_callback_mutated_targets_and_vats_actor() {
    let mut e = Engine::new();
    for (base, size) in [
        (0x011d_0000, 0x6000),
        (0x011d_9000, 0x6000),
        (0x011c_d000, 0x1000),
        (0x0101_2000, 0x1000),
        (0x0101_1000, 0x1000),
        (0x0101_e000, 0x1000),
        (0x0101_f000, 0x1000),
        (0x0102_1000, 0x1000),
        (0x0102_f000, 0x1000),
        (0x0103_c000, 0x1000),
        (0x0107_0000, 0x1000),
        (0x0107_3000, 0x1000),
    ] {
        e.map(base, size);
    }
    e.mem.set_f64(0x0102_f248, 57.295_776);
    e.mem.set_f64(0x0103_c348, 360.0);
    e.mem.set_f32(0x0107_3608, 180.0);
    e.mem.set_f64(0x0107_0c80, 0.15);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_ff58, -std::f64::consts::PI);
    e.mem.set_f64(0x0101_ff48, 2.0 * std::f64::consts::PI);
    e.mem.set_f64(0x0101_ff40, std::f64::consts::PI);
    e.mem.set_f64(0x0107_34f8, 1.0);
    e.mem.set_f64(0x0102_17d8, 0.8);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f32(0x011d_9774, 0.75);
    e.mem.set_f32(0x011c_d7d8, 40.0);
    e.mem.set_f32(0x011c_dcbc, 2.0);
    e.mem.set_i32(0x011d_12cc, 10);
    e.mem.set_i32(0x011d_0bd8, 5);
    e.mem.set_i32(0x011d_32d0, 6);
    e.mem.set_u8(0x011d_96c4, 1);
    let second_limit_setting = e.mem.alloc(4);
    e.mem.set_i32(second_limit_setting, 20);
    let player = e.mem.alloc(0x710);
    let position = e.mem.alloc(12);
    let compass = e.mem.alloc(4);
    let compass_target = e.mem.alloc(0x84);
    let landmarks = e.mem.alloc(8);
    let objectives = e.mem.alloc(8);
    let actor_ticks = e.mem.alloc(8);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_i32(hud.addr() + 0x214, 100);
    let mut player_slots = [0_u32; 0xb0];
    player_slots[0x2bc / 4] = 0x0300_1010;
    player_slots[0x1f4 / 4] = 0x0300_1020;
    player_slots[0x22c / 4] = 0x0300_1030;
    e.put_vtable(0x0300_0000, &player_slots);
    e.mem.set_u32(player, 0x0300_0000);
    let mut compass_slots = [0_u32; 9];
    compass_slots[0x20 / 4] = 0x0300_2010;
    e.put_vtable(0x0300_2000, &compass_slots);
    e.mem.set_u32(compass, 0x0300_2000);
    e.register_double(0x0300_1010, |_, _| Ret {
        st0: 0.0,
        ..Ret::default()
    });
    e.register_double(0x0300_1020, move |_, _| Ret {
        eax: position,
        ..Ret::default()
    });
    e.register_double(0x0300_1030, |_, _| Ret::default());
    e.register_double(0x0300_2010, move |_, _| Ret {
        eax: compass_target,
        ..Ret::default()
    });
    e.register_double(0x00a0_0940, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x008d_6f30, |_, _| Ret {
        eax: 0x4000,
        ..Ret::default()
    });
    e.register_double(0x0055_5ad0, |_, _| Ret {
        st0: 0.0,
        ..Ret::default()
    });
    e.register_double(0x0040_8840, |_, words| Ret {
        st0: f64::from(f32::from_bits(words[0]).abs()),
        ..Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, _| Ret::default());
    e.register_double(0x004b_3ab0, |_, words| {
        assert_eq!(words.len(), 5);
        Ret {
            st0: 0.2,
            ..Ret::default()
        }
    });
    e.register_double(0x0094_8030, |_, _| Ret::default());
    e.register_double(0x0044_ddc0, |_, _| Ret::default());
    e.register_double(0x0040_3e20, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x0055_9450, |_, _| Ret::default());
    e.register_double(0x0095_2ba0, |_, _| Ret {
        eax: 0x7777,
        ..Ret::default()
    });
    e.register_double(0x0072_6070, move |e, words| {
        if words[0] == objectives + 4 {
            e.mem.set_u32(hud.addr() + 0x20c, 0);
        }
        Ret::default()
    });
    e.register_double(0x0043_d4d0, move |_, words| Ret {
        eax: if words[0] == 0x011c_d7d8 {
            second_limit_setting
        } else {
            words[0]
        },
        ..Ret::default()
    });
    e.register_double(0x0059_5d10, |_, _| Ret::default());
    e.register_double(0x0042_5fd0, |_, _| Ret::default());
    e.register_double(0x005a_e380, |_, _| Ret::default());
    hud_main_menu_update_compass(
        &mut e,
        Ptr::new(compass),
        Ptr::new(landmarks),
        Ptr::new(objectives),
        Ptr::new(actor_ticks),
    );
    assert_eq!(e.mem.u32(0x011d_9e68), 7);
    assert_eq!(e.mem.u32(0x011d_9e64), 0x0107_3618);
    assert_eq!(e.mem.u32(0x011d_9e60), 0x0107_360c);
    assert_eq!(e.mem.u32(0x011d_9e5c), 0x0107_3500);
    assert!((e.mem.f32(compass_target + 0x7c) - 0.05).abs() < 0.0001);
    assert_eq!(e.mem.f32(compass_target + 0x80), 0.0);
    assert_eq!(e.mem.u32(hud.addr() + 0x20c), 0);
    assert_eq!(e.mem.u8(0x011d_96c4), 0);

    let actor = e.mem.alloc(0x200);
    let replacement_actor = e.mem.alloc(0x200);
    let actor_position = e.mem.alloc(12);
    e.mem.set_f32(actor_position, 3.0);
    e.mem.set_f32(actor_position + 4, 4.0);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record, actor);
    e.mem.set_u8(record + 4, 1);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, record);
    let tile = e.mem.alloc(0x20);
    let tile_entry = e.mem.alloc(4);
    e.mem.set_u32(tile_entry, tile);
    let mut actor_slots = [0_u32; 0x80];
    actor_slots[0x1d0 / 4] = 0x0300_3010;
    actor_slots[0x1f4 / 4] = 0x0300_3020;
    e.put_vtable(0x0300_3000, &actor_slots);
    e.mem.set_u32(actor, 0x0300_3000);
    e.mem.set_u32(replacement_actor, 0x0300_3000);
    let mut actor_subobject_slots = [0_u32; 3];
    actor_subobject_slots[0x08 / 4] = 0x0300_3030;
    e.put_vtable(0x0300_3040, &actor_subobject_slots);
    e.mem.set_u32(actor + 0xa4, 0x0300_3040);
    e.register_double(0x0300_3010, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0300_3020, move |_, words| {
        assert_eq!(words[0], replacement_actor);
        Ret {
            eax: actor_position,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_3030, |_, words| {
        assert!(words[1] == 0x31 || words[1] == 0x30);
        Ret::default()
    });
    e.register_double(0x0055_9450, move |_, words| Ret {
        eax: if words[0] == actor_ticks + 4 {
            0x1234
        } else {
            0
        },
        ..Ret::default()
    });
    e.register_double(0x0059_5d10, |_, _| Ret {
        eax: 0x5678,
        ..Ret::default()
    });
    e.register_double(0x005a_e380, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0082_56d0, |_, _| Ret::default());
    e.register_double(0x0068_15c0, move |_, _| Ret {
        eax: slot,
        ..Ret::default()
    });
    e.register_double(0x0045_0ff0, move |e, _| {
        e.mem.set_u32(record, replacement_actor);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_9ef0, |_, words| Ret {
        eax: words[1],
        ..Ret::default()
    });
    e.register_double(0x004a_7290, |_, _| Ret {
        st0: 25.0,
        ..Ret::default()
    });
    e.register_double(0x004b_1550, |_, _| Ret {
        st0: 0.0,
        ..Ret::default()
    });
    e.register_double(0x0057_cbe0, move |e, words| {
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: tile_entry,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(&words[1..], &[0xfcc, 0x0107_350c, 1]);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        assert_eq!(words[0], tile);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |e, words| {
        assert_eq!(words[0], tile);
        if words[1] == 0xff4 {
            e.mem.set_u32(tile + 0x1c, words[2]);
        }
        Ret::default()
    });
    e.mem.set_i32(hud.addr() + 0x218, 180);
    e.call_log = Some(vec![]);
    hud_main_menu_update_compass(
        &mut e,
        Ptr::new(compass),
        Ptr::new(landmarks),
        Ptr::new(objectives),
        Ptr::new(actor_ticks),
    );
    assert_eq!(e.mem.u8(0x011d_96c4), 1);
    assert_eq!(e.mem.u32(tile + 0x1c), 2);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls.iter().any(|(addr, words)| {
        *addr == 0x00a0_12d0
            && words[0] == tile
            && words[1] == 0x0107_360c
            && (f32::from_bits(words[2]) - 2.2).abs() < 0.0001
    }));

    let first_marker = e.mem.alloc(4);
    let replacement_marker = e.mem.alloc(4);
    let replacement_position = e.mem.alloc(12);
    e.mem.set_u32(player + 0x6f4, first_marker);
    let mut marker_slots = [0_u32; 0x80];
    marker_slots[0x1f4 / 4] = 0x0300_4010;
    e.put_vtable(0x0300_4000, &marker_slots);
    e.mem.set_u32(replacement_marker, 0x0300_4000);
    e.register_double(0x0300_4010, move |_, words| {
        assert_eq!(words[0], replacement_marker);
        Ret {
            eax: replacement_position,
            ..Ret::default()
        }
    });
    e.register_double(0x0095_2ba0, |_, _| Ret::default());
    e.register_double(0x0072_6070, move |_, words| Ret {
        eax: if words[0] == objectives + 4 {
            0x3456
        } else {
            0
        },
        ..Ret::default()
    });
    e.register_double(0x0068_3520, move |e, words| {
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: tile_entry,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, move |e, words| {
        if words[2] == 0x0107_3534 {
            e.mem.set_u32(player + 0x6f4, replacement_marker);
        }
        Ret::default()
    });
    e.register_double(0x0055_9450, |_, _| Ret::default());
    e.register_double(0x0059_5d10, |_, _| Ret::default());
    e.mem.set_i32(hud.addr() + 0x218, 0);
    hud_main_menu_update_compass(
        &mut e,
        Ptr::new(compass),
        Ptr::new(landmarks),
        Ptr::new(objectives),
        Ptr::new(actor_ticks),
    );
    assert_eq!(e.mem.u32(player + 0x6f4), replacement_marker);

    let world_record = e.mem.alloc(8);
    let world_slot = e.mem.alloc(4);
    e.mem.set_u32(world_record, 0x6000);
    e.mem.set_u32(world_record + 4, first_marker);
    e.mem.set_u32(world_slot, world_record);
    e.mem.set_u32(player + 0x6f4, 0);
    e.register_double(0x0300_1030, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0094_8030, |_, _| Ret {
        eax: 0x9999,
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words[0], 0x9999);
        Ret {
            eax: world_slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0072_6070, |_, _| Ret::default());
    e.register_double(0x0044_0da0, move |e, words| {
        assert_eq!(words[0], first_marker);
        e.mem.set_u32(world_record + 4, replacement_marker);
        Ret::default()
    });
    e.register_double(0x0043_8ef0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0056_8cb0, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    hud_main_menu_update_compass(
        &mut e,
        Ptr::new(compass),
        Ptr::new(landmarks),
        Ptr::new(objectives),
        Ptr::new(actor_ticks),
    );
    assert_eq!(e.mem.u32(world_record + 4), replacement_marker);
}

/// `hud_main_menu_update_compass` with no landmarks, targets, objective
/// tiles or VATS actors; every squared distance is 25. Returns the engine
/// and the compass, landmark, objective and actor-tick pools.
fn compass_engine() -> (Engine, [u32; 4]) {
    let mut e = Engine::new();
    for (base, size) in [
        (0x011d_0000, 0x6000),
        (0x011d_9000, 0x6000),
        (0x011c_d000, 0x1000),
        (0x0101_1000, 0x1000),
        (0x0101_e000, 0x1000),
        (0x0101_f000, 0x1000),
        (0x0102_1000, 0x1000),
        (0x0102_f000, 0x1000),
        (0x0103_c000, 0x1000),
        (0x0107_0000, 0x1000),
        (0x0107_3000, 0x1000),
    ] {
        e.map(base, size);
    }
    e.mem.set_f64(0x0102_f248, 57.295_776);
    e.mem.set_f64(0x0103_c348, 360.0);
    e.mem.set_f32(0x0107_3608, 180.0);
    e.mem.set_f64(0x0107_0c80, 0.15);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_ff58, -std::f64::consts::PI);
    e.mem.set_f64(0x0101_ff48, 2.0 * std::f64::consts::PI);
    e.mem.set_f64(0x0101_ff40, std::f64::consts::PI);
    e.mem.set_f64(0x0107_34f8, 1.0);
    e.mem.set_f64(0x0102_17d8, 0.8);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f32(0x011d_9774, 0.75);
    e.mem.set_i32(0x011d_12cc, 10);
    e.mem.set_i32(0x011d_0bd8, 5);
    let player = e.mem.alloc(0x710);
    let position = e.mem.alloc(12);
    let compass = e.mem.alloc(4);
    let landmarks = e.mem.alloc(8);
    let objectives = e.mem.alloc(8);
    let actor_ticks = e.mem.alloc(8);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_i32(hud.addr() + 0x214, 100);
    e.mem.set_i32(hud.addr() + 0x218, 180);
    let mut player_slots = [0_u32; 0x130];
    player_slots[0x2bc / 4] = 0x0300_1010;
    player_slots[0x1f4 / 4] = 0x0300_1020;
    player_slots[0x22c / 4] = 0x0300_1030;
    player_slots[0x488 / 4] = 0x0300_1040;
    e.put_vtable(0x0300_0000, &player_slots);
    e.mem.set_u32(player, 0x0300_0000);
    let mut compass_slots = [0_u32; 9];
    compass_slots[0x20 / 4] = 0x0300_2010;
    e.put_vtable(0x0300_2000, &compass_slots);
    e.mem.set_u32(compass, 0x0300_2000);
    e.register_double(0x0300_1010, |_, _| Ret::default());
    e.register_double(0x0300_1020, move |_, _| Ret {
        eax: position,
        ..Ret::default()
    });
    e.register_double(0x0300_1030, |_, _| Ret::default());
    e.register_double(0x0300_1040, |_, _| Ret::default());
    e.register_double(0x0300_2010, |_, _| Ret::default());
    e.register_double(0x00a0_0940, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x008d_6f30, |_, _| Ret {
        eax: 0x4000,
        ..Ret::default()
    });
    e.register_double(0x0040_8840, |_, words| Ret {
        st0: f64::from(f32::from_bits(words[0]).abs()),
        ..Ret::default()
    });
    e.register_double(0x004b_3ab0, |_, words| {
        assert_eq!(words.len(), 5);
        Ret {
            st0: 0.2,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_9ef0, |_, words| Ret {
        eax: words[1],
        ..Ret::default()
    });
    e.register_double(0x004a_7290, |_, _| Ret {
        st0: 25.0,
        ..Ret::default()
    });
    e.register_double(0x0040_3e20, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x0043_d4d0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    for address in [
        0x0055_5ad0,
        0x00ec_62c0,
        0x0094_8030,
        0x0044_ddc0,
        0x0055_9450,
        0x0095_2ba0,
        0x0072_6070,
        0x004b_1550,
        0x0059_5d10,
        0x0042_5fd0,
        0x005a_e380,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    (e, [compass, landmarks, objectives, actor_ticks])
}

fn run_compass(e: &mut Engine, pools: [u32; 4]) {
    hud_main_menu_update_compass(
        e,
        Ptr::new(pools[0]),
        Ptr::new(pools[1]),
        Ptr::new(pools[2]),
        Ptr::new(pools[3]),
    );
}

#[test]
fn compass_landmark_keeps_location_byte_until_an_unchanged_travel_marker() {
    // State+5 ([EBP-0x8f]) is written only at 00779591 (1, changed) and 007795d6
    // (0, unchanged travel marker); an unchanged non-travel marker hands 00772aa0
    // the previous marker's byte.
    let (mut e, pools) = compass_engine();
    let marker_position = e.mem.alloc(12);
    let update = e.mem.alloc(0x324);
    let mut reference_slots = [0_u32; 0x7e];
    reference_slots[0x48 / 4] = 0x0300_3048;
    reference_slots[0x1f4 / 4] = 0x0300_31f4;
    e.put_vtable(0x0300_3000, &reference_slots);
    // Marker k: node (record, next, 011d9af0 seen at its turn), record (map data
    // 0x100 + k, reference).
    let mut nodes = Vec::new();
    let mut references = Vec::new();
    for index in 0..4_u32 {
        let reference = e.mem.alloc(8);
        e.mem.set_u32(reference, 0x0300_3000);
        let record = e.mem.alloc(8);
        e.mem.set_u32(record, 0x100 + index);
        e.mem.set_u32(record + 4, reference);
        let node = e.mem.alloc(12);
        e.mem.set_u32(node, record);
        nodes.push(node);
        references.push(reference);
    }
    for pair in nodes.windows(2) {
        e.mem.set_u32(pair[0] + 4, pair[1]);
    }
    let first = nodes[0];
    e.register_double(0x0094_8030, move |_, _| Ret {
        eax: first,
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    let objective_pool = pools[2] + 4;
    e.register_double(0x0072_6070, move |e, words| {
        if words[0] == objective_pool {
            return Ret::default();
        }
        // Keep 011d9af0 as the previous marker left it.
        let current = e.mem.u32(0x011d_9af0);
        e.mem.set_u32(words[0] + 8, current);
        Ret {
            eax: e.mem.u32(words[0] + 4),
            ..Ret::default()
        }
    });
    e.register_double(0x0044_0da0, |_, _| Ret::default());
    e.register_double(0x0300_31f4, move |_, _| Ret {
        eax: marker_position,
        ..Ret::default()
    });
    e.register_double(0x0300_3048, |_, _| Ret::default());
    // Only the third marker is a travel marker; only the first is in its radius.
    e.register_double(0x0043_8ef0, |_, words| Ret {
        eax: u32::from(words[0] == 0x102),
        ..Ret::default()
    });
    let inside = references[0];
    e.register_double(0x0056_8cb0, move |_, words| Ret {
        st0: if words[0] == inside { 10.0 } else { 1.0 },
        ..Ret::default()
    });
    e.register_double(0x0043_8ed0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0043_8eb0, |_, _| Ret {
        eax: 0x7100,
        ..Ret::default()
    });
    e.register_double(0x0040_3df0, |_, _| Ret {
        eax: 0x7200,
        ..Ret::default()
    });
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: update,
        ..Ret::default()
    });
    for address in [
        0x0044_de80,
        0x0040_6d30,
        0x0076_bad0,
        0x005f_5950,
        0x004d_5c60,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    run_compass(&mut e, pools);
    let calls = e.call_log.take().unwrap();
    // 00779509: 00438eb0 and 00403df0 take only `this`; the five pushed words
    // and `location` are 0076b960's.
    let named = calls
        .iter()
        .filter(|(address, _)| *address == 0x0043_8eb0)
        .count();
    // The name reaches the "location discovered" message: 0076b960 copies it to
    // update + 0x10c.
    let name_copy = calls
        .iter()
        .find(|(address, words)| *address == 0x0040_6d30 && words[0] == update + 0x10c)
        .expect("the name copied into the message");
    assert_eq!(name_copy.1[2], 0x7100);
    let location = calls
        .iter()
        .position(|(address, _)| *address == 0x0043_8eb0)
        .unwrap();
    assert_eq!(calls[location].1, args![0x100_u32].to_vec());
    assert_eq!(
        calls[location + 1],
        (0x0040_3df0, args![0x011d_2208_u32].to_vec())
    );
    assert_eq!(named, 1);
    // 011d9af0 after each marker.
    assert_eq!(e.mem.u32(nodes[1] + 8), references[0]);
    assert_eq!(e.mem.u32(nodes[2] + 8), references[1]);
    assert_eq!(e.mem.u32(nodes[3] + 8), references[1]);
    assert_eq!(e.mem.u32(0x011d_9af0), references[1]);
}

#[test]
fn compass_actor_objective_marker_uses_max_alpha() {
    // 00779c4c: the actor branch sets 0xfa9 from [EBP-0x20] (max alpha); the
    // 004b3ab0 fade stored at [EBP-0xb4] is never read.
    let (mut e, pools) = compass_engine();
    let target = e.mem.alloc(8);
    let target_position = e.mem.alloc(12);
    let mut target_slots = [0_u32; 0x7e];
    target_slots[0x1f4 / 4] = 0x0300_41f4;
    e.put_vtable(0x0300_4000, &target_slots);
    e.mem.set_u32(target, 0x0300_4000);
    let target_record = e.mem.alloc(4);
    let target_node = e.mem.alloc(8);
    e.mem.set_u32(target_node, target_record);
    let enabled = e.mem.alloc(4);
    e.mem.set_u8(enabled, 1);
    let tile = e.mem.alloc(0x20);
    let tile_entry = e.mem.alloc(4);
    e.mem.set_u32(tile_entry, tile);
    e.register_double(0x0095_2ba0, move |_, _| Ret {
        eax: target_node,
        ..Ret::default()
    });
    let objective_pool = pools[2] + 4;
    e.register_double(0x0072_6070, move |_, words| Ret {
        eax: if words[0] == objective_pool {
            0x3456
        } else {
            0
        },
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x005c_bb70, move |_, words| {
        assert_eq!(words, &[target_record]);
        Ret {
            eax: target,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x1c,
        ..Ret::default()
    });
    e.register_double(0x0040_8d60, move |_, _| Ret {
        eax: enabled,
        ..Ret::default()
    });
    e.register_double(0x0300_41f4, move |_, _| Ret {
        eax: target_position,
        ..Ret::default()
    });
    e.register_double(0x0040_ebd0, |_, _| Ret {
        st0: 5.0,
        ..Ret::default()
    });
    e.register_double(0x0068_3520, move |e, words| {
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: tile_entry,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_3c90, |_, _| Ret {
        eax: 0x5000,
        ..Ret::default()
    });
    e.register_double(0x0059_bb30, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    for address in [0x00a0_1350, 0x00a0_12d0, 0x0070_0320] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    run_compass(&mut e, pools);
    let calls = e.call_log.take().unwrap();
    // The fade calls still run (007799f3 / 00779a2e).
    assert!(calls.iter().any(|(address, _)| *address == 0x0040_ebd0));
    let alphas: Vec<_> = calls
        .iter()
        .filter(|(address, words)| *address == 0x00a0_12d0 && words[1] == 0xfa9)
        .map(|(_, words)| words.clone())
        .collect();
    // 0.75 opacity * 255.
    assert_eq!(alphas, [args![tile, 0xfa9_u32, 191.25_f32, 1_u32].to_vec()]);
}

#[test]
fn square_helper_wraps_at_32_bits() {
    let mut e = Engine::new();
    assert_eq!(fn_0077f9c0(&mut e, -3), 9);
    assert_eq!(fn_0077f9c0(&mut e, 65_536), 0);
}

#[test]
fn vats_distance_comparator_orders_and_handles_ties() {
    let mut e = Engine::new();
    e.map(0x011d_e000, 0x1000);
    let player = e.mem.alloc(4);
    let first_actor = e.mem.alloc(4);
    let second_actor = e.mem.alloc(4);
    let player_position = e.mem.alloc(12);
    let first_position = e.mem.alloc(12);
    let second_position = e.mem.alloc(12);
    let first_slot = e.mem.alloc(4);
    let second_slot = e.mem.alloc(4);
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_u32(first_slot, first_actor);
    e.mem.set_u32(second_slot, second_actor);
    let mut slots = [0_u32; 0x80];
    slots[0x1f4 / 4] = 0x0300_5010;
    e.put_vtable(0x0300_5000, &slots);
    for actor in [player, first_actor, second_actor] {
        e.mem.set_u32(actor, 0x0300_5000);
    }
    e.mem.set_f32(first_position, 3.0);
    e.mem.set_f32(second_position, 2.0);
    e.register_double(0x0300_5010, move |_, words| Ret {
        eax: match words[0] {
            value if value == player => player_position,
            value if value == first_actor => first_position,
            value if value == second_actor => second_position,
            _ => panic!("unknown actor"),
        },
        ..Ret::default()
    });
    e.register_double(0x0043_9ef0, |e, words| {
        e.mem.set_f32(words[1], e.mem.f32(words[0]));
        Ret {
            eax: words[1],
            ..Ret::default()
        }
    });
    e.register_double(0x004a_7290, |e, words| {
        let x = e.mem.f32(words[0]);
        Ret {
            st0: f64::from(x * x),
            ..Ret::default()
        }
    });
    e.register_double(0x0040_8840, |_, words| Ret {
        st0: f64::from(f32::from_bits(words[0]).abs()),
        ..Ret::default()
    });
    assert_eq!(
        fn_0077b300(&mut e, Ptr::new(first_slot), Ptr::new(second_slot)),
        1
    );
    e.mem.set_f32(first_position, 1.0);
    assert_eq!(
        fn_0077b300(&mut e, Ptr::new(first_slot), Ptr::new(second_slot)),
        -1
    );
    e.mem.set_f32(first_position, 2.0);
    assert_eq!(
        fn_0077b300(&mut e, Ptr::new(first_slot), Ptr::new(second_slot)),
        0
    );
    e.mem.set_f32(first_position, f32::NAN);
    assert_eq!(
        fn_0077b300(&mut e, Ptr::new(first_slot), Ptr::new(second_slot)),
        0
    );
    assert_eq!(fn_0077b300(&mut e, Ptr::new(0), Ptr::new(second_slot)), 0);
}
