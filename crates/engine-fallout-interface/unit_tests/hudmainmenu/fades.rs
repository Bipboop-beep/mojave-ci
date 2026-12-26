use super::*;

#[test]
fn cinematic_fade_starts_and_ends_text_after_clock_deadlines() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_0000, 0x70000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f64(0x0107_37c0, 175.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    let cinematic_list = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x5c, pool);
    let marker = e.mem.alloc(4);
    let start_tile = e.mem.alloc(4);
    let end_tile = e.mem.alloc(4);
    let marker_slot = e.mem.alloc(4);
    let start_slot = e.mem.alloc(4);
    let end_slot = e.mem.alloc(4);
    e.mem.set_u32(marker_slot, marker);
    e.mem.set_u32(start_slot, start_tile);
    e.mem.set_u32(end_slot, end_tile);
    let text = e.mem.alloc(8);
    let start_duration = e.mem.alloc(4);
    let end_duration = e.mem.alloc(4);
    let alpha_setting = e.mem.alloc(4);
    e.mem.set_f32(start_duration, 0.5);
    e.mem.set_f32(end_duration, 1.5);
    e.mem.set_f32(alpha_setting, 1.0);
    e.register_double(0x00a0_11b0, move |_, words| Ret {
        st0: match words {
            [tile, 0xfb6] if *tile == cinematic_list => 1.0,
            [tile, 0x1004] if *tile == start_tile => 5.0,
            [tile, 0x1004] if *tile == end_tile => 0.0,
            [tile, 0x1005] if *tile == end_tile => 10.0,
            [tile, 0xfa9] if *tile == end_tile => 200.0,
            _ => panic!("unexpected cinematic float trait"),
        },
        ..Ret::default()
    });
    e.register_double(0x0055_9450, move |_, words| Ret {
        eax: if words == [pool + 4] {
            1
        } else if words == [cinematic_list + 4] {
            2
        } else {
            panic!("unexpected cinematic list")
        },
        ..Ret::default()
    });
    e.register_double(0x0057_cbe0, move |e, words| {
        if words[0] == pool + 4 {
            e.mem.set_u32(words[1], 0);
            Ret {
                eax: marker_slot,
                ..Ret::default()
            }
        } else {
            assert_eq!(words[0], cinematic_list + 4);
            let cursor = e.mem.u32(words[1]);
            e.mem.set_u32(words[1], if cursor == 2 { 3 } else { 0 });
            Ret {
                eax: if cursor == 2 { start_slot } else { end_slot },
                ..Ret::default()
            }
        }
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        assert_eq!(words, &[marker, 0xfa9, 0.0_f32.to_bits(), 1]);
        Ret::default()
    });
    e.register_double(0x00a0_1860, |_, words| {
        assert_eq!(words, &[0x0107_3724]);
        Ret {
            eax: 0x5555,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert!(
            words == [marker, 0x5555, 0]
                || words == [start_tile, 0x1004, 0]
                || words == [end_tile, 0x1005, 0]
        );
        Ret::default()
    });
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 100,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_11f0, move |_, words| {
        assert_eq!(words, &[start_tile, 0xfc4]);
        Ret {
            eax: text,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_7e10, move |_, words| {
        assert_eq!(words, &[start_tile, text]);
        Ret::default()
    });
    e.register_double(0x0040_3e20, move |_, words| Ret {
        eax: match words {
            [0x011d_2238] => start_duration,
            [0x011d_9774] => alpha_setting,
            [0x011d_4f30] => end_duration,
            _ => panic!("unexpected cinematic setting getter"),
        },
        ..Ret::default()
    });
    e.register_double(0x00a0_7c60, move |_, words| {
        assert_eq!(words[1], 0xfa9);
        if words[0] == start_tile {
            assert_eq!(
                words[2..],
                [0.0_f32.to_bits(), 255.0_f32.to_bits(), 0.5_f32.to_bits(), 0]
            );
        } else {
            assert_eq!(words[0], end_tile);
            assert_eq!(
                words[2..],
                [200.0_f32.to_bits(), 0.0_f32.to_bits(), 1.5_f32.to_bits(), 0]
            );
        }
        Ret::default()
    });
    hud_main_menu_handle_cinematic_fade(&mut e, menu, Ptr::new(cinematic_list));
}

#[test]
fn timed_hud_value_uses_low_16_bits_and_reloadable_list_owner() {
    use std::cell::Cell;
    use std::rc::Rc;

    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x2000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let player = e.mem.alloc(0xa8);
    e.mem.set_u32(0x011d_ea3c, player);
    let mut vtable = [0_u32; 4];
    vtable[3] = 0x0300_6600;
    e.put_vtable(0x0300_6500, &vtable);
    e.mem.set_u32(player + 0xa4, 0x0300_6500);
    let setting = e.mem.alloc(4);
    e.mem.set_i32(setting, 100);
    e.register_double(0x0087_f9f0, move |_, words| {
        assert_eq!(words, &[player]);
        Ret {
            eax: 0xabcd_0002,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_d4d0, move |_, words| {
        assert_eq!(words, &[0x011d_0c60]);
        Ret {
            eax: setting,
            ..Ret::default()
        }
    });
    let allocations = Rc::new(Cell::new(0));
    let allocations_for_double = allocations.clone();
    e.register_double(0x0040_1000, move |e, words| {
        assert_eq!(words, &[12]);
        allocations_for_double.set(allocations_for_double.get() + 1);
        Ret {
            eax: e.mem.alloc(12),
            ..Ret::default()
        }
    });
    e.register_double(0x0300_6600, move |_, words| {
        assert_eq!(words, &[player + 0xa4, 0x18]);
        Ret {
            st0: 3.6,
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 4,
        ..Ret::default()
    });
    e.register_double(0x005a_e3d0, move |e, words| {
        assert_eq!(words[0], menu.addr() + 0x264);
        let record = e.mem.u32(words[1]);
        assert_eq!(e.mem.u32(record), 2);
        assert_eq!(e.mem.u32(record + 4), 4);
        assert_eq!(e.mem.u32(record + 8), 0x1234);
        Ret::default()
    });
    fn_0077c440(&mut e, 0x1234);
    e.mem.set_u8(menu.addr() + 0x204, 1);
    fn_0077c440(&mut e, 0x5678);
    assert_eq!(allocations.get(), 1);
}

#[test]
fn hud_indexed_alpha_skips_pc_switch_entries_and_reloads_scale_after_clear() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_e568, 255.0);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    for index in 1..0x3b_u32 {
        e.mem.set_u32(hud.addr() + index * 4 + 0x28, 0x8000 + index);
    }
    e.register_double(0x0077_5920, move |e, words| {
        assert_eq!(words, &[hud.addr()]);
        e.mem.set_f64(0x0101_e568, 2.0);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, words| {
        assert_eq!(words[1..], [0xfa9, 1.0_f32.to_bits(), 1]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_0077e430(&mut e, 0.5);
    let indices: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x00a0_12d0)
        .map(|(_, words)| words[0] - 0x8000)
        .collect();
    assert_eq!(indices.len(), 39);
    assert!(indices.contains(&1) && indices.contains(&0xe));
    assert!(!indices.contains(&0xf) && !indices.contains(&0x14) && !indices.contains(&0x3a));
    assert!(indices.contains(&0x15) && indices.contains(&0x33));
}
