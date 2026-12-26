use super::*;

#[test]
fn quest_text_waits_for_supported_hud_mode_and_debounce() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.call_log = Some(vec![]);
    hud_main_menu_update_quest_text(&mut e, menu);
    assert!(e.call_log.as_ref().unwrap().is_empty());
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_i32(menu.addr() + 0x1c4, 7);
    hud_main_menu_update_quest_text(&mut e, menu);
    assert!(e.call_log.as_ref().unwrap().is_empty());
    e.mem.set_i32(menu.addr() + 0x1c4, 0);
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 1999,
            ..Ret::default()
        }
    });
    hud_main_menu_update_quest_text(&mut e, menu);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 1);
}

/// A HUD with one queued message for `quest_popup_text`: the engine, the menu, the glyph
/// tile and the word counting the glyph pool's answers.
fn quest_popup_glyph_world() -> (Engine, Ptr<HUDMainMenu>, u32, u32) {
    let mut e = Engine::new();
    for (base, size) in [
        (0x011d_0000, 0x6000),
        (0x011d_9000, 0x6000),
        (0x0101_6000, 0x2000),
        (0x0102_0000, 0x1000),
    ] {
        e.map(base, size);
    }
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f64(0x0101_7b70, 1000.0);
    e.mem.set_f64(0x0102_0998, 5.0);
    e.mem.set_f32(0x011d_2688, 0.01);
    e.mem.set_f32(0x011d_4d14, 1.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let pool = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x60, pool);
    let head = e.mem.alloc(0x224);
    e.mem.set_u32(head + 4, 3);
    e.mem.set_i32(head + 0x21c, -1);
    e.mem.set_u8(head + 0x10c, b'a');
    e.mem.set_u8(head + 0x10d, 0);
    let head_slot = e.mem.alloc(4);
    e.mem.set_u32(head_slot, head);
    let glyph = e.mem.alloc(4);
    let glyph_slot = e.mem.alloc(4);
    e.mem.set_u32(glyph_slot, glyph);
    let glyph_text = e.mem.alloc(2);
    e.mem.set_u8(glyph_text, b'A');
    let taken = e.mem.alloc(4);
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret {
            eax: head_slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d30, |e, words| {
        assert_eq!(words[1], 0x104);
        for index in 0..0x104_u32 {
            let value = e.mem.u8(words[2] + index);
            e.mem.set_u8(words[0] + index, value);
        }
        Ret::default()
    });
    e.register_double(0x00ec_a7f4, |_, words| Ret {
        eax: words[0] & !0x20,
        ..Ret::default()
    });
    e.register_double(0x0044_a670, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x005b_d5b0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x4400,
            ..Ret::default()
        }
    });
    e.register_double(0x00a1_b020, |e, words| {
        assert_eq!(words.len(), 6);
        assert_eq!(words[0], 0x4400);
        assert_eq!(words[5], 0);
        e.mem.set_f32(words[1], 10.0);
        e.mem.set_f32(words[1] + 4, 1.0);
        Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, words| {
        let value = f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32));
        Ret {
            eax: value.trunc() as i32 as u32,
            ..Ret::default()
        }
    });
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0057_cbe0, move |e, words| {
        let count = e.mem.u32(taken);
        e.mem.set_u32(taken, count + 1);
        e.mem.set_u32(words[1], if count == 0 { 2 } else { 0 });
        Ret {
            eax: glyph_slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_1350, |e, words| {
        assert_eq!(e.mem.u8(words[2]), b'A');
        Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match words[1] {
            0xfba => 1.0,
            0xfb9 => 8.0,
            0xfa1 => 0.0,
            _ => panic!("unexpected glyph trait"),
        },
        ..Ret::default()
    });
    e.register_double(0x0040_3e20, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x0071_5c60, |_, _| Ret::default());
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x00a0_11f0, move |_, _| Ret {
        eax: glyph_text,
        ..Ret::default()
    });
    e.register_double(0x0040_fbe0, |_, _| Ret::default());
    e.register_double(0x0040_1030, |_, _| Ret::default());
    e.register_double(0x0063_f7b0, |_, _| Ret::default());
    e.register_double(0x0077_c170, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    (e, menu, glyph, taken)
}

