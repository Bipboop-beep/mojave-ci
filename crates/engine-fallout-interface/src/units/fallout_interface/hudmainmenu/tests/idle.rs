use super::*;

/// The sneak test in `DoIdle`'s fades (`0x770B0E`, `0x4997B0` with the player) decides whether
/// the sneak meter is updated (`0x7732D0`, whose first call is `0x953C50`).
#[test]
fn do_idle_fades_update_the_sneak_meter_while_sneaking() {
    for sneaking in [0, 1] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        let menu = e.new_object::<HUDMainMenu>();
        e.mem.set_u32(0x011d_96c0, menu.addr());
        e.mem.set_u32(0x011d_ea3c, 0x5050);
        // No fade to run: every alpha below the floor, no fade finished.
        e.register_double(0x00a0_11b0, |_, _| Ret {
            st0: -1.0,
            ..Ret::default()
        });
        e.register_double(0x00a0_7fc0, |_, _| Ret::default());
        // The text tile does not hold its trait: no subtitle fade.
        e.register_double(0x00a0_1860, |_, _| Ret::default());
        e.register_double(0x00a0_1230, |_, _| Ret::default());
        e.register_double(0x0095_3c50, |_, _| Ret::default());
        e.register_double(0x0049_97b0, move |_, _| Ret {
            eax: sneaking,
            ..Ret::default()
        });
        e.call_log = Some(vec![]);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            do_idle_fades(&mut e);
        }));
        assert_eq!(calls_of(&e, 0x0049_97b0), vec![vec![0x5050]]);
        assert_eq!(calls_of(&e, 0x0095_3c50).len() as u32, sneaking);
    }
}

#[test]
fn do_idle_runs_immediate_updates_then_respects_200_ms_cadence() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_ea3c, 0x5050);
    e.mem.set_u32(menu.addr() + 0x40, 0x4040);
    e.mem.set_u32(menu.addr() + 0x34, 1);
    e.mem.set_u32(menu.addr() + 0x38, 2);
    e.mem.set_u32(menu.addr() + 0x3c, 3);
    e.register_double(0x008d_6f30, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0045_7fe0, |_, _| Ret::default());
    e.register_double(0x00aa_4ee0, |_, _| Ret::default());
    e.register_double(0x0077_9070, |_, words| {
        assert_eq!(words, &[0x4040, 1, 2, 3]);
        Ret::default()
    });
    e.register_double(0x0077_da60, |_, _| Ret::default());
    e.register_double(0x008d_8520, |_, _| Ret::default());
    e.register_double(0x0077_e750, |_, _| Ret::default());
    e.register_double(0x00a0_11b0, |_, _| Ret::default());
    e.register_double(0x0082_5c00, |_, _| Ret {
        eax: 100,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    hud_main_menu_do_idle(&mut e, menu);
    assert_eq!(e.mem.u32(0x011d_97c8) & 1, 1);
    assert_eq!(e.mem.u32(0x011d_97c4), 100);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0082_5c00)
            .count(),
        2
    );
    assert!(!calls.iter().any(|(address, _)| *address == 0x0071_5da0));
    // The exe's order: the bars, then 0077da60 with the HUD, then 0077e750.
    let order: Vec<&(u32, Vec<u32>)> = calls
        .iter()
        .filter(|(address, _)| [0x0077_9070, 0x0077_da60, 0x0077_e750].contains(address))
        .collect();
    assert_eq!(
        order
            .iter()
            .map(|(address, _)| *address)
            .collect::<Vec<u32>>(),
        [0x0077_9070, 0x0077_da60, 0x0077_e750]
    );
    assert_eq!(order[1].1, vec![menu.addr()]);
}

/// A HUD with the globals the message timing reads, its timer answering `now`.
fn timing_world(now: u32) -> (Engine, Ptr<HUDMainMenu>) {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_7b70, 1000.0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.register_double(0x0082_5c00, move |_, _| Ret {
        eax: now,
        ..Ret::default()
    });
    (e, menu)
}

