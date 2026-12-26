use super::*;

#[test]
fn set_info_for_ref_reuses_or_clears_target_tiles_in_pc_order() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let menu = e.new_object::<HUDMainMenu>();
    let player = 0x8000_u32;
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_u32(menu.addr() + 0xf4, 0x5000);
    e.mem.set_u32(menu.addr() + 0x120, 0x5001);
    for (index, offset) in [0x9c_u32, 0xa8, 0xac, 0xb0, 0xb4, 0xb8, 0xbc, 0xc0, 0xc4]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(menu.addr() + offset, 0x5100 + index as u32);
    }
    e.register_double(0x0096_3e00, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_11f0, |_, words| {
        assert_eq!(words, [0x5000, 0x1004]);
        Ret {
            eax: 0x7788,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x0045_8030, |_, _| Ret {
        eax: 2,
        ..Ret::default()
    });

    e.call_log = Some(vec![]);
    assert!(!hud_main_menu_set_info_for_ref(&mut e, Ptr::new(0), 0, 0,));
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls[0],
        (0x00a0_11f0, args![0x5000_u32, 0x1004_u32].to_vec())
    );
    assert_eq!(
        calls[1],
        (
            0x00a0_1350,
            args![0x5000_u32, 0xfcc_u32, 0x7788_u32, 1_u32].to_vec()
        )
    );
    assert_eq!(
        calls[2],
        (0x0070_0320, args![0x5000_u32, 0xff4_u32, 1_u32].to_vec())
    );
    assert_eq!(
        calls[4],
        (0x0070_0320, args![0x5001_u32, 0xfa3_u32, 1_u32].to_vec())
    );

    e.mem.set_u32(menu.addr() + 0x1b8, 0x1234);
    e.mem.set_u8(0x011d_96bb, 1);
    e.call_log = Some(vec![]);
    assert!(hud_main_menu_set_info_for_ref(&mut e, Ptr::new(0), 99, 0,));
    assert_eq!(e.mem.u32(menu.addr() + 0x1b8), 0);
    assert_eq!(e.mem.u8(0x011d_96bb), 0);
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls[0],
        (0x0096_3e00, args![player, 0xc_u32, 0_u32].to_vec())
    );
    assert_eq!(
        calls[1],
        (0x0096_3e00, args![player, 0xb_u32, 0_u32].to_vec())
    );
    for (index, (_, words)) in calls[2..11].iter().enumerate() {
        assert_eq!(words, &args![0x5100_u32 + index as u32, 0xfa3_u32, 0_u32]);
    }
    assert_eq!(
        calls[11],
        (0x0070_0320, args![0x5000_u32, 0xff4_u32, 1_u32].to_vec())
    );
    assert_eq!(
        calls[12],
        (0x00a0_11f0, args![0x5000_u32, 0x1004_u32].to_vec())
    );
    assert_eq!(
        calls[13],
        (
            0x00a0_1350,
            args![0x5000_u32, 0xfcc_u32, 0x7788_u32, 1_u32].to_vec()
        )
    );
    assert_eq!(
        calls[15],
        (0x0070_0320, args![0x5001_u32, 0xfa3_u32, 1_u32].to_vec())
    );
}

