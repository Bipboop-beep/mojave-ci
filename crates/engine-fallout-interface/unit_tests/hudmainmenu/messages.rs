use super::*;

#[test]
fn subtitle_constructor_initializes_embedded_point() {
    let mut e = Engine::new();
    let subtitle: Ptr = Ptr::new(e.mem.alloc(0x11c));
    e.register_double(0x0068_15c0, |e, words| {
        e.mem.set_u32(words[0], 0x1234);
        Ret::default()
    });
    assert_eq!(fn_00775210(&mut e, subtitle), subtitle);
    assert_eq!(e.mem.u32(subtitle.addr() + 0x10c), 0x1234);
}

#[test]
fn subtitle_gate_and_zero_sound_duration_fallback() {
    let mut e = Engine::new();
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.map(0x011d_2000, 0x1000);
    e.map(0x011d_8000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_7b70, 1000.0);
    e.mem.set_u32(0x011d_ea3c, 0x5000);
    let setting = e.mem.alloc(4);
    e.mem.set_u8(setting, 1);
    let rate = e.mem.alloc(4);
    e.mem.set_f32(rate, 0.5);
    let subtitle = e.mem.alloc(0x11c);
    let menu = e.new_object::<HUDMainMenu>();
    let text: Ptr = Ptr::new(e.mem.alloc(8));
    e.register_double(0x0048_3710, |e, words| {
        assert_eq!(e.mem.u32(words[0]), 0xfeed);
        Ret::default()
    });
    e.register_double(0x0040_8d60, move |_, words| {
        assert_eq!(words, &[0x011d_8928]);
        Ret {
            eax: setting,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_1000, move |_, words| {
        assert_eq!(words, &[0x11c]);
        Ret {
            eax: subtitle,
            ..Ret::default()
        }
    });
    e.register_double(0x0068_15c0, |_, _| Ret::default());
    e.register_double(0x0040_6d30, |_, _| Ret::default());
    e.register_double(0x00ad_8b30, |_, _| Ret::default());
    e.register_double(0x00ec_6130, |_, _| Ret {
        eax: 5,
        ..Ret::default()
    });
    e.register_double(0x0040_3e20, move |_, words| {
        assert_eq!(words, &[0x011d_2178]);
        Ret {
            eax: rate,
            ..Ret::default()
        }
    });
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 42,
        ..Ret::default()
    });
    e.register_double(0x007c_b2e0, move |e, words| {
        assert_eq!(e.mem.u32(words[1]), subtitle);
        Ret::default()
    });
    assert!(!hud_main_menu_show_subtitle(
        &mut e,
        menu,
        Ptr::new(0),
        0xfeed,
        0,
        0,
        1,
        2,
        3,
        Ptr::new(0),
        0,
    ));
    assert!(hud_main_menu_show_subtitle(
        &mut e,
        menu,
        text,
        0xfeed,
        0,
        0,
        1,
        2,
        3,
        Ptr::new(0),
        0,
    ));
    assert_eq!(e.mem.f32(subtitle + 0x108), 2.5);
    assert_eq!(e.mem.u32(subtitle + 0x104), 42);
    assert_eq!(e.mem.u32(subtitle + 0x10c), 1);
    assert_eq!(e.mem.u32(subtitle + 0x110), 2);
    assert_eq!(e.mem.u32(subtitle + 0x114), 3);
    assert_eq!(e.mem.i32(subtitle + 0x118), 1);

    e.mem.set_u8(setting, 0);
    e.call_log = Some(vec![]);
    assert!(!hud_main_menu_show_subtitle(
        &mut e,
        menu,
        text,
        0xfeed,
        0,
        0,
        1,
        2,
        3,
        Ptr::new(0),
        0,
    ));
    assert!(!e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .any(|(address, _)| *address == 0x0040_1000));
}

