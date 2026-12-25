use super::*;

#[test]
fn reminder_fade_skips_first_31_tiles_before_empty_queue() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x5c, pool);
    e.register_double(0x0071_5d40, |_, _| Ret {
        st0: 1920.0,
        ..Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 1920,
        ..Ret::default()
    });
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        Ret::default()
    });
    e.register_double(0x0057_cbe0, move |_, words| {
        assert_eq!(words[0], pool + 4);
        Ret::default()
    });
    e.register_double(0x0068_3520, move |_, words| {
        assert_eq!(words[0], pool + 4);
        Ret::default()
    });
    e.register_double(0x0072_6070, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        Ret::default()
    });
    e.register_double(0x00a0_0940, |_, words| {
        assert_eq!(words, &[0x0107_3724, u32::MAX]);
        Ret {
            eax: 0x1234,
            ..Ret::default()
        }
    });
    e.register_double(0x0082_56d0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_handle_reminder_fade(&mut e, menu, Ptr::new(pool));
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x0057_cbe0)
            .count(),
        31
    );
    assert_eq!(e.mem.u32(0x011d_9e70), 0x1234);
}

#[test]
fn reminder_fade_places_queued_tile_with_sound_and_reflows_width() {
    use std::cell::Cell;
    use std::rc::Rc;

    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_0000, 0x20000);
    e.mem.set_f64(0x0102_fc70, 20.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x5c, pool);
    let marker_tile = e.mem.alloc(4);
    let icon_tile = e.mem.alloc(4);
    let marker_slot = e.mem.alloc(4);
    let icon_slot = e.mem.alloc(4);
    e.mem.set_u32(marker_slot, marker_tile);
    e.mem.set_u32(icon_slot, icon_tile);
    let text = e.mem.alloc(8);
    let record = e.mem.alloc(0x110);
    let record_slot = e.mem.alloc(4);
    e.mem.set_u32(record_slot, record);
    let removed = Rc::new(Cell::new(false));
    let removed_for_empty = removed.clone();
    e.register_double(0x0082_56d0, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x258]);
        Ret {
            eax: u32::from(removed_for_empty.get()),
            ..Ret::default()
        }
    });
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x258]);
        Ret {
            eax: record_slot,
            ..Ret::default()
        }
    });
    let removed_for_pop = removed.clone();
    e.register_double(0x0090_5330, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x258, record_slot]);
        removed_for_pop.set(true);
        Ret::default()
    });
    e.register_double(0x0071_5d40, |_, words| {
        assert!(words.is_empty());
        Ret {
            st0: 1920.0,
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, words| {
        let value = f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32));
        Ret {
            eax: value as i32 as u32,
            ..Ret::default()
        }
    });
    let mut first_calls = 0;
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        first_calls += 1;
        Ret {
            eax: if first_calls < 3 { 1 } else { 0 },
            ..Ret::default()
        }
    });
    let mut icon_first_calls = 0;
    e.register_double(0x0072_6070, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        icon_first_calls += 1;
        Ret {
            eax: if icon_first_calls < 3 { 2 } else { 0 },
            ..Ret::default()
        }
    });
    let mut advances = 0;
    e.register_double(0x0057_cbe0, move |e, words| {
        assert_eq!(words[0], pool + 4);
        advances += 1;
        if advances > 31 {
            e.mem.set_u32(words[1], 0);
            Ret {
                eax: if advances == 32 {
                    marker_slot
                } else {
                    icon_slot
                },
                ..Ret::default()
            }
        } else {
            Ret::default()
        }
    });
    let mut takes = 0;
    e.register_double(0x0068_3520, move |_, words| {
        assert_eq!(words[0], pool + 4);
        takes += 1;
        Ret {
            eax: match takes {
                1 => marker_slot,
                2 => icon_slot,
                _ => 0,
            },
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1860, |_, words| {
        assert_eq!(words, &[0x0107_37b4]);
        Ret {
            eax: 0x1234,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1230, move |_, words| {
        assert_eq!(words, &[marker_tile, 0xfa3]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, move |_, words| {
        assert_eq!(words[3], 1);
        assert!(
            words == [marker_tile, 0xfc4, record, 1] || words == [icon_tile, 0xfcc, 0x0107_374c, 1]
        );
        Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_11b0, move |_, words| Ret {
        st0: match words {
            [tile, 0xfa1] if *tile == marker_tile => 30.0,
            [tile, 0xfba] if *tile == marker_tile => 1.0,
            [tile, 0xfb9] if *tile == marker_tile => 7.0,
            _ => panic!("unexpected float trait"),
        },
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        assert_eq!(words[0..2], [icon_tile, 0xfa1]);
        assert_eq!(f32::from_bits(words[2]), 10.0);
        assert_eq!(words[3], 1);
        Ret::default()
    });
    e.register_double(0x0040_6d00, |_, words| {
        assert_eq!(words[1..], [0x104, 0x0107_3744, 0]);
        Ret::default()
    });
    e.register_double(0x0070_7e10, move |_, words| {
        assert_eq!(words[0], marker_tile);
        Ret::default()
    });
    e.register_double(0x0045_3a70, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x5555,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_7550, |_, words| {
        assert_eq!(words[0], 0x5555);
        assert_ne!(words[1], 0);
        assert_eq!(words[2..], [0x0107_3734, 0x121]);
        Ret {
            eax: 0x6666,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_8830, |_, words| {
        assert_eq!(words, &[0x6666, 0]);
        Ret::default()
    });
    e.register_double(0x0048_3710, |_, _| Ret::default());
    e.register_double(0x00a0_11f0, move |_, words| {
        assert_eq!(words, &[marker_tile, 0xfc4]);
        Ret {
            eax: text,
            ..Ret::default()
        }
    });
    e.register_double(0x005b_d5b0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x7777,
            ..Ret::default()
        }
    });
    e.register_double(0x00a1_b020, move |e, words| {
        assert_eq!(words[0], 0x7777);
        assert_eq!(words[2..], [text, 7, 1.0_f32.to_bits(), 0]);
        e.mem.set_f32(words[1] + 4, 30.0);
        Ret::default()
    });
    e.register_double(0x00a0_0940, |_, words| {
        assert_eq!(words, &[0x0107_3724, u32::MAX]);
        Ret {
            eax: 0x8888,
            ..Ret::default()
        }
    });
    hud_main_menu_handle_reminder_fade(&mut e, menu, Ptr::new(pool));
    assert!(removed.get());
    assert_eq!(e.mem.u8(menu.addr() + 0x261), 1);
    assert_eq!(e.mem.u32(0x011d_9e70), 0x8888);
}

#[test]
fn reminder_fade_reloads_alpha_and_wait_trait_after_callback() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_0000, 0x20000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f64(0x0102_1928, 3.0);
    e.mem.set_f32(0x011d_979c, 0.75);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x5c, pool);
    let marker = e.mem.alloc(4);
    let icon = e.mem.alloc(4);
    let marker_slot = e.mem.alloc(4);
    let icon_slot = e.mem.alloc(4);
    e.mem.set_u32(marker_slot, marker);
    e.mem.set_u32(icon_slot, icon);
    let seconds = e.mem.alloc(4);
    e.mem.set_f32(seconds, 1.0);
    e.register_double(0x0071_5d40, |_, _| Ret {
        st0: 1920.0,
        ..Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 1920,
        ..Ret::default()
    });
    let mut first_calls = 0;
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        first_calls += 1;
        Ret {
            eax: if first_calls == 1 { 0 } else { 1 },
            ..Ret::default()
        }
    });
    let mut icon_first_calls = 0;
    e.register_double(0x0072_6070, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        icon_first_calls += 1;
        Ret {
            eax: if icon_first_calls == 1 { 0 } else { 1 },
            ..Ret::default()
        }
    });
    let mut advances = 0;
    e.register_double(0x0057_cbe0, move |e, words| {
        assert_eq!(words[0], pool + 4);
        advances += 1;
        if advances <= 31 {
            Ret::default()
        } else {
            e.mem.set_u32(words[1], 0);
            Ret {
                eax: if advances == 32 {
                    marker_slot
                } else {
                    icon_slot
                },
                ..Ret::default()
            }
        }
    });
    e.register_double(0x0068_3520, move |_, words| {
        assert_eq!(words[0], pool + 4);
        Ret::default()
    });
    e.register_double(0x0082_56d0, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x258]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_0940, |_, words| {
        assert_eq!(words, &[0x0107_3724, u32::MAX]);
        Ret {
            eax: 0x1111,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1230, move |_, words| {
        assert_eq!(words, &[marker, 0xfa3]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_11b0, move |_, words| {
        assert_eq!(words, &[marker, 0x1111]);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert_eq!(words, &[marker, 0x1111, 0]);
        Ret::default()
    });
    e.register_double(0x0040_3e20, move |_, words| {
        assert_eq!(words, &[0x011d_4cc0]);
        Ret {
            eax: seconds,
            ..Ret::default()
        }
    });
    let calls = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
    let calls_for_double = calls.clone();
    e.register_double(0x00a0_7c60, move |e, words| {
        calls_for_double.borrow_mut().push(words.to_vec());
        if calls_for_double.borrow().len() == 1 {
            e.mem.set_f32(0x011d_979c, 0.25);
            e.mem.set_u32(0x011d_9e70, 0x2222);
        }
        Ret::default()
    });
    hud_main_menu_handle_reminder_fade(&mut e, menu, Ptr::new(pool));
    let calls = calls.borrow();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        calls[0],
        vec![marker, 0xfa9, 0, 0.75_f32.to_bits(), 0.5_f32.to_bits(), 0]
    );
    assert_eq!(calls[1][0..2], [marker, 0x2222]);
    assert_eq!(
        calls[2],
        vec![icon, 0xfa9, 0, 0.25_f32.to_bits(), 0.5_f32.to_bits(), 0]
    );
}

/// 0077b430 (0077bbcd / 0077bbd1): the visible-marker loop compares markers[count] with
/// icons[count - 1], so two visible reminders are both collected and the second gets
/// its wait fade (0077bccc..0077bd0e).
#[test]
fn reminder_fade_collects_a_second_visible_marker() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_0000, 0x20000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f64(0x0102_1928, 3.0);
    e.mem.set_f32(0x011d_979c, 0.75);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x5c, pool);
    let markers = [e.mem.alloc(4), e.mem.alloc(4)];
    let icons = [e.mem.alloc(4), e.mem.alloc(4)];
    // The slots 0057cbe0 answers in order: marker, icon, marker, icon.
    let slots: Vec<u32> = [markers[0], icons[0], markers[1], icons[1]]
        .iter()
        .map(|tile| {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, *tile);
            slot
        })
        .collect();
    let seconds = e.mem.alloc(4);
    e.mem.set_f32(seconds, 1.0);
    e.register_double(0x0071_5d40, |_, _| Ret {
        st0: 1920.0,
        ..Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 1920,
        ..Ret::default()
    });
    let mut first_calls = 0;
    e.register_double(0x0055_9450, move |_, _| {
        first_calls += 1;
        Ret {
            eax: u32::from(first_calls != 1),
            ..Ret::default()
        }
    });
    let mut icon_first_calls = 0;
    e.register_double(0x0072_6070, move |_, _| {
        icon_first_calls += 1;
        Ret {
            eax: u32::from(icon_first_calls != 1),
            ..Ret::default()
        }
    });
    let mut advances = 0;
    e.register_double(0x0057_cbe0, move |e, words| {
        advances += 1;
        if advances <= 31 {
            return Ret::default();
        }
        let index = advances - 32;
        // The marker cursor ends after the second marker.
        e.mem.set_u32(words[1], u32::from(index != 2));
        Ret {
            eax: slots.get(index).copied().unwrap_or(0),
            ..Ret::default()
        }
    });
    e.register_double(0x0068_3520, |_, _| Ret::default());
    e.register_double(0x0082_56d0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00a0_0940, |_, _| Ret {
        eax: 0x1111,
        ..Ret::default()
    });
    e.register_double(0x00a0_1230, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    // Every wait and alpha trait reads 0: the first marker starts its wait.
    e.register_double(0x00a0_11b0, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x0040_3e20, move |_, _| Ret {
        eax: seconds,
        ..Ret::default()
    });
    let calls = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
    let calls_for_double = calls.clone();
    e.register_double(0x00a0_7c60, move |_, words| {
        calls_for_double.borrow_mut().push(words.to_vec());
        Ret::default()
    });
    hud_main_menu_handle_reminder_fade(&mut e, menu, Ptr::new(pool));
    let calls = calls.borrow();
    assert_eq!(calls.len(), 4, "{calls:x?}");
    assert_eq!(calls[0][0..2], [markers[0], 0xfa9]);
    assert_eq!(calls[1][0..2], [markers[0], 0x1111]);
    assert_eq!(calls[2][0..2], [icons[0], 0xfa9]);
    assert_eq!(
        calls[3],
        vec![
            markers[1],
            0x1111,
            0,
            1.0_f32.to_bits(),
            1.0_f32.to_bits(),
            0
        ]
    );
}