#[test]
fn set_info_for_ref_records_terminal_action_before_hiding_non_actor_target() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_f32(0x0101_7b78, 10.0);
    let menu = e.new_object::<HUDMainMenu>();
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, 0x9000);
    e.mem.set_u32(menu.addr() + 0x1b8, 0x1234);
    let mut slots = [0_u32; 0x41];
    slots[0x100 / 4] = 0x0300_1100;
    e.put_vtable(0x0300_1000, &slots);
    e.mem.set_u32(reference, 0x0300_1000);
    e.register_double(0x0300_1100, |_, _| Ret::default());
    e.register_double(0x007a_f430, |_, _| Ret {
        eax: 0xa000,
        ..Ret::default()
    });
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x17,
        ..Ret::default()
    });
    e.register_double(0x0056_9160, |_, _| Ret::default());
    e.register_double(0x0050_1ae0, |_, _| Ret::default());
    e.register_double(0x0056_7790, |_, _| Ret {
        eax: 0xcafe,
        ..Ret::default()
    });
    e.register_double(0x0096_3eb0, |_, _| Ret::default());
    e.register_double(0x0097_81a0, |_, _| Ret::default());
    e.register_double(0x0047_7ba0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_11f0, |_, _| Ret {
        eax: 0x7788,
        ..Ret::default()
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x0045_8030, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    assert!(hud_main_menu_set_info_for_ref(
        &mut e,
        Ptr::new(reference),
        0,
        0,
    ));
    assert_eq!(e.mem.u32(menu.addr() + 0x1b8), reference);
    let calls = e.call_log.take().unwrap();
    let action = calls
        .iter()
        .position(|(address, _)| *address == 0x0096_3eb0)
        .unwrap();
    let clear = calls
        .iter()
        .position(|(address, _)| *address == 0x0070_0320)
        .unwrap();
    assert!(action < clear);
    assert_eq!(
        calls[action].1,
        args![0x9000_u32, 0xb_u32, 10.0_f32, 0_u32].to_vec()
    );
    assert_eq!(
        calls[action + 1],
        (0x0097_81a0, args![0x011e_0e80_u32].to_vec())
    );

    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.mem.set_u32(0x011d_9d00, 0);
    e.register_double(0x007a_f430, |e, _| {
        let index = e.mem.u32(0x011d_9d00);
        e.mem.set_u32(0x011d_9d00, index + 1);
        Ret {
            eax: 0xa000 + index * 0x1000,
            ..Ret::default()
        }
    });
    e.register_double(0x0047_7ba0, |_, _| Ret::default());
    e.register_double(0x0057_9280, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0096_7090, |_, _| Ret::default());
    e.register_double(0x0057_9690, |_, _| Ret::default());
    e.register_double(0x0056_8e50, |_, _| Ret::default());
    e.register_double(0x0050_11a0, move |_, words| {
        assert_eq!(words, [0xa000, reference]);
        Ret::default()
    });
    e.register_double(0x0096_6c60, |_, _| Ret::default());
    e.register_double(0x0057_b460, |_, _| Ret::default());
    e.register_double(0x005d_43c0, |_, _| Ret {
        eax: 0xc000,
        ..Ret::default()
    });
    e.register_double(0x0041_e310, |_, _| Ret::default());
    e.register_double(0x0041_df00, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    assert_eq!(e.mem.u32(0x011d_9d00), 5);
    let calls = e.call_log.take().unwrap();
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x0050_11a0 && words == &args![0xa000_u32, reference]
    }));

    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_e568, 2.0);
    e.mem.set_f32(0x011d_9774, 0.5);
    e.mem.set_u32(menu.addr() + 0xac, 0x6000);
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.mem.set_u32(0x011d_9d00, 0);
    e.register_double(0x0096_6c60, |_, _| Ret {
        eax: 2,
        ..Ret::default()
    });
    e.register_double(0x0057_b460, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0064_7b70, |_, words| {
        assert_eq!(words, [0, 0]);
        Ret {
            eax: 2,
            ..Ret::default()
        }
    });
    e.register_double(0x004a_8f20, |_, words| {
        assert_eq!(words, [2, 5]);
        Ret {
            eax: 2,
            ..Ret::default()
        }
    });
    // 00776a2c / 00776a4e: the getters take only `this`; the pushed 1 is the setter's.
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, [0x011d_44d4]);
        Ret {
            eax: 0xabcd,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_3e20, |_, words| {
        assert_eq!(words, [0x011d_9774]);
        Ret {
            eax: 0x011d_9774,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_12d0, |_, words| {
        assert_eq!(words, args![0x6000_u32, 0xfa9_u32, 1.0_f32, 1_u32].to_vec());
        Ret::default()
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert!(calls
        .iter()
        .any(|(address, words)| { *address == 0x0040_3df0 && words == &args![0x011d_44d4_u32] }));

    e.map(0x0118_4000, 0x1000);
    e.mem.set_u32(0x0118_4aa0, 0x011d_1234);
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.mem.set_u32(0x011d_9d00, 0);
    e.register_double(0x0057_b460, |_, _| Ret::default());
    e.register_double(0x0040_3df0, |_, words| Ret {
        eax: match words[0] {
            0x011d_1234 => 0xaaaa,
            0x011d_2454 => 0xbbbb,
            other => panic!("unexpected setting {other:08x}"),
        },
        ..Ret::default()
    });
    e.register_double(0x0040_6d00, |_, words| {
        assert_eq!(
            words,
            args![
                0x011d_9d50_u32,
                0x104_u32,
                0x0107_34ec_u32,
                0xbbbb_u32,
                0xaaaa_u32
            ]
            .to_vec()
        );
        Ret::default()
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_1350 && words == &args![0x6000_u32, 0xfc4_u32, 0x011d_9d50_u32, 1_u32]
    }));
}

/// A HUD, a player and a reference of target type 3 with no free marker: `SetInfoForRef`
/// answers false after the marker search (`005686b0`).
fn free_marker_world(e: &mut Engine) -> u32 {
    e.map(0x011d_9000, 0x6000);
    let menu = e.new_object::<HUDMainMenu>();
    let reference = e.mem.alloc(0x40);
    let player = e.mem.alloc(0x40);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, player);
    let mut slots = [0_u32; 0x7e];
    slots[0x100 / 4] = 0x0300_2100;
    slots[0x1f4 / 4] = 0x0300_2200;
    e.put_vtable(0x0300_2000, &slots);
    e.mem.set_u32(reference, 0x0300_2000);
    e.mem.set_u32(player, 0x0300_2000);
    e.register_double(0x0300_2100, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0300_2200, |_, words| {
        assert_eq!(words.len(), 1);
        Ret {
            eax: 0xa000,
            ..Ret::default()
        }
    });
    e.register_double(0x007a_f430, |_, _| Ret {
        eax: 0xb000,
        ..Ret::default()
    });
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x2a,
        ..Ret::default()
    });
    e.register_double(0x0049_97b0, |_, _| Ret::default());
    e.register_double(0x0096_3e00, |_, _| Ret::default());
    e.register_double(0x0047_7ba0, |_, _| Ret::default());
    e.register_double(0x0057_9280, |_, _| Ret {
        eax: 3,
        ..Ret::default()
    });
    e.register_double(0x0050_9890, |e, words| {
        e.mem.set_u32(0x011d_9d00, words[0]);
        e.mem.set_u32(words[0], 0xface);
        Ret::default()
    });
    e.register_double(0x0056_86b0, |e, words| {
        assert_eq!(words[4], words[5] + 4);
        assert_eq!(words[4], e.mem.u32(0x011d_9d00));
        assert_eq!(e.mem.u32(words[5]), 0);
        assert_eq!(e.mem.u32(words[4]), 0xface);
        assert_eq!([words[2], words[3], words[6]], [1, 1, 1]);
        Ret::default()
    });
    reference
}