#[test]
fn subtitle_selection_respects_priority_and_forced_sentinel() {
    let mut e = Engine::new();
    e.map(0x0101_3000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(0x0101_3d84, 0x7f80_0001);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    let menu = e.new_object::<HUDMainMenu>();
    let player = e.mem.alloc(4);
    let position = e.mem.alloc(12);
    e.mem.set_u32(0x011d_ea3c, player);
    let mut slots = [0_u32; 0x7e];
    slots[0x1f4 / 4] = 0x0300_1000;
    e.put_vtable(0x0300_0000, &slots);
    e.mem.set_u32(player, 0x0300_0000);
    e.register_double(0x0300_1000, move |_, _| Ret {
        eax: position,
        ..Ret::default()
    });
    let records: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x11c)).collect();
    for (record, distance, priority) in [
        (records[0], 10.0, 1),
        (records[1], 5.0, 0),
        (records[2], 7.0, i32::MAX),
    ] {
        e.mem.set_f32(record + 0x10c, distance);
        e.mem.set_i32(record + 0x118, priority);
    }
    let elements = e.mem.alloc(12);
    for (index, record) in records.iter().enumerate() {
        e.mem.set_u32(elements + index as u32 * 4, *record);
    }
    e.register_double(0x0044_ddc0, |_, _| Ret {
        eax: 3,
        ..Ret::default()
    });
    e.register_double(0x0087_7a30, move |_, words| Ret {
        eax: elements + words[1] * 4,
        ..Ret::default()
    });
    e.register_double(0x0043_9ef0, |e, words| {
        let x = e.mem.f32(words[0]);
        e.mem.set_f32(words[1], x);
        Ret {
            eax: words[1],
            ..Ret::default()
        }
    });
    e.register_double(0x004a_7290, |e, words| Ret {
        st0: f64::from(e.mem.f32(words[0])),
        ..Ret::default()
    });
    e.register_double(0x0068_5d20, |_, words| {
        assert_eq!(words, &args![f32::from_bits(0x7fc0_0001), 2_u32]);
        Ret {
            st0: 20.0,
            ..Ret::default()
        }
    });
    assert_eq!(fn_00775230(&mut e, menu).addr(), records[2]);
}

#[test]
fn hud_message_uses_pc_icon_table_and_shows_first_record() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0x90, 0x9000);
    e.mem.set_u32(menu.addr() + 0x8c, 0x9004);
    let text: Ptr = Ptr::new(e.mem.alloc(12));
    let record = e.mem.alloc(0x310);
    e.register_double(0x0040_1000, move |_, words| {
        assert_eq!(words, &[0x310]);
        Ret {
            eax: record,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d30, |_, _| Ret::default());
    e.register_double(0x0082_56d0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0090_5820, |e, words| {
        e.mem.set_u32(words[0], e.mem.u32(words[1]));
        Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    assert!(!fn_00775380(
        &mut e,
        menu,
        Ptr::new(0),
        0,
        Ptr::new(0),
        Ptr::new(0),
        1.0,
        0,
    ));
    assert!(fn_00775380(
        &mut e,
        menu,
        text,
        0,
        Ptr::new(0),
        Ptr::new(0),
        1.5,
        0,
    ));
    assert_eq!(e.mem.f32(record + 0x30c), 1.5);
    let calls = e.call_log.as_ref().unwrap();
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x0040_6d30 && words == &args![record + 0x104, 0x104_u32, 0x0102_08e0_u32]
    }));
    assert!(calls.iter().any(|(address, words)| {
        *address == 0x00a0_1350 && words == &args![0x9000_u32, 0xfc4_u32, record, 1_u32]
    }));

    let sound_name: Ptr = Ptr::new(e.mem.alloc(8));
    e.register_double(0x0045_3a70, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x6200,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_7550, move |_, words| {
        assert_eq!(words.len(), 4);
        assert_eq!(words[0], 0x6200);
        assert_eq!(words[2], sound_name.addr());
        assert_eq!(words[3], 0x121);
        Ret {
            eax: 0x6300,
            ..Ret::default()
        }
    });
    e.register_double(0x00ad_8830, |_, words| {
        assert_eq!(words, &[0x6300, 0]);
        Ret::default()
    });
    e.register_double(0x0048_3710, |_, _| Ret::default());
    assert!(fn_00775380(
        &mut e,
        menu,
        text,
        0,
        Ptr::new(0),
        sound_name,
        f32::from_bits(0x7f80_0001),
        0,
    ));
    assert_eq!(e.mem.u32(record + 0x30c), 0x7fc0_0001);
}