#[test]
fn quest_popup_glyph_uses_uppercase_text_and_staggered_show_time() {
    let (mut e, menu, glyph, taken) = quest_popup_glyph_world();
    quest_popup_text(&mut e, menu, 100, 0.0, 0, 500);
    assert_eq!(e.mem.u32(taken), 2);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x0071_5c60 && words == &args![glyph, 0x1004_u32, 509_u32]
    }));
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_12d0 && words[0] == glyph && words[1] == 0x1005
    }));
}

/// 0077b028..0077b04e, 0077b0a5..0077b0b3, 0077b0fc..0077b10d under each control word: the
/// pause (chopped), the end time as a float and as a double.
#[test]
fn quest_popup_glyph_times_round_at_the_precision_of_the_running_thread() {
    let run = |word: u16, pause: f32, duration: f32, now: u32| {
        let (mut e, menu, glyph, _) = quest_popup_glyph_world();
        e.mem.set_f32(0x011d_2688, pause);
        e.mem.set_f32(0x011d_4d14, duration);
        crate::x87::set_control_word(word);
        quest_popup_text(&mut e, menu, 100, 0.0, 0, now);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        let calls = e.call_log.take().unwrap();
        let words = |address: u32, id: u32, at: usize| {
            calls
                .iter()
                .find(|(a, w)| *a == address && w[at] == id)
                .map(|(_, w)| w.clone())
                .unwrap()
        };
        let reported = words(0x0040_fbe0, 0x0107_3624, 0);
        (
            words(0x0071_5c60, glyph, 0)[2],
            words(0x00a0_12d0, 0x1005, 1)[2],
            f64::from_bits(u64::from(reported[2]) | u64::from(reported[3]) << 32),
        )
    };
    let (at_24, at_53) = (0x007f, crate::x87::DEFAULT_CONTROL_WORD);
    // 0.7f * 1000 is 699.99998 at 53 bits, chopped to 699; 700 at 24 bits.
    assert_eq!((0.7f32 * 1000.0f32) as u32, 700);
    assert_eq!((f64::from(0.7f32) * 1000.0) as u32, 699);
    assert_eq!(run(at_24, 0.7, 1.0, 500).0, 1200);
    assert_eq!(run(at_53, 0.7, 1.0, 500).0, 1199);
    // With the pause at 500, the time is 16777217. 1.1f * 1000 is 1100.0000238 at 53 bits,
    // so the sum is above 16778317, halfway between two floats; at 24 bits the product is
    // 1100, and the sum lands on 16778317 and rounds to the even one.
    let now = 16776717_u32;
    let sum_53 = f64::from(1.1f32) * 1000.0 + 16777217.0;
    let end_24 = (f64::from(1.1f32 * 1000.0f32) + 16777217.0) as f32;
    assert_eq!((sum_53 as f32, end_24), (16778318.0, 16778316.0));
    assert_eq!(
        run(at_24, 0.5, 1.1, now),
        (16777217, end_24.to_bits(), f64::from(end_24))
    );
    assert_eq!(
        run(at_53, 0.5, 1.1, now),
        (16777217, (sum_53 as f32).to_bits(), sum_53)
    );
}