#[test]
fn set_info_for_ref_rejects_target_without_free_marker() {
    let mut e = Engine::new();
    let reference = free_marker_world(&mut e);
    e.call_log = Some(vec![]);
    assert!(!hud_main_menu_set_info_for_ref(
        &mut e,
        Ptr::new(reference),
        0,
        0,
    ));
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x007a_f430)
            .count(),
        2
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0096_3e00)
            .count(),
        2
    );
    let last = calls.last().unwrap();
    assert_eq!(last.0, 0x0056_86b0);
    assert_eq!(last.1[..2], [reference, 0xa000_u32]);
    assert_eq!(last.1.len(), 7);
}

#[test]
fn set_info_for_ref_reloads_hud_and_player_after_callbacks() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let old_menu = e.new_object::<HUDMainMenu>();
    let new_menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, old_menu.addr());
    e.mem.set_u32(0x011d_ea3c, 0x9000);
    e.mem.set_u32(old_menu.addr() + 0xf4, 0x1111);
    e.mem.set_u32(new_menu.addr() + 0xf4, 0x2222);
    e.mem.set_u8(0x011d_96ba, 1);
    e.mem.set_u8(0x011d_96b9, 1);
    let replacement = new_menu.addr();
    e.register_double(0x00a0_11f0, move |e, words| {
        assert_eq!(words, [0x1111, 0x1004]);
        e.mem.set_u32(0x011d_96c0, replacement);
        Ret {
            eax: 0x7788,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words, [0x2222, 0xfcc, 0x7788, 1]);
        Ret::default()
    });
    e.register_double(0x0070_0320, |_, words| {
        assert_eq!(words, [0x2222, 0xff4, 2]);
        Ret::default()
    });
    assert!(!hud_main_menu_set_info_for_ref(&mut e, Ptr::new(0), 0, 0));

    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(new_menu.addr() + 0x1b8, reference);
    e.mem.set_u8(0x011d_96ba, 0);
    let mut slots = [0_u32; 0x41];
    slots[0x100 / 4] = 0x0300_3100;
    e.put_vtable(0x0300_3000, &slots);
    e.mem.set_u32(reference, 0x0300_3000);
    e.register_double(0x0300_3100, |e, _| {
        e.mem.set_u32(0x011d_ea3c, 0x9001);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x008b_c700, move |_, words| {
        assert_eq!(words, [reference, 0x9001]);
        Ret::default()
    });
    e.register_double(0x0045_8030, |_, _| Ret::default());
    assert!(!hud_main_menu_set_info_for_ref(
        &mut e,
        Ptr::new(reference),
        0,
        0,
    ));
}

