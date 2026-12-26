use super::*;

#[test]
fn breath_indicator_fades_in_when_breath_is_full_and_alpha_zero() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    e.map(0x0101_0000, 0x10000);
    e.map(0x0107_3000, 0x1000);
    e.mem.set_f64(0x0101_6408, 0.01);
    e.mem.set_f64(0x0107_3828, 0.875);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x011d_979c, 255.0);
    let hud = e.new_object::<HUDMainMenu>();
    let tile = e.mem.alloc(4);
    e.mem.set_u32(hud.addr() + 0x148, tile);
    let player = e.mem.alloc(4);
    let state = e.mem.alloc(12);
    e.mem.set_f32(state + 8, 1.0);
    e.mem.set_u32(0x011d_ea3c, player);
    let mut slots = [0_u32; 0x7e];
    slots[0x1f4 / 4] = 0x0300_21f4;
    e.put_vtable(0x0300_2000, &slots);
    e.mem.set_u32(player, 0x0300_2000);
    e.register_double(0x008d_6f30, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_21f4, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: state,
            ..Ret::default()
        }
    });
    e.register_double(0x0088_5560, move |_, words| {
        assert_eq!(words, &[player, 1.0_f32.to_bits(), 0x9000]);
        Ret {
            st0: 0.9,
            ..Ret::default()
        }
    });
    e.register_double(0x008b_e7a0, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            st0: 5.0,
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, words| {
        assert_eq!(words, &args![5.0_f64]);
        Ret {
            eax: 5,
            ..Ret::default()
        }
    });
    e.register_double(0x0064_8a10, |_, words| {
        assert_eq!(words, &[5]);
        Ret {
            st0: 10.0,
            ..Ret::default()
        }
    });
    e.register_double(0x008d_8520, move |_, words| {
        assert_eq!(words, &[player]);
        Ret::default()
    });
    e.register_double(0x00a0_11b0, move |_, words| {
        assert_eq!(words, &[tile, 0xfa9]);
        Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert_eq!(
            words,
            &[tile, 0xfa9, 0, 255.0_f32.to_bits(), 0.5_f32.to_bits(), 0]
        );
        Ret::default()
    });
    fn_0077e4f0(&mut e, hud);
}