/// 0077ae1d..0077ae2f: the first glyph's position. (1280 - 1.5 * 133.33334f) * 0.5 stays
/// below 540 at 53 bits, chopped to 539; at 24 bits the difference rounds to 1080, so 540.
#[test]
fn quest_popup_glyph_position_rounds_at_the_precision_of_the_running_thread() {
    let (j, width) = (0.5f32, 133.33334f32);
    assert_eq!(((1280.0 - (j + 1.0) * width) * j) as i32, 540);
    let exact = 1280.0 - (f64::from(j) + 1.0) * f64::from(width);
    assert_eq!((exact * f64::from(j)) as i32, 539);
    let left = |word: u16| {
        let (mut e, menu, glyph, _) = quest_popup_glyph_world();
        e.register_double(0x00a1_b020, move |e, words| {
            e.mem.set_f32(words[1], width);
            e.mem.set_f32(words[1] + 4, 1.0);
            Ret::default()
        });
        crate::x87::set_control_word(word);
        quest_popup_text(&mut e, menu, 1280, j, 0, 500);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        let calls = e.call_log.take().unwrap();
        calls
            .iter()
            .find(|(a, w)| *a == 0x0070_0320 && w[0] == glyph && w[1] == 0xfa1)
            .map(|(_, w)| w[2])
            .unwrap()
    };
    assert_eq!(left(0x007f), 540);
    assert_eq!(left(crate::x87::DEFAULT_CONTROL_WORD), 539);
}

/// Runs `run` under control word `word` with every tile value answering `tile_value`, up to
/// the float it stores to trait `stop`, and gives that float.
fn hud_layout_float(
    word: u16,
    tile_value: f32,
    stop: u32,
    run: impl FnOnce(&mut Engine, Ptr<HUDMainMenu>),
) -> f32 {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x0101_d000, 0x1000);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_db88, 30.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    for offset in [0x114, 0x118, 0x138] {
        e.mem.set_u32(menu.addr() + offset, 0x4000);
    }
    e.register_double(0x00a0_9030, |_, _| Ret::default());
    e.register_double(0x00a0_8b20, |_, _| Ret {
        eax: 0x4000,
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, move |_, _| Ret {
        st0: f64::from(tile_value),
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, move |_, words| {
        if words[1] == stop {
            std::panic::panic_any("stop at the float");
        }
        Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x0071_5da0, |_, _| Ret::default());
    e.register_double(0x0071_5d40, |_, _| Ret {
        st0: 1000.0,
        ..Ret::default()
    });
    e.register_double(0x0071_77c0, |_, _| Ret::default());
    e.register_double(0x0071_7820, |_, _| Ret::default());
    e.register_double(0x00ec_62c0, |_, words| Ret {
        eax: f64::from_bits(u64::from(words[0]) | u64::from(words[1]) << 32) as i32 as u32,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    crate::x87::set_control_word(word);
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run(&mut e, menu);
    }));
    crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
    assert_eq!(
        stopped.unwrap_err().downcast_ref::<&str>(),
        Some(&"stop at the float")
    );
    let calls = e.call_log.take().unwrap();
    f32::from_bits(calls.last().unwrap().1[2])
}

/// 0076c1c8..0076c1d4, 007706c7..007706d0, 0076d764..0076d770: integer minus the tile's
/// float, then 30.0 added or taken away, under each control word.
#[test]
fn hud_layout_positions_round_at_the_precision_of_the_running_thread() {
    let (at_24, at_53) = (0x007f, crate::x87::DEFAULT_CONTROL_WORD);
    let d = HudDimensions {
        screen_width: 1000,
        screen_height: 1040,
        bracket_width: 0,
        bracket_height: 0,
        original_x: 0,
        total_width: 0,
        image_width: 0,
    };
    // At 24 bits the difference rounds onto a tie of the sum's coarser spacing, which goes
    // to even; at 53 bits the sum is above that tie and rounds up.
    let tile = 11.0f32 / 65536.0;
    let by_24 = 1000.0f32 - tile + 30.0;
    let by_53 = (1000.0 - f64::from(tile) + 30.0) as f32;
    assert_ne!(by_24, by_53);
    let hud = HudLayout {
        menu: 0,
        checked: false,
    };
    let action_points = |word| {
        hud_layout_float(word, tile, 0xfa1, |e, _| {
            create_action_points(e, hud, d).unwrap()
        })
    };
    assert_eq!(action_points(at_24), by_24);
    assert_eq!(action_points(at_53), by_53);
    let geometry = |word| hud_layout_float(word, tile, 0xfa1, do_idle_geometry);
    assert_eq!(geometry(at_24), by_24);
    assert_eq!(geometry(at_53), by_53);
    // Going down the difference rounds at a coarser spacing than the result has.
    let tile = 1.0f32 / 16384.0;
    let by_24 = 1040.0f32 - tile - 30.0;
    let by_53 = (1040.0 - f64::from(tile) - 30.0) as f32;
    assert_ne!(by_24, by_53);
    let subtitles = |word| {
        hud_layout_float(word, tile, 0xfa2, |e, _| {
            create_info_subtitles(e, hud, d).unwrap()
        })
    };
    assert_eq!(subtitles(at_24), by_24);
    assert_eq!(subtitles(at_53), by_53);
}

#[test]
fn quest_popup_sound_getter_preserves_arguments_for_handle_lookup() {
    for (kind, name) in [(0_u32, 0x0106_f370), (3, 0), (2, 0x0107_3700)] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x1000);
        let head = e.mem.alloc(0x224);
        e.mem.set_u32(head + 4, kind);
        let head_slot = e.mem.alloc(4);
        e.mem.set_u32(head_slot, head);
        let expected_name = if kind == 3 { head + 0x220 } else { name };
        e.register_double(0x0041_a250, |_, _| Ret::default());
        e.register_double(0x0068_15c0, move |_, _| Ret {
            eax: head_slot,
            ..Ret::default()
        });
        e.register_double(0x0045_3a70, |_, words| {
            assert!(words.is_empty());
            Ret {
                eax: 0x4444,
                ..Ret::default()
            }
        });
        e.register_double(0x00ad_7550, move |_, words| {
            assert_eq!(words.len(), 4);
            assert_eq!(words[0], 0x4444);
            assert_ne!(words[1], 0);
            assert_eq!(words[2], expected_name);
            assert_eq!(words[3], 0x121);
            Ret {
                eax: 0x5555,
                ..Ret::default()
            }
        });
        e.register_double(0x0041_8900, |_, words| {
            assert_eq!(words[1], 0x5555);
            std::panic::panic_any("stop after sound lookup")
        });
        let menu = e.new_object::<HUDMainMenu>();
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            quest_popup_start(&mut e, menu);
        }));
        assert_eq!(
            stopped.unwrap_err().downcast_ref::<&str>(),
            Some(&"stop after sound lookup")
        );
    }
}

