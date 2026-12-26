use super::*;

#[test]
fn hotkey_wheel_keyboard_press_sets_highlight_and_empty_item_icon() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let hud = e.new_object::<HUDMainMenu>();
    let wheel = hud.addr() + 0x1c8;
    let label = e.mem.alloc(4);
    let icon = e.mem.alloc(4);
    e.mem.set_u32(hud.addr() + 0xcc, label);
    e.mem.set_u32(hud.addr() + 0xc8, icon);
    e.map(0x5000, 0x1000);
    e.mem.set_u32(0x011d_ea3c, 0x5000);
    e.mem.set_u32(0x011d_ea0c, 0x6000);
    e.register_double(0x004b_7210, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x7000,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_23a0, |_, words| {
        assert_eq!(words, &[0x7000]);
        Ret::default()
    });
    let mut player_slots = [0_u32; 0x8c];
    player_slots[0x22c / 4] = 0x0200_0000;
    e.put_vtable(0x0300_5000, &player_slots);
    e.mem.set_u32(0x5000, 0x0300_5000);
    e.register_double(0x0200_0000, |_, words| {
        assert_eq!(words, &[0x5000, 0]);
        Ret::default()
    });
    e.register_double(0x005a_03f0, |_, words| {
        assert_eq!(words, &[0x5000, 4]);
        Ret::default()
    });
    e.register_double(0x004b_71d0, |_, words| {
        assert!(words.is_empty());
        Ret::default()
    });
    e.register_double(0x006e_4ba0, move |_, words| {
        assert_eq!(words, &[wheel]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0087_7720, |_, words| {
        assert_eq!(words, &[0x6000]);
        Ret {
            eax: 0x7111,
            ..Ret::default()
        }
    });
    e.register_double(0x00a2_4660, |_, words| {
        assert_eq!(words, &[0x7111, 0x11, 1]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x004b_f220, |_, words| {
        assert_eq!(words, &[0x5000]);
        Ret::default()
    });
    e.register_double(0x0082_5c00, |_, words| {
        assert_eq!(words, &[0x011f_6394]);
        Ret {
            eax: 1234,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_1bd0, move |_, words| {
        assert_eq!(words, &[wheel, 0]);
        Ret::default()
    });
    e.register_double(0x00a0_1350, move |_, words| {
        assert_eq!(words, &[label, 0xfc4, 0x0102_0770, 1]);
        Ret::default()
    });
    e.register_double(0x00a0_1860, |_, words| {
        assert_eq!(words, &[0x0107_3814]);
        Ret {
            eax: 0xffe,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert_eq!(words, &[icon, 0xffe, 0]);
        Ret::default()
    });
    e.register_double(0x0070_1740, move |_, words| {
        assert_eq!(words, &[wheel]);
        Ret::default()
    });
    hud_main_menu_update_hotkeys_wheel(&mut e, hud);
    assert_eq!(e.mem.u32(0x011d_9e8c), 1234);
}

#[test]
fn hotkey_wheel_blocked_gate_hides_wheel_before_player_access() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let hud = e.new_object::<HUDMainMenu>();
    let label = e.mem.alloc(4);
    e.mem.set_u32(hud.addr() + 0xcc, label);
    e.mem.set_u32(0x011d_9e8c, 99);
    e.register_double(0x004b_7210, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x7000,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_23a0, |_, words| {
        assert_eq!(words, &[0x7000]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    let wheel = hud.addr() + 0x1c8;
    e.register_double(0x0070_1760, move |_, words| {
        assert_eq!(words, &[wheel, 0]);
        Ret::default()
    });
    e.register_double(0x0070_0320, move |_, words| {
        assert_eq!(words, &[label, 0xfa3, 0]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_update_hotkeys_wheel(&mut e, hud);
    assert_eq!(e.mem.u32(0x011d_9e8c), 0);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 4);
}