/// `0x406D30` as the exe's (`_strcpy_s`, `0xEC65A6`): the text and its end copied when they
/// fit the size; else the buffer emptied and the call failed (the game's invalid-parameter
/// path then ends the process; counted in the cell returned).
fn strcpy_s_double(e: &mut Engine) -> std::rc::Rc<std::cell::Cell<u32>> {
    let failed = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = failed.clone();
    e.register_double(0x0040_6d30, move |e, w| {
        let (dst, size, src) = (w[0], w[1], w[2]);
        let mut i = 0;
        loop {
            if i == size {
                e.mem.set_u8(dst, 0);
                count.set(count.get() + 1);
                break;
            }
            let c = e.mem.u8(src + i);
            e.mem.set_u8(dst + i, c);
            if c == 0 {
                break;
            }
            i += 1;
        }
        Ret::default()
    });
    failed
}

/// What one run of `fn_00775380` built: the engine, the record's block (0x350 bytes, 0xEE
/// before the call), the text, icon and sound passed (0 for none) and the copies that failed.
struct QueuedMessage {
    e: Engine,
    block: u32,
    text: u32,
    icon: u32,
    sound: u32,
    failed: u32,
}

/// The default icon paths of kinds 0 to 3 (`00775658`'s table), each given a short text here.
const DEFAULT_MESSAGE_ICONS: [(u32, &[u8]); 4] = [
    (0x0102_08e0, b"D0\0"),
    (0x0103_a830, b"D1\0"),
    (0x0102_08a0, b"D2\0"),
    (0x0104_bfe8, b"D3\0"),
];