#[test]
fn target_indicator_fades_unused_tile_with_precallback_duration() {
    let mut e = Engine::new();
    e.map(0x0101_0000, 0x10000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_6248, 2.0);
    let hud = e.new_object::<HUDMainMenu>();
    let indicators = e.mem.alloc(8);
    let node = e.mem.alloc(8);
    let slot = e.mem.alloc(4);
    let tile = e.mem.alloc(4);
    e.mem.set_u32(slot, tile);
    e.mem.set_u32(hud.addr() + 0x14c, indicators);
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[indicators + 4]);
        Ret {
            eax: node,
            ..Ret::default()
        }
    });
    e.register_double(0x0071_7e50, |_, words| {
        assert_eq!(words, &[0x011e_0e80]);
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    e.register_double(0x005d_e0f0, |_, words| {
        assert_eq!(words, &[0x9000, 0]);
        Ret::default()
    });
    e.register_double(0x005b_e5c0, |_, words| {
        assert_eq!(words, &[0x9000, 0]);
        Ret::default()
    });
    e.register_double(0x0057_cbe0, move |e, words| {
        assert_eq!(words[0], indicators + 4);
        assert_eq!(e.mem.u32(words[1]), node);
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: slot,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_7fc0, move |_, words| {
        assert_eq!(words, &[tile, 0xfa9]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_11b0, move |e, words| {
        assert_eq!(words, &[tile, 0xfa9]);
        let count = e.mem.u32(indicators);
        e.mem.set_u32(indicators, count + 1);
        if count == 1 {
            e.mem.set_f32(0x0101_6248, 3.0);
        }
        Ret {
            st0: 80.0,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert_eq!(
            words,
            &[tile, 0xfa9, 80.0_f32.to_bits(), 0, 2.0_f32.to_bits(), 0]
        );
        Ret::default()
    });
    fn_0077e750(&mut e, hud);
    assert_eq!(e.mem.u32(indicators), 2);
}

#[test]
fn target_indicator_accepts_full_eax_process_flag() {
    let mut e = Engine::new();
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    let hud = e.new_object::<HUDMainMenu>();
    let indicators = e.mem.alloc(8);
    e.mem.set_u32(hud.addr() + 0x14c, indicators);
    let actor = e.mem.alloc(4);
    let mut slots = [0_u32; 0x8a];
    slots[0x224 / 4] = 0x0300_8224;
    e.put_vtable(0x0300_8000, &slots);
    e.mem.set_u32(actor, 0x0300_8000);
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[indicators + 4]);
        Ret::default()
    });
    e.register_double(0x0071_7e50, |_, words| {
        assert_eq!(words, &[0x011e_0e80]);
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    e.register_double(0x005d_e0f0, |_, words| {
        assert_eq!(words, &[0x9000, 0]);
        Ret::default()
    });
    e.register_double(0x005b_e5c0, |_, words| {
        assert_eq!(words, &[0x9000, 0]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0096_8670, move |_, words| {
        assert_eq!(words, &[0x9000, 0]);
        Ret {
            eax: actor,
            ..Ret::default()
        }
    });
    for address in [0x0057_6d30, 0x0044_0d80, 0x0044_0da0] {
        e.register_double(address, move |_, words| {
            assert_eq!(words, &[actor]);
            Ret::default()
        });
    }
    e.register_double(0x0040_1170, move |_, words| {
        assert_eq!(words, &[actor]);
        Ret {
            eax: 0x3e,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_8224, move |_, words| {
        assert_eq!(words, &[actor]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0077_eac0, move |_, words| {
        assert_eq!(words, &[actor]);
        Ret::default()
    });
    e.register_double(0x0041_81e0, move |_, words| {
        assert_eq!(words, &[actor]);
        Ret {
            eax: 0xa000,
            ..Ret::default()
        }
    });
    e.register_double(0x004f_d3c0, |_, words| {
        assert_eq!(words, &[0xa000]);
        Ret {
            eax: 0x100,
            ..Ret::default()
        }
    });
    e.register_double(0x0045_cd80, |_, words| {
        assert_eq!(words, &[0xa000]);
        Ret {
            st0: 1.0,
            ..Ret::default()
        }
    });
    e.call_log = Some(vec![]);
    fn_0077e750(&mut e, hud);
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(a, _)| *a == 0x0045_cd80)
            .count(),
        1
    );
}

#[test]
fn target_registry_helper_negates_membership_result() {
    let mut e = Engine::new();
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(0x011c_3f2c, 0x4444);
    e.register_double(0x0084_e3a0, |_, words| {
        assert_eq!(words, &[0x2000]);
        Ret {
            eax: 0x1234,
            ..Ret::default()
        }
    });
    e.register_double(0x0046_9860, |_, words| {
        assert_eq!(words, &[0x4444, 0x1234]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    assert!(!fn_0077eac0(&mut e, Ptr::new(0x2000)));
    e.register_double(0x0046_9860, |_, _| Ret::default());
    assert!(fn_0077eac0(&mut e, Ptr::new(0x2000)));
}

/// 0077ebe6..0077ebec: FDIV float, FMUL double, `_ftol2`. (max - current) / max is just
/// below 0.2. At 24 bits it rounds to 0.2f and 0.2f * 5 to 1.0, face 1; at 53 bits the
/// product stays below 1, face 0.
#[test]
fn crippled_guy_face_index_rounds_at_the_precision_of_the_running_thread() {
    let (max, difference) = (67108856.0f32, 13421771.0f32);
    assert_eq!((difference / max * 5.0f32) as i32, 1);
    assert_eq!((f64::from(difference) / f64::from(max) * 5.0) as i32, 0);
    let face = |word: u16| {
        let mut e = Engine::new();
        e.map(0x011a_0000, 0x1000);
        e.map(0x011d_9000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        e.map(0x0101_7000, 0x1000);
        e.map(0x0102_0000, 0x1000);
        e.mem.set_f64(0x0102_0998, 5.0);
        let hud = e.new_object::<HUDMainMenu>();
        let player = e.mem.alloc(0xa8);
        e.mem.set_u32(0x011d_ea3c, player);
        let list_slots = [0_u32, 0, 0x0300_9408];
        e.put_vtable(0x0300_9400, &list_slots);
        e.mem.set_u32(player + 0x94, 0x0300_9400);
        let mut value_slots = [0_u32; 9];
        value_slots[3] = 0x0300_a40c;
        value_slots[8] = 0x0300_a420;
        e.put_vtable(0x0300_a400, &value_slots);
        e.mem.set_u32(player + 0xa4, 0x0300_a400);
        e.register_double(0x0300_9408, |_, _| Ret::default());
        e.register_double(0x0300_a420, move |_, _| Ret {
            st0: f64::from(max),
            ..Ret::default()
        });
        e.register_double(0x0300_a40c, move |_, _| Ret {
            st0: f64::from(max) - f64::from(difference),
            ..Ret::default()
        });
        e.register_double(0x00ec_62c0, |_, words| Ret {
            eax: f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32) as i32 as u32,
            ..Ret::default()
        });
        for address in [0x0040_6d00, 0x00a0_1350, 0x0070_0320, 0x00a0_7c60] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.call_log = Some(vec![]);
        crate::x87::set_control_word(word);
        hud_main_menu_show_crippled_guy(&mut e, hud);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .find(|(address, words)| *address == 0x0040_6d00 && words[2] == 0x0107_3868)
            .map(|(_, words)| words[3])
    };
    assert_eq!(face(0x007f), Some(1));
    assert_eq!(face(crate::x87::DEFAULT_CONTROL_WORD), Some(0));
}

#[test]
fn crippled_guy_uses_face_ratio_and_six_limb_states() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x011a_0000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.map(0x0102_0000, 0x1000);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_0998, 5.0);
    e.mem.set_f32(0x0101_712c, 5.0);
    e.mem.set_f32(0x011d_979c, 255.0);
    let hud = e.new_object::<HUDMainMenu>();
    let face_tile = e.mem.alloc(4);
    e.mem.set_u32(hud.addr() + 0xf8, face_tile);
    let mut limb_tiles = [0_u32; 6];
    for (n, index) in (0x19..0x1f_u32).enumerate() {
        limb_tiles[n] = e.mem.alloc(4);
        e.mem
            .set_u32(hud.addr() + 0x28 + (index + 0x1c) * 4, limb_tiles[n]);
        e.mem.set_u32(0x011a_00c4 + index * 4, 0xa000 + index);
    }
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
    e.register_double(0x0300_9408, move |_, words| {
        assert_eq!(words, &[player + 0x94]);
        Ret::default()
    });
    e.register_double(0x0300_a420, move |_, words| {
        assert_eq!(words, &[player + 0xa4, 0x10]);
        Ret {
            st0: 100.0,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_a40c, move |_, words| {
        assert_eq!(words[0], player + 0xa4);
        Ret {
            st0: if words[1] == 0x10 {
                80.0
            } else if words[1] == 0x19 {
                0.0
            } else {
                100.0
            },
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, words| {
        assert_eq!(words.len(), 2);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d00, |_, words| {
        assert_eq!(words[1], 0x104);
        if words[2] == 0x0107_3868 {
            assert_eq!(words[3], 1);
        } else {
            assert!(words[2] == 0x0107_3830 || words[2] == 0x0107_3850);
        }
        Ret::default()
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words[1], 0xfcc);
        assert_eq!(words[3], 1);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert!(limb_tiles.contains(&words[0]));
        assert_eq!(words[1], 0xff4);
        assert_eq!(words[2], if words[0] == limb_tiles[0] { 2 } else { 1 });
        Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert_eq!(
            words[1..5],
            [0xfa9, 0, 255.0_f32.to_bits(), 5.0_f32.to_bits()]
        );
        assert_eq!(words[5], if words[0] == limb_tiles[0] { 3 } else { 4 });
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_show_crippled_guy(&mut e, hud);
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(a, _)| *a == 0x00a0_1350)
            .count(),
        7
    );
}

#[test]
fn first_status_indicator_records_time_and_selects_alternate_tile() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(hud.addr() + 0x1bc, 1);
    e.mem.set_u32(hud.addr() + 0x154, 0x7000);
    e.mem.set_u32(hud.addr() + 0x170, 0x8000);
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 123,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, words| {
        assert!(words == [0x7000, 0xfa3, 1] || words == [0x8000, 0xfa3, 1]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_0077f420(&mut e, 0);
    fn_0077f420(&mut e, 1);
    assert_eq!(e.mem.u32(hud.addr() + 0x24c), 123);
    let tiles: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| words[0])
        .collect();
    assert_eq!(tiles, vec![0x7000, 0x8000]);
}

#[test]
fn second_status_indicator_records_time_and_selects_alternate_tile() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(hud.addr() + 0x1bc, 8);
    e.mem.set_u32(hud.addr() + 0x158, 0x7000);
    e.mem.set_u32(hud.addr() + 0x174, 0x8000);
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 456,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, words| {
        assert!(words == [0x7000, 0xfa3, 1] || words == [0x8000, 0xfa3, 1]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_0077f490(&mut e, 0);
    fn_0077f490(&mut e, 1);
    assert_eq!(e.mem.u32(hud.addr() + 0x250), 456);
    let tiles: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| words[0])
        .collect();
    assert_eq!(tiles, vec![0x7000, 0x8000]);
}
