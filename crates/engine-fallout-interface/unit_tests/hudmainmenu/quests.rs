use super::*;

#[test]
fn kill_quest_name_hides_tiles_then_releases_queue_records() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(0x011d_96bc, 0x6000);
    let pool = e.mem.alloc(8);
    let node = e.mem.alloc(8);
    let slot = e.mem.alloc(4);
    let record_slot = e.mem.alloc(4);
    e.mem.set_u32(slot, 0x8000);
    e.mem.set_u32(record_slot, 0x9000);
    e.mem.set_u32(hud.addr() + 0x60, pool);
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[pool + 4]);
        Ret {
            eax: node,
            ..Ret::default()
        }
    });
    e.register_double(0x0057_cbe0, move |e, words| {
        assert_eq!(words[0], pool + 4);
        assert_eq!(e.mem.u32(words[1]), node);
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, words| {
        assert_eq!(words, &[0x8000, 0xfa3, 0]);
        Ret::default()
    });
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret {
            eax: record_slot,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_1030, |_, words| {
        assert_eq!(words, &[0x9000]);
        Ret::default()
    });
    e.register_double(0x0063_f7b0, move |e, words| {
        assert_eq!(words, &[0x011d_970c]);
        e.mem.set_u32(record_slot, 0);
        Ret::default()
    });
    e.register_double(0x0047_0470, |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_kill_quest_name(&mut e, hud);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(calls.last().unwrap().0, 0x0047_0470);
    assert_eq!(calls.iter().filter(|(a, _)| *a == 0x0040_1030).count(), 1);
}

#[test]
fn fixed_quest_queue_clear_uses_pc_global_address() {
    let mut e = Engine::new();
    e.register_double(0x0047_0470, |_, words| {
        assert_eq!(words, &[0x011d_970c]);
        Ret::default()
    });
    fn_0077f5c0(&mut e, Ptr::NULL);
}

#[test]
fn list_first_or_fallback_uses_the_count_branch() {
    let mut e = Engine::new();
    let object = e.mem.alloc(0x710);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(object + 0x6f4, 0x1111);
    e.mem.set_u32(slot, 0x2222);
    e.register_double(0x0044_ddc0, move |e, words| {
        assert_eq!(words, &[object + 0x708]);
        Ret {
            eax: e.mem.u32(object + 0x700),
            ..Ret::default()
        }
    });
    e.register_double(0x0055_8dd0, move |_, words| {
        assert_eq!(words, &[object + 0x708, 0]);
        Ret {
            eax: slot,
            ..Ret::default()
        }
    });
    assert_eq!(fn_0077a400(&mut e, Ptr::new(object)).addr(), 0x1111);
    e.mem.set_u32(object + 0x700, 1);
    assert_eq!(fn_0077a400(&mut e, Ptr::new(object)).addr(), 0x2222);
}

#[test]
fn coordinate_pair_stores_float_words() {
    let mut e = Engine::new();
    let object = e.mem.alloc(0x84);
    fn_0077a450(&mut e, Ptr::new(object), -0.25, 1.5);
    assert_eq!(e.mem.u32(object + 0x7c), (-0.25_f32).to_bits());
    assert_eq!(e.mem.u32(object + 0x80), 1.5_f32.to_bits());
}

#[test]
fn quest_name_queue_sets_active_quest_by_flags() {
    for (flags, completed, active, expected_state, expected_active) in [
        (0_u8, false, 0_u32, 0_u32, Some(0x1234_u32)),
        (0, true, 0x1234, 1, Some(0)),
        (0x40, false, 0x1234, 2, Some(0)),
    ] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x6000);
        let hud = e.new_object::<HUDMainMenu>();
        let flags_ptr = e.mem.alloc(1);
        e.mem.set_u8(flags_ptr, flags);
        e.mem.set_u32(0x011d_96c0, hud.addr());
        e.mem.set_u32(0x011d_ea3c, 0x7777);
        e.register_double(0x0045_38a0, |_, words| {
            assert_eq!(words, &[0x011d_96cc, 0]);
            Ret::default()
        });
        e.register_double(0x0045_38c0, |_, words| {
            assert_eq!(words, &[0x011d_96cc]);
            Ret::default()
        });
        e.register_double(0x0082_5c00, |_, words| {
            assert_eq!(words, &[0x011f_6394]);
            Ret {
                eax: 42,
                ..Ret::default()
            }
        });
        e.register_double(0x0040_1000, |e, words| {
            assert_eq!(words, &[0x324]);
            Ret {
                eax: e.mem.alloc(0x324),
                ..Ret::default()
            }
        });
        e.register_double(0x005a_8080, move |_, words| {
            assert_eq!(words, &[0x1234]);
            Ret {
                eax: flags_ptr,
                ..Ret::default()
            }
        });
        e.register_double(0x0059_e400, move |_, words| {
            assert_eq!(words, &[0x1234]);
            Ret {
                eax: u32::from(completed),
                ..Ret::default()
            }
        });
        e.register_double(0x005c_bb50, move |_, words| {
            assert_eq!(words, &[0x7777]);
            Ret {
                eax: active,
                ..Ret::default()
            }
        });
        e.register_double(0x0095_29d0, |_, _| Ret::default());
        e.register_double(0x0076_bad0, move |e, words| {
            assert_eq!(e.mem.u32(words[0]), 0x1234);
            assert_eq!(e.mem.u32(words[0] + 4), expected_state);
            Ret::default()
        });
        e.call_log = Some(vec![]);
        hud_main_menu_show_quest_name(&mut e, Ptr::new(0x1234));
        assert_eq!(e.mem.u32(0x011d_96ac), 42);
        let updates: Vec<_> = e
            .call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x0095_29d0)
            .collect();
        assert_eq!(updates.len(), usize::from(expected_active.is_some()));
        if let Some(target) = expected_active {
            assert_eq!(&updates[0].1, &[0x7777, target]);
        }
    }
}