/// 771277..771283: FMUL double, then the compare with the elapsed time. 1.1f * 1000 is
/// 1100.0000238 at 53 bits, not yet up at 1100 ms; exactly 1100 at 24 bits, up.
#[test]
fn do_idle_quests_compares_the_message_time_at_the_precision_of_the_running_thread() {
    assert!(f64::from(1.1f32) * 1000.0 > 1100.0);
    assert_eq!(1.1f32 * 1000.0f32, 1100.0);
    let left = |word: u16| {
        let (mut e, menu) = timing_world(1100);
        e.mem.set_u32(menu.addr() + 0x248, 1);
        e.mem.set_u32(menu.addr() + 0x1a8, 1);
        let message = e.mem.alloc(0x110);
        e.mem.set_f32(message + 0x108, 1.1);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, message);
        let count = std::rc::Rc::new(std::cell::Cell::new(1_u32));
        let left = count.clone();
        e.register_double(0x0044_ddc0, move |_, _| Ret {
            eax: left.get(),
            ..Ret::default()
        });
        e.register_double(0x0076_b610, |_, _| Ret::default());
        e.register_double(0x0087_7a30, move |_, _| Ret {
            eax: slot,
            ..Ret::default()
        });
        e.register_double(0x0040_1030, |_, _| Ret::default());
        let left = count.clone();
        e.register_double(0x006b_f8f0, move |_, _| {
            left.set(0);
            Ret::default()
        });
        crate::x87::set_control_word(word);
        do_idle_quests(&mut e, menu);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        count.get()
    };
    assert_eq!(left(0x007f), 0);
    assert_eq!(left(crate::x87::DEFAULT_CONTROL_WORD), 1);
}

/// 7714d7..7714e3: as above, for the message on screen.
#[test]
fn do_idle_messages_compares_the_display_time_at_the_precision_of_the_running_thread() {
    let ended = |word: u16| {
        let (mut e, menu) = timing_world(1101);
        e.mem.set_u32(menu.addr() + 0x194, 1);
        let message = e.mem.alloc(0x310);
        e.mem.set_f32(message + 0x30c, 1.1);
        let first = e.mem.alloc(4);
        e.mem.set_u32(first, message);
        e.register_double(0x005a_e380, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register_double(0x00a0_1230, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register_double(0x00a0_11b0, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.register_double(0x00a0_7fc0, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register_double(0x0068_15c0, move |_, _| Ret {
            eax: first,
            ..Ret::default()
        });
        e.register_double(0x0077_56e0, |_, _| Ret::default());
        e.call_log = Some(vec![]);
        crate::x87::set_control_word(word);
        do_idle_messages(&mut e, menu);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x0077_56e0)
            .count()
    };
    assert_eq!(ended(0x007f), 1);
    assert_eq!(ended(crate::x87::DEFAULT_CONTROL_WORD), 0);
}

/// 770d0b..770d31: FMUL double, then FISTP chops: 0.7f gives 700 at 24 bits, 699 at 53.
#[test]
fn target_timeout_rounds_at_the_precision_of_the_running_thread() {
    assert_eq!((0.7f32 * 1000.0f32) as u32, 700);
    assert_eq!((f64::from(0.7f32) * 1000.0) as u32, 699);
    let timeout = |word: u16| {
        let (mut e, _) = timing_world(0);
        let setting = e.mem.alloc(4);
        e.mem.set_f32(setting, 0.7);
        e.register_double(0x0040_3e20, move |_, words| {
            assert_eq!(words, &[0x011c_f87c]);
            Ret {
                eax: setting,
                ..Ret::default()
            }
        });
        crate::x87::set_control_word(word);
        let timeout = target_timeout_ms(&mut e);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        timeout
    };
    assert_eq!(timeout(0x007f), 700);
    assert_eq!(timeout(crate::x87::DEFAULT_CONTROL_WORD), 699);
}

/// 0077db85..0077db8d, 0077e1d1..0077e1d9, 0077e394..0077e39c: FMUL double, then the compare
/// with the elapsed time. 0.7f * 1000 is below 700 at 53 bits, so 700 ms have passed it; it
/// is exactly 700 at 24 bits, and has not been passed.
#[test]
fn hotkey_timeout_compares_at_the_precision_of_the_running_thread() {
    assert!(f64::from(0.7f32) * 1000.0 < 700.0);
    assert_eq!(0.7f32 * 1000.0f32, 700.0);
    let elapsed = |word: u16| {
        let (mut e, _) = timing_world(700);
        let setting = e.mem.alloc(4);
        e.mem.set_f32(setting, 0.7);
        e.register_double(0x0040_3e20, move |_, words| {
            assert_eq!(words, &[0x011d_2d84]);
            Ret {
                eax: setting,
                ..Ret::default()
            }
        });
        crate::x87::set_control_word(word);
        let elapsed = hotkey_timeout_elapsed(&mut e, 0x011d_2d84);
        crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
        elapsed
    };
    assert!(!elapsed(0x007f));
    assert!(elapsed(crate::x87::DEFAULT_CONTROL_WORD));
}