#[test]
fn set_info_for_ref_hides_twelve_tiles_for_unsupported_form() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let menu = e.new_object::<HUDMainMenu>();
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, 0x9000);
    e.mem.set_u32(menu.addr() + 0xf4, 0x5000);
    for (index, offset) in [
        0xa8_u32, 0x9c, 0x7c, 0x80, 0x84, 0xac, 0xb0, 0xb4, 0xb8, 0xbc, 0xc0, 0xc4,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(menu.addr() + offset, 0x5100 + index as u32);
    }
    let mut slots = [0_u32; 0xb0];
    slots[0x100 / 4] = 0x0300_4100;
    slots[0x1f4 / 4] = 0x0300_41f4;
    slots[0x224 / 4] = 0x0300_4224;
    slots[0x22c / 4] = 0x0300_422c;
    slots[0x274 / 4] = 0x0300_4274;
    e.put_vtable(0x0300_4000, &slots);
    e.mem.set_u32(reference, 0x0300_4000);
    e.register_double(0x0300_4100, |_, _| Ret::default());
    e.register_double(0x007a_f430, |_, _| Ret {
        eax: 0xb000,
        ..Ret::default()
    });
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x20,
        ..Ret::default()
    });
    e.register_double(0x0056_9160, |_, _| Ret::default());
    e.register_double(0x0047_7ba0, |_, _| Ret::default());
    e.register_double(0x0057_9280, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0096_7090, |_, _| Ret::default());
    e.register_double(0x0057_9690, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_11f0, |_, words| {
        assert_eq!(words.len(), 2);
        Ret {
            eax: 0x7788,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    assert!(hud_main_menu_set_info_for_ref(
        &mut e,
        Ptr::new(reference),
        0,
        0,
    ));
    let calls = e.call_log.take().unwrap();
    let tiles: Vec<_> = calls
        .iter()
        .filter(|(address, words)| *address == 0x0070_0320 && words[1] == 0xfa3)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(tiles.len(), 12);
    for (index, words) in tiles.iter().enumerate() {
        assert_eq!(words, &args![0x5100_u32 + index as u32, 0xfa3_u32, 0_u32]);
    }

    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x1e,
        ..Ret::default()
    });
    e.register_double(0x0046_f070, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    assert!(hud_main_menu_set_info_for_ref(
        &mut e,
        Ptr::new(reference),
        0,
        0,
    ));
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls.last().unwrap(),
        &(0x0046_f070, args![0xb000_u32].to_vec())
    );
    assert!(calls
        .iter()
        .all(|(address, words)| *address != 0x0070_0320 || words[1] != 0xfa3));

    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x15,
        ..Ret::default()
    });
    e.register_double(0x0056_8e50, |_, _| Ret::default());
    e.register_double(0x0096_6c60, |_, _| Ret::default());
    e.register_double(0x0057_b460, |_, _| Ret::default());
    e.register_double(0x005d_43c0, |_, _| Ret {
        eax: 0xc000,
        ..Ret::default()
    });
    e.register_double(0x0041_e310, |_, _| Ret::default());
    e.register_double(0x0041_df00, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0096_6c60)
            .count(),
        3
    );
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x0070_0320 && words == &args![0x5105_u32, 0xfa9_u32, 0_u32]
    }));
    assert_eq!(calls.last().unwrap().0, 0x0070_0320);

    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_e568, 2.0);
    e.mem.set_f32(0x011d_9774, 0.5);
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.register_double(0x0041_df00, |_, _| Ret::default());
    e.register_double(0x0055_d310, |_, _| Ret {
        eax: 0x100,
        ..Ret::default()
    });
    e.register_double(0x0057_5590, |_, _| Ret::default());
    // 00776d04: `00403e20` takes only `this`; the pushed 1 is `00a012d0`'s.
    e.register_double(0x0040_3e20, |_, words| {
        assert_eq!(words, [0x011d_9774]);
        Ret {
            eax: 0x011d_9774,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_12d0, |_, words| {
        assert_eq!(words, args![0x5106_u32, 0xfa9_u32, 1.0_f32, 1_u32].to_vec());
        Ret::default()
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert!(calls
        .iter()
        .any(|(address, words)| { *address == 0x0055_d310 && words == &args![reference] }));
    assert_eq!(calls.last().unwrap().0, 0x00a0_12d0);

    e.map(0x9000, 0x1000);
    e.map(0x0102_f000, 0x1000);
    e.mem.set_f64(0x0102_f248, 57.295_776_367_187_5);
    let mut player_slots = [0_u32; 0xb0];
    player_slots[0x1f4 / 4] = 0x0300_51f4;
    player_slots[0x2bc / 4] = 0x0300_52bc;
    e.put_vtable(0x0300_5000, &player_slots);
    e.mem.set_u32(0x9000, 0x0300_5000);
    e.register_double(0x0300_52bc, |_, words| {
        assert_eq!(words, [0x9000, 0]);
        Ret {
            st0: 1.0,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_4224, move |_, words| {
        assert_eq!(words, [reference]);
        Ret::default()
    });
    e.register_double(0x0055_d520, move |_, words| {
        assert_eq!(words, [reference]);
        Ret {
            eax: 0xd000,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d30, |_, words| {
        assert_eq!(words, [0x011d_9c48, 0x104, 0xd000]);
        Ret::default()
    });
    e.register_double(0x0095_3c20, |_, words| {
        assert_eq!(words, [0x9000]);
        Ret::default()
    });
    e.register_double(0x0052_7080, move |_, words| {
        assert_eq!(words, [reference, 0x53]);
        Ret::default()
    });
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .find(|(address, _)| *address == 0x0040_6d30)
            .unwrap(),
        &(
            0x0040_6d30,
            args![0x011d_9c48_u32, 0x104_u32, 0xd000_u32].to_vec()
        )
    );
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_1350 && words == &args![0x5100_u32, 0xfc4_u32, 0x0102_0770_u32, 1_u32]
    }));

    e.mem.set_u8(0x011d_9c48, b'A');
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.register_double(0x0041_8770, |_, words| {
        assert_eq!(words, [0xc000]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_1350 && words == &args![0x5100_u32, 0xfc4_u32, 0x011d_9c48_u32, 1_u32]
    }));
    let hidden: Vec<_> = calls
        .iter()
        .filter(|(address, words)| *address == 0x0070_0320 && words[1] == 0xfa3)
        .collect();
    assert_eq!(
        hidden[hidden.len() - 3..]
            .iter()
            .map(|(_, words)| words[0])
            .collect::<Vec<_>>(),
        [0x5102, 0x5103, 0x5104]
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0057_9280)
            .count(),
        2
    );
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x0052_7080 && words == &args![reference, 0x53_u32]
    }));

    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.mem.set_u32(menu.addr() + 0x21c, reference);
    e.register_double(0x0300_41f4, move |_, words| {
        assert_eq!(words, [reference]);
        Ret {
            eax: 0xe000,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_51f4, |_, words| {
        assert_eq!(words, [0x9000]);
        Ret {
            eax: 0xe100,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_422c, move |_, words| {
        assert_eq!(words, [reference, 0]);
        Ret::default()
    });
    e.register_double(0x0077_2840, |_, words| {
        assert_eq!(words, [0xe100, 0xe000]);
        Ret {
            st0: 15.0,
            ..Ret::default()
        }
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0077_2840)
            .count(),
        1
    );

    e.register_double(0x0300_4224, move |_, words| {
        assert_eq!(words, [reference]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x009d_9f00, move |_, words| {
        assert_eq!(words, [reference]);
        Ret {
            eax: 0xb000,
            ..Ret::default()
        }
    });
    e.register_double(0x0044_ddc0, |_, words| {
        assert_eq!(words, [0xb000]);
        Ret {
            eax: 0xc000,
            ..Ret::default()
        }
    });
    e.register_double(0x0048_2720, |_, words| {
        assert_eq!(words, [0xc000]);
        Ret {
            eax: 0xd000,
            ..Ret::default()
        }
    });
    e.mem.set_u8(0x011d_9c48, 0);
    e.mem.set_u32(menu.addr() + 0x21c, 0);
    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x009d_9f00)
            .count(),
        2
    );
    assert_eq!(
        calls
            .iter()
            .find(|(address, _)| *address == 0x0040_6d30)
            .unwrap(),
        &(
            0x0040_6d30,
            args![0x011d_9c48_u32, 0x104_u32, 0xd000_u32].to_vec()
        )
    );
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_1350 && words == &args![0x5100_u32, 0xfc4_u32, 0x0102_0770_u32, 1_u32]
    }));

    e.mem.set_u32(menu.addr() + 0x1b8, 0);
    e.mem.set_u32(menu.addr() + 0x21c, reference);
    e.mem.set_u8(0x011d_96c5, 1);
    e.register_double(0x0300_4100, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0049_97b0, |_, _| Ret::default());
    e.register_double(0x0096_3e00, |_, _| Ret::default());
    e.register_double(0x0057_9280, |_, _| Ret {
        eax: 7,
        ..Ret::default()
    });
    e.register_double(0x0041_df00, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0059_5d10, |_, words| {
        assert_eq!(words, [0x9000]);
        Ret::default()
    });
    e.register_double(0x0300_4274, |_, _| {
        panic!("highlighted target must skip actor inventory gate")
    });
    e.register_double(0x0089_4900, |_, _| {
        panic!("highlighted target must skip actor inventory gate")
    });
    e.call_log = Some(vec![]);
    let unfinished = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    assert!(unfinished.is_err());
    let calls = e.call_log.take().unwrap();
    assert!(calls.iter().any(|(address, _)| *address == 0x0059_5d10));
    assert!(!calls.iter().any(|(address, _)| {
        *address == 0x0300_4274 || *address == 0x0089_4900 || *address == 0x008b_c700
    }));
}