#[test]
fn quest_flag_helper_reads_only_the_0x40_bit() {
    let mut e = Engine::new();
    let flags = e.mem.alloc(1);
    e.register_double(0x005a_8080, move |_, words| {
        assert_eq!(words, &[0x1234]);
        Ret {
            eax: flags,
            ..Ret::default()
        }
    });
    e.mem.set_u8(flags, 0x80);
    assert!(!fn_0077a590(&mut e, Ptr::new(0x1234)));
    e.mem.set_u8(flags, 0xc0);
    assert!(fn_0077a590(&mut e, Ptr::new(0x1234)));
}

#[test]
fn objective_queue_copies_text_and_two_status_bytes() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    hud_main_menu_show_quest_objective(&mut e, Ptr::new(0x1234), 1, 2);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.register_double(0x0045_38a0, |_, words| {
        assert_eq!(words, &[0x011d_9730, 0]);
        Ret::default()
    });
    e.register_double(0x0045_38c0, |_, words| {
        assert_eq!(words, &[0x011d_9730]);
        Ret::default()
    });
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 77,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_1000, |e, words| {
        assert_eq!(words, &[0x106]);
        Ret {
            eax: e.mem.alloc(0x106),
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d30, |e, words| {
        assert_eq!(&words[1..], &[0x104, 0x1234]);
        e.mem.set_u8(words[0], b'Q');
        Ret::default()
    });
    e.register_double(0x005a_e3d0, move |e, words| {
        assert_eq!(words[0], hud.addr() + 0x258);
        let entry = e.mem.u32(words[1]);
        assert_eq!(e.mem.u8(entry), b'Q');
        assert_eq!(e.mem.u8(entry + 0x104), 9);
        assert_eq!(e.mem.u8(entry + 0x105), 4);
        Ret::default()
    });
    hud_main_menu_show_quest_objective(&mut e, Ptr::new(0x1234), 9, 4);
    assert_eq!(e.mem.u32(0x011d_96ac), 77);
}

#[test]
fn kill_quest_objectives_clears_active_tile_traits() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x5000, 0x1000);
    e.map(0x6000, 4);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(hud.addr() + 0x5c, 0x5000);
    e.mem.set_i32(hud.addr() + 0x1c4, 0);
    e.mem.set_u32(0x6000, 0x7000);
    e.register_double(0x0072_6070, move |_, words| {
        if words[0] == 0x5004 {
            Ret {
                eax: 1,
                ..Ret::default()
            }
        } else {
            assert_eq!(words, &[hud.addr() + 0x258]);
            Ret::default()
        }
    });
    e.register_double(0x0068_3520, |e, words| {
        assert_eq!(words[0], 0x5004);
        e.mem.set_u32(words[1], 0);
        Ret {
            eax: 0x6000,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, words| {
        assert_eq!(words, &[0x7000, 0xfa3, 0]);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, words| {
        assert_eq!(words[0], 0x7000);
        assert_eq!(words[2..], [0.0_f32.to_bits(), 1]);
        Ret::default()
    });
    e.register_double(0x00a0_1860, |_, words| {
        let trait_id = match words[0] {
            0x0107_3724 => 0x123,
            0x0107_3718 => 0x124,
            address => panic!("unexpected text trait {address:#x}"),
        };
        Ret {
            eax: trait_id,
            ..Ret::default()
        }
    });
    e.register_double(0x0082_56d0, move |_, words| {
        assert_eq!(words, &[hud.addr() + 0x258]);
        Ret::default()
    });
    e.register_double(0x0068_15c0, move |_, words| {
        assert_eq!(words, &[hud.addr() + 0x258]);
        Ret {
            eax: 0x6000,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_1030, |_, words| {
        assert_eq!(words, &[0x7000]);
        Ret::default()
    });
    e.register_double(0x0047_0470, move |_, words| {
        assert_eq!(words, &[hud.addr() + 0x258]);
        Ret::default()
    });

    hud_main_menu_kill_quest_objectives(&mut e, hud);
    assert_eq!(e.mem.u32(0x011d_96c0), hud.addr());
}