/// A HUD for `quest_popup_start` that stops at the show time: the engine and the menu.
fn quest_popup_show_time_world() -> (Engine, Ptr<HUDMainMenu>) {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_5000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let tile_list = e.mem.alloc(8);
    e.mem.set_u32(menu.addr() + 0x60, tile_list);
    let tile_slot = e.mem.alloc(4);
    e.mem.set_u32(tile_slot, 0x4000);
    let head = e.mem.alloc(0x224);
    let head_slot = e.mem.alloc(4);
    e.mem.set_u32(head_slot, head);
    for address in [
        0x0041_a250,
        0x0045_3a70,
        0x00ad_7550,
        0x0041_8900,
        0x0048_3710,
        0x00ad_8830,
        0x0040_3df0,
        0x00a0_1350,
        0x0070_0320,
        0x00a0_11b0,
        0x00ec_62c0,
        0x00a0_11f0,
        0x005b_d5b0,
        0x00a1_b020,
        0x00a0_12d0,
        0x0071_5d40,
        0x0071_77c0,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x0068_15c0, move |_, _| Ret {
        eax: head_slot,
        ..Ret::default()
    });
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 0x8000_0010,
        ..Ret::default()
    });
    e.register_double(0x0073_ac90, move |_, words| {
        assert_eq!(words, &[tile_list + 4]);
        Ret {
            eax: tile_slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0071_5c60, |_, _| {
        std::panic::panic_any("stop at show time")
    });
    e.call_log = Some(vec![]);
    (e, menu)
}

#[test]
fn quest_popup_show_time_uses_unsigned_trait_setter() {
    // 0077ac19: the popup's show time (trait 0x1004) goes through 00715c60 (FILD
    // qword of the zero-extended tick), not the signed 00700320.
    let (mut e, menu) = quest_popup_show_time_world();
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        quest_popup_start(&mut e, menu);
    }));
    assert_eq!(
        stopped.unwrap_err().downcast_ref::<&str>(),
        Some(&"stop at show time")
    );
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls.last().unwrap(),
        &(
            0x0071_5c60,
            args![0x4000_u32, 0x1004_u32, 0x8000_0010_u32].to_vec()
        )
    );
    assert!(calls
        .iter()
        .all(|(address, words)| *address != 0x0070_0320 || words[1] != 0x1004));
}