/// `fn_00775380` with a text of `letters` letters, `icon_text` (a path, or none: the default
/// of `kind`), `sound_text` (a name or none), `0x406D30` as `strcpy_s`, and the record block
/// filled with 0xEE before the call.
fn queue_message(
    letters: u32,
    icon_text: Option<&[u8]>,
    kind: u32,
    sound_text: Option<&[u8]>,
) -> QueuedMessage {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    for page in [0x0102_0000, 0x0103_a000, 0x0104_b000] {
        e.map(page, 0x1000);
    }
    for (at, path) in DEFAULT_MESSAGE_ICONS {
        e.mem.write(at, path);
    }
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0x90, 0x9000);
    e.mem.set_u32(menu.addr() + 0x8c, 0x9100);
    let text = e.mem.alloc(letters + 1);
    for i in 0..letters {
        e.mem.set_u8(text + i, b'a');
    }
    let mut put = |t: Option<&[u8]>| match t {
        Some(t) => {
            let at = e.mem.alloc(0x20);
            e.mem.write(at, t);
            at
        }
        None => 0,
    };
    let icon = put(icon_text);
    let sound = put(sound_text);
    let block = e.mem.alloc(0x350);
    for i in 0..0x350 {
        e.mem.set_u8(block + i, 0xee);
    }
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: block,
        ..Ret::default()
    });
    let failed = strcpy_s_double(&mut e);
    e.register_double(0x0082_56d0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0090_5820, |e, words| {
        e.mem.set_u32(words[0], e.mem.u32(words[1]));
        Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    for address in [
        0x00a0_1350,
        0x0045_3a70,
        0x00ad_7550,
        0x00ad_8830,
        0x0048_3710,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
    assert!(fn_00775380(
        &mut e,
        menu,
        Ptr::new(text),
        kind,
        Ptr::new(icon),
        Ptr::new(sound),
        2.5,
        0,
    ));
    QueuedMessage {
        e,
        block,
        text,
        icon,
        sound,
        failed: failed.get(),
    }
}

/// The corner message record `fn_00775380` builds: 0x310 bytes, the text copied with the size
/// 0x104 (0x103 letters fit; one more fails), the icon path at `+0x104`, the sound name at
/// `+0x208` (0x104 bytes each), the display time at `+0x30C`; the icon tile gets `+0x104`, and
/// nothing past the record is written.
#[test]
fn queue_corner_message_lays_out_its_record() {
    for (letters, kept, failed) in [(0x103, 0x103, 0), (0x104, 0, 1), (0x203, 0, 1)] {
        let q = queue_message(letters, Some(b"icons\\x.dds\0"), 0, Some(b"bell\0"));
        let (e, block) = (&q.e, q.block);
        assert_eq!(calls_of(e, 0x0040_1000), vec![vec![0x310]], "the size");
        assert_eq!(
            calls_of(e, 0x0040_6d30),
            vec![
                vec![block, 0x104, q.text],
                vec![block + 0x104, 0x104, q.icon],
                vec![block + 0x208, 0x104, q.sound]
            ]
        );
        assert_eq!(e.mem.cstr(block).len(), kept, "the text");
        assert_eq!(q.failed, failed, "strcpy_s failures");
        assert_eq!(e.mem.cstr(block + 0x104), b"icons\\x.dds");
        assert_eq!(e.mem.cstr(block + 0x208), b"bell");
        assert_eq!(e.mem.f32(block + 0x30c), 2.5);
        for i in 0x310..0x350 {
            assert_eq!(e.mem.u8(block + i), 0xee, "{i:#x} past the record");
        }
        assert!(calls_of(e, 0x00a0_1350).contains(&vec![0x9100, 0xfcc, block + 0x104, 1]));
    }
}

/// `fn_00775380` with no icon path copies the default icon of its kind (0 to 3: `0x775443`,
/// `0x775461`, `0x77547E`, `0x77549C`) to `+0x104`, and with no sound clears the sound name's
/// first byte (`0x7754D0`).
#[test]
fn queue_corner_message_default_icon_and_no_sound() {
    for (kind, (path, _)) in DEFAULT_MESSAGE_ICONS.iter().enumerate() {
        let q = queue_message(0x103, None, kind as u32, None);
        let (e, block) = (&q.e, q.block);
        assert_eq!(
            calls_of(e, 0x0040_6d30),
            vec![
                vec![block, 0x104, q.text],
                vec![block + 0x104, 0x104, *path]
            ],
            "kind {kind}"
        );
        assert_eq!(e.mem.cstr(block).len(), 0x103, "the text untouched");
        assert_eq!(e.mem.cstr(block + 0x104), format!("D{kind}").as_bytes());
        assert_eq!(e.mem.u8(block + 0x208), 0, "no sound");
        assert_eq!(e.mem.f32(block + 0x30c), 2.5);
    }
}

/// `HideMessage` with a shown record and a next one: the shown one goes, and the next one's
/// sound plays when it has a name (`+0x208`), its text (`+0`) and its icon path (`+0x104`) go to
/// their tiles, and its shown time starts.
#[test]
fn hide_message_shows_the_next_record() {
    for has_sound in [true, false] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        let menu = e.new_object::<HUDMainMenu>();
        e.mem.set_u32(0x011d_96c0, menu.addr());
        e.mem.set_u32(0x011d_ea3c, 0x5050);
        let shown = e.mem.alloc(0x310);
        let next = e.mem.alloc(0x310);
        e.mem.write(next + 0x104, b"icon\0");
        if has_sound {
            e.mem.write(next + 0x208, b"bell\0");
        }
        e.mem.set_u32(menu.addr() + 0x18c, shown);
        for (offset, tile) in [(0x90, 0x10), (0x8c, 0x11), (0x94, 0x12)] {
            e.mem.set_u32(menu.addr() + offset, tile);
        }
        e.register_double(0x0082_56d0, |e, words| Ret {
            eax: u32::from(e.mem.u32(words[0]) == 0),
            ..Ret::default()
        });
        e.register_double(0x0068_15c0, |_, words| Ret {
            eax: words[0],
            ..Ret::default()
        });
        e.register_double(0x00a0_11f0, |_, _| Ret::default());
        e.register_double(0x0040_8b20, |_, _| Ret::default());
        e.register_double(0x0090_5330, move |e, words| {
            e.mem.set_u32(words[0], next);
            Ret::default()
        });
        e.register_double(0x0082_5c00, |_, _| Ret {
            eax: 77,
            ..Ret::default()
        });
        for address in [0x0040_1030, 0x0093_3270, 0x0048_3710, 0x00a0_1350] {
            e.register_double(address, |_, _| Ret::default());
        }
        e.call_log = Some(vec![]);
        hud_main_menu_hide_message(&mut e, menu);
        assert_eq!(e.mem.u32(menu.addr() + 0x194), 77, "the shown time");
        let played: Vec<u32> = calls_of(&e, 0x0093_3270).iter().map(|w| w[2]).collect();
        let expected = if has_sound {
            vec![next + 0x208]
        } else {
            vec![]
        };
        assert_eq!(played, expected);
        assert_eq!(
            calls_of(&e, 0x00a0_1350),
            vec![
                vec![0x10, 0xfc4, next, 1],
                vec![0x11, 0xfcc, next + 0x104, 1]
            ]
        );
    }
}

#[test]
fn urgent_hud_message_ends_current_timer_before_insertion() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    let current = e.mem.alloc(0x310);
    let incoming = e.mem.alloc(0x310);
    let text: Ptr = Ptr::new(e.mem.alloc(8));
    e.mem.set_u32(menu.addr() + 0x18c, current);
    e.mem.set_u32(menu.addr() + 0x190, 0);
    e.mem.set_f32(current + 0x30c, 9.0);
    e.register_double(0x0040_1000, move |_, _| Ret {
        eax: incoming,
        ..Ret::default()
    });
    e.register_double(0x0040_6d30, |_, _| Ret::default());
    e.register_double(0x0082_56d0, |_, _| Ret::default());
    e.register_double(0x0072_6070, |e, words| Ret {
        eax: e.mem.u32(words[0] + 4),
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x0040_8b20, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x005a_e3d0, move |e, words| {
        assert_eq!(e.mem.f32(current + 0x30c), 0.0);
        assert_eq!(e.mem.u32(words[1]), incoming);
        Ret::default()
    });
    fn_00775380(&mut e, menu, text, 3, Ptr::new(0), Ptr::new(0), 4.0, 1);
    assert_eq!(e.mem.f32(current + 0x30c), 0.0);
    assert_eq!(e.mem.f32(incoming + 0x30c), 4.0);
}

#[test]
fn hide_subtitle_clears_text_only_outside_dialogue() {
    for dialogue_visible in [false, true] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x1000);
        let menu = e.new_object::<HUDMainMenu>();
        e.mem.set_u32(0x011d_96c0, menu.addr());
        e.mem.set_u32(menu.addr() + 0x98, 0x2345);
        e.mem.set_u32(menu.addr() + 0x1a8, 0x6789);
        e.register_double(0x0070_2680, move |_, _| Ret {
            eax: u32::from(dialogue_visible),
            ..Ret::default()
        });
        e.register_double(0x00a0_1350, |_, _| Ret::default());
        e.register_double(0x0070_0320, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        hud_main_menu_hide_subtitle(&mut e, menu);
        assert_eq!(e.mem.u32(menu.addr() + 0x1a8), 0);
        let calls = e.call_log.as_ref().unwrap();
        assert_eq!(
            calls.iter().any(|(address, _)| *address == 0x00a0_1350),
            !dialogue_visible
        );
        assert!(calls.iter().any(|(address, words)| {
            *address == 0x0070_0320 && words == &args![0x2345_u32, 0xfa3_u32, 0_u32]
        }));
    }
}