/// One run of `SetInfoForRef` for a weapon reference lying in the world (one of it, not an
/// actor, no lock, no target) with the weapon's flag byte +0x100 `flags`: how often the weapon
/// test `0x47BCF0` was called and whether the name tile got the name buffer (`0x11D9C48`).
fn rollover_weapon_run(flags: u8) -> (usize, bool) {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    e.map(0x0102_f000, 0x1000);
    e.map(0x9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    let reference = e.mem.alloc(0x40);
    let weapon = e.mem.alloc(0x200);
    e.mem.set_u8(weapon + 0x100, flags);
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(0x011d_ea3c, 0x9000);
    e.mem.set_u32(menu.addr() + 0xf4, 0x5000);
    e.mem.set_u32(menu.addr() + 0xa8, 0x5100);
    let mut slots = [0_u32; 0xb0];
    slots[0x100 / 4] = 0x0300_4100;
    slots[0x224 / 4] = 0x0300_4224;
    e.put_vtable(0x0300_4000, &slots);
    e.mem.set_u32(reference, 0x0300_4000);
    let mut player_slots = [0_u32; 0xb0];
    player_slots[0x2bc / 4] = 0x0300_52bc;
    e.put_vtable(0x0300_5000, &player_slots);
    e.mem.set_u32(0x9000, 0x0300_5000);
    e.register_double(0x0300_52bc, |_, _| Ret::default());
    e.register_double(0x0300_4100, |_, _| Ret::default());
    e.register_double(0x0300_4224, |_, _| Ret::default());
    e.register_double(0x007a_f430, move |_, _| Ret {
        eax: weapon,
        ..Ret::default()
    });
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x28,
        ..Ret::default()
    });
    e.register_double(0x0047_bcf0, |e, words| Ret {
        eax: u32::from(e.mem.u8(words[0] + 0x100) & 0x80 == 0),
        ..Ret::default()
    });
    for (address, value) in [
        (0x0057_9280, 1),
        (0x0057_9690, 1),
        (0x00a0_11f0, 0x7788),
        (0x005d_43c0, 0xc000),
        (0x0041_df00, 1),
        (0x0055_d520, 0xd000),
        (0x0041_8770, 1),
    ] {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }
    for address in [
        0x0056_9160,
        0x0047_7ba0,
        0x0096_7090,
        0x0070_0320,
        0x00a0_1350,
        0x0056_8e50,
        0x0096_6c60,
        0x0057_b460,
        0x0041_e310,
        0x0095_3c20,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x0040_6d30, |e, words| {
        assert_eq!(words[..2], [0x011d_9c48, 0x104]);
        e.mem.write(0x011d_9c48, b"Varmint Rifle\0");
        Ret::default()
    });
    e.call_log = Some(vec![]);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hud_main_menu_set_info_for_ref(&mut e, Ptr::new(reference), 0, 0)
    }));
    let log = e.call_log.take().unwrap();
    let tests = log.iter().filter(|(at, _)| *at == 0x0047_bcf0).count();
    let named = log.iter().any(|(at, words)| {
        *at == 0x00a0_1350 && words == &args![0x5100_u32, 0xfc4_u32, 0x011d_9c48_u32, 1_u32]
    });
    (tests, named)
}