/// 0077ac49..0077ac57: FMUL double, FADD double, FSTP float under each control word. The
/// numbers are worked out in `quest_popup_glyph_times_round_at_the_precision_of_the_running_thread`.
#[test]
fn quest_popup_end_time_rounds_at_the_precision_of_the_running_thread() {
    let end = |word: u16| {
        let (mut e, menu) = quest_popup_show_time_world();
        e.map(0x0101_7000, 0x1000);
        e.mem.set_f64(0x0101_7b70, 1000.0);
        let setting = e.mem.alloc(4);
        e.mem.set_f32(setting, 1.1);
        e.register_double(0x0040_3e20, move |_, words| {
            assert_eq!(words, &[0x011d_4d14]);
            Ret {
                eax: setting,
                ..Ret::default()
            }
        });
        e.register_double(0x0082_5c00, |_, _| Ret {
            eax: 16777217,
            ..Ret::default()
        });
        e.register_double(0x0071_5c60, |_, _| Ret::default());
        e.register_double(0x00a0_12d0, |_, words| {
            if words[1] == 0x1005 {
                std::panic::panic_any("stop at the end time");
            }
            Ret::default()
        });
        crate::x87::set_control_word(word);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            quest_popup_start(&mut e, menu);
        }));
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        assert_eq!(
            stopped.unwrap_err().downcast_ref::<&str>(),
            Some(&"stop at the end time")
        );
        let calls = e.call_log.take().unwrap();
        f32::from_bits(calls.last().unwrap().1[2])
    };
    assert_eq!(
        (f64::from(1.1f32 * 1000.0f32) + 16777217.0) as f32,
        16778316.0
    );
    assert_eq!((f64::from(1.1f32) * 1000.0 + 16777217.0) as f32, 16778318.0);
    assert_eq!(end(0x007f), 16778316.0);
    assert_eq!(end(crate::x87::DEFAULT_CONTROL_WORD), 16778318.0);
}

#[test]
fn quest_queue_head_reads_fixed_queue() {
    let mut e = Engine::new();
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, 0x4567);
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret {
            eax: slot,
            ..Ret::default()
        }
    });
    assert_eq!(fn_0077b2a0(&mut e, Ptr::new(0x1234)).addr(), 0x4567);
}

#[test]
fn quest_queue_empty_ignores_received_this() {
    let mut e = Engine::new();
    e.register_double(0x0082_56d0, |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    assert!(fn_0077b2c0(&mut e, Ptr::new(0x1234)));
}

#[test]
fn quest_queue_pop_uses_fixed_queue() {
    let mut e = Engine::new();
    e.register_double(0x0063_f7b0, |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret::default()
    });
    fn_0077b2e0(&mut e, Ptr::new(0x1234));
}