#[test]
fn hide_message_fades_tiles_after_last_record() {
    let mut e = Engine::new();
    e.map(0x0102_1000, 0x1000);
    e.map(0x011d_9000, 0x1000);
    e.mem.set_f32(0x0102_1f44, 0.35);
    e.mem.set_f32(0x011d_979c, 200.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let record = e.mem.alloc(0x310);
    e.mem.set_u32(menu.addr() + 0x18c, record);
    e.mem.set_u32(menu.addr() + 0x194, 99);
    for (offset, tile) in [(0x90, 0x10), (0x8c, 0x11), (0x94, 0x12)] {
        e.mem.set_u32(menu.addr() + offset, tile);
    }
    e.register_double(0x0082_56d0, |e, words| Ret {
        eax: u32::from(e.mem.u32(words[0]) == 0),
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x00a0_11f0, |_, _| Ret {
        eax: 0x7777,
        ..Ret::default()
    });
    e.register_double(0x0040_8b20, |_, _| Ret::default());
    e.register_double(0x0090_5330, |e, words| {
        assert_eq!(e.mem.u32(words[1]), e.mem.u32(words[0]));
        e.mem.set_u32(words[0], 0);
        Ret::default()
    });
    e.register_double(0x0040_1030, |_, _| Ret::default());
    e.register_double(0x00a0_7c60, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_hide_message(&mut e, menu);
    assert_eq!(e.mem.u32(menu.addr() + 0x194), 0);
    let fades: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x00a0_7c60)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(fades.len(), 3);
    assert_eq!(
        fades[0],
        args![0x10_u32, 0xfa9_u32, 200.0_f32, 0.0_f32, 0.35_f32, 0_u32].to_vec()
    );
}

#[test]
fn clear_messages_frees_records_then_clears_tiles_and_subtitle() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    let record = e.mem.alloc(0x310);
    e.mem.set_u32(menu.addr() + 0x18c, record);
    e.mem.set_u32(menu.addr() + 0x190, 0);
    e.mem.set_u32(menu.addr() + 0x1a8, 0x8000);
    for (offset, tile) in [(0x94, 0x11), (0x90, 0x12), (0x8c, 0x13), (0x98, 0x14)] {
        e.mem.set_u32(menu.addr() + offset, tile);
    }
    e.register_double(0x0082_56d0, |e, words| Ret {
        eax: u32::from(e.mem.u32(words[0]) == 0),
        ..Ret::default()
    });
    e.register_double(0x0068_15c0, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x0072_6070, |e, words| Ret {
        eax: e.mem.u32(words[0] + 4),
        ..Ret::default()
    });
    e.register_double(0x0040_1030, |_, _| Ret::default());
    e.register_double(0x0047_0470, |e, words| {
        e.mem.set_u32(words[0], 0);
        Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x0070_2680, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    fn_00775920(&mut e, menu);
    assert_eq!(e.mem.u32(menu.addr() + 0x1a8), 0);
    assert_eq!(e.mem.u32(menu.addr() + 0x18c), 0);
    let calls = e.call_log.as_ref().unwrap();
    let free_at = calls
        .iter()
        .position(|(address, words)| *address == 0x0040_1030 && words == &args![record])
        .unwrap();
    let clear_at = calls
        .iter()
        .position(|(address, _)| *address == 0x0047_0470)
        .unwrap();
    assert!(free_at < clear_at);
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x00a0_12d0)
            .count(),
        3
    );
}

#[test]
fn menu_mode_reloads_hud_after_subtitle_callback() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    let old_menu = e.new_object::<HUDMainMenu>();
    let current_menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, old_menu.addr());
    e.mem.set_u32(current_menu.addr() + 0x1c0, u32::MAX);
    e.mem.set_u32(current_menu.addr() + 0x144, 0x5050);
    e.mem.set_u32(current_menu.addr() + 0x114, 0x5114);
    e.register_double(0x0059_bb30, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x005a_03f0, |_, _| Ret::default());
    e.register_double(0x0077_5670, move |e, words| {
        assert_eq!(words, &[old_menu.addr()]);
        e.mem.set_u32(0x011d_96c0, current_menu.addr());
        Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, _| Ret {
        st0: 5.0,
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00ad_8ce0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_set_menu_mode(&mut e, 3);
    assert_eq!(e.mem.u32(current_menu.addr() + 0x1bc), 0x100);
    let calls = e.call_log.as_ref().unwrap();
    assert!(
        calls
            .iter()
            .any(|(addr, words)| *addr == 0x0070_0320
                && words == &args![0x5114_u32, 0xfa3_u32, 0_u32])
    );
    assert_eq!(
        calls
            .iter()
            .filter(|(addr, _)| *addr == 0x0070_0320)
            .count(),
        23
    );
}

#[test]
fn do_idle_stops_before_updating_when_player_has_no_process() {
    let mut e = Engine::new();
    e.map(0x011d_e000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    hud_main_menu_do_idle(&mut e, menu);
    assert!(e.call_log.as_ref().map_or(true, Vec::is_empty));

    e.mem.set_u32(0x011d_ea3c, 0x1234);
    e.register_double(0x008d_6f30, |_, words| {
        assert_eq!(words, &[0x1234]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_do_idle(&mut e, menu);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 1);
}

#[test]
fn do_idle_message_fades_reload_alpha_after_each_callback() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0102_1000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    for (offset, current_tile) in [(0x94, 0x4094), (0x8c, 0x408c), (0x90, 0x4090)] {
        e.mem.set_u32(menu.addr() + offset, current_tile);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f32(0x0102_1f44, 2.0);
    e.mem.set_f32(0x011d_979c, 1.0);
    e.register_double(0x005a_e380, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00a0_1230, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00a0_11b0, |_, _| Ret::default());
    e.register_double(0x00a0_7fc0, |_, _| Ret::default());
    e.register_double(0x00a0_7c60, |e, _| {
        let next = e.mem.f32(0x011d_979c) + 1.0;
        e.mem.set_f32(0x011d_979c, next);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    do_idle_messages(&mut e, menu);
    let fade_calls: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x00a0_7c60)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(fade_calls.len(), 3);
    for (index, (tile, words)) in [
        (0x4094, &fade_calls[0]),
        (0x408c, &fade_calls[1]),
        (0x4090, &fade_calls[2]),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            words,
            &args![tile, 0xfa9_u32, 0.0_f32, index as f32 + 1.0, 2.0_f32, 0_u32]
        );
    }
}