/// `SetInfoForRef`'s weapon test (`0x777123`, `0x47BCF0`: the flag byte without 0x80, called
/// for the item details too) decides whether the weapon's name is shown.
#[test]
fn set_info_for_ref_names_only_a_playable_weapon() {
    assert_eq!(rollover_weapon_run(0), (2, true));
    assert_eq!(rollover_weapon_run(0x80), (2, false));
}

#[test]
fn extra_list_count_sign_extends_the_short_result() {
    let mut e = Engine::new();
    e.register_double(0x005d_43c0, |_, words| {
        assert_eq!(words, &[0x1234]);
        Ret {
            eax: 0x5678,
            ..Ret::default()
        }
    });
    e.register_double(0x0041_8770, |_, words| {
        assert_eq!(words, &[0x5678]);
        Ret {
            eax: 0xfffe,
            ..Ret::default()
        }
    });
    assert_eq!(fn_00778930(&mut e, Ptr::new(0x1234)), -2);
}

#[test]
fn seen_level_getter_preserves_float_bits() {
    let mut e = Engine::new();
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(hud.addr() + 0x188, 0x7fc0_0021);
    assert_eq!(fn_00778950(&mut e, hud), 0x7fc0_0021);
}

#[test]
fn next_seen_level_word_getter_uses_its_own_offset() {
    let mut e = Engine::new();
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(hud.addr() + 0x188, 0x1111);
    e.mem.set_u32(hud.addr() + 0x18c, 0x2222);
    assert_eq!(fn_00778970(&mut e, hud), 0x2222);
}

#[test]
fn water_radiation_raises_positive_fraction_to_one_and_converts_larger_amount() {
    for (raw, expected, converts) in [(3, 1, false), (8, 2, true)] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x6000);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        e.mem.set_f64(0x0101_2070, 1.0);
        let hud = e.new_object::<HUDMainMenu>();
        e.mem.set_u32(0x011d_96c0, hud.addr());
        e.mem.set_u32(0x011d_ea3c, 0x3333);
        e.mem.set_u32(hud.addr() + 0x28 + 2 * 4, 0x4444);
        e.mem.set_u32(hud.addr() + 0x28 + 3 * 4, 0x5555);
        e.register_double(0x008c_4330, |_, words| {
            assert_eq!(words, &[0x3333]);
            Ret {
                st0: 0.5,
                ..Ret::default()
            }
        });
        e.register_double(0x005e_58f0, |e, words| {
            assert_eq!(&words[..2], &[0x1a, 0x3333]);
            assert_eq!(e.mem.f32(words[2]), 1.0);
            e.mem.set_f32(words[2], 0.5);
            Ret::default()
        });
        e.register_double(0x00ec_62c0, |_, words| {
            assert_eq!(words, &[0, (2.0_f64.to_bits() >> 32) as u32]);
            Ret {
                eax: 2,
                ..Ret::default()
            }
        });
        e.register_double(0x00ec_623a, move |e, words| {
            assert_eq!(words[1..], [0x0102_0774, expected]);
            e.mem.set_u8(words[0], b'0' + expected as u8);
            e.mem.set_u8(words[0] + 1, 0);
            Ret::default()
        });
        e.register_double(0x0040_3df0, |_, words| {
            assert_eq!(words, &[0x011d_30c0]);
            Ret {
                eax: 0x6666,
                ..Ret::default()
            }
        });
        e.register_double(0x00a0_1350, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        hud_main_menu_display_water_radiation(&mut e, raw, 2, 3);
        let calls = e.call_log.as_ref().unwrap();
        assert_eq!(
            calls.iter().any(|(address, _)| *address == 0x00ec_62c0),
            converts
        );
        let texts: Vec<_> = calls
            .iter()
            .filter(|(address, _)| *address == 0x00a0_1350)
            .collect();
        assert_eq!(texts.len(), 2);
        assert_eq!(&texts[0].1[..2], &[0x4444, 0xfc4]);
        assert_eq!(&texts[1].1, &[0x5555, 0xfc4, 0x6666, 1]);
    }
}

#[test]
fn water_health_formats_amount_before_setting_label_tile() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(hud.addr() + 0x28 + 4 * 4, 0x4000);
    e.mem.set_u32(hud.addr() + 0x28 + 5 * 4, 0x5000);
    e.register_double(0x00ec_623a, |_, words| {
        assert_eq!(&words[1..], &[0x0102_0774, 17]);
        Ret::default()
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, &[0x011d_300c]);
        Ret {
            eax: 0x6000,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_display_water_health(&mut e, 17, 4, 5);
    let calls = e.call_log.as_ref().unwrap();
    let texts: Vec<_> = calls
        .iter()
        .filter(|(address, _)| *address == 0x00a0_1350)
        .collect();
    assert_eq!(texts.len(), 2);
    assert_eq!(&texts[0].1[..2], &[0x4000, 0xfc4]);
    assert_eq!(&texts[1].1, &[0x5000, 0xfc4, 0x6000, 1]);
}

#[test]
fn refresh_reference_does_nothing_without_hud() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.call_log = Some(vec![]);
    hud_main_menu_refresh_info_for_ref(&mut e);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn matching_last_reference_is_cleared() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    assert!(!fn_00778b40(&mut e, Ptr::new(0x1234)));
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(hud.addr() + 0x1b8, 0x1234);
    assert!(!fn_00778b40(&mut e, Ptr::new(0x5678)));
    assert_eq!(e.mem.u32(hud.addr() + 0x1b8), 0x1234);
    assert!(fn_00778b40(&mut e, Ptr::new(0x1234)));
    assert_eq!(e.mem.u32(hud.addr() + 0x1b8), 0);
}
