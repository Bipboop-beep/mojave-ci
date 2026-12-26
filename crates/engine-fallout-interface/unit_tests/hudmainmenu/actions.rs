use super::*;

#[test]
fn set_info_teleport_name_formats_destination_before_destroying_string() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x6000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0xa8, 0x5000);
    e.register_double(0x0040_37b0, |_, _| Ret::default());
    e.register_double(0x0043_a2e0, |_, words| {
        assert_eq!(words[0], 0x7000);
        Ret::default()
    });
    e.register_double(0x0055_9450, |_, _| Ret {
        eax: 0x7100,
        ..Ret::default()
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, [0x011d_3738]);
        Ret {
            eax: 0x7200,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_6d00, |_, words| {
        assert_eq!(
            words[1..],
            [0x104, 0x0107_34e0, 0x011d_9c48, 0x7200, 0x7100]
        );
        Ret::default()
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words[0..2], [0x5000, 0xfc4]);
        assert_eq!(words[3], 1);
        Ret::default()
    });
    e.register_double(0x0040_37d0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    set_info_teleport_name(&mut e, 0x7000);
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .map(|(address, _)| *address)
            .collect::<Vec<_>>(),
        [
            0x0040_37b0,
            0x0043_a2e0,
            0x0055_9450,
            0x0040_3df0,
            0x0040_6d00,
            0x00a0_1350,
            0x0040_37d0
        ]
    );
}

#[test]
fn set_info_inventory_action_clears_mask_and_reloads_player_after_lock_callback() {
    let mut e = Engine::new();
    e.map(0x011c_a000, 0x1000);
    e.map(0x011d_2000, 0xd000);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f32(0x011d_9774, 0.5);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0x9c, 0x5000);
    e.register_double(0x0040_c0e0, |_, _| Ret::default());
    e.register_double(0x0040_48e0, |_, _| Ret::default());
    e.register_double(0x007a_f430, |_, _| Ret {
        eax: 0x7000,
        ..Ret::default()
    });
    e.register_double(0x00ec_43fb, |_, _| Ret::default());
    e.register_double(0x0040_3e20, |_, words| {
        assert_eq!(words, [0x011d_9774]);
        Ret {
            eax: 0x011d_9774,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1860, |_, _| Ret {
        eax: 0xfa9,
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x004b_71d0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0087_7720, |_, words| {
        assert_eq!(words.len(), 1);
        Ret::default()
    });
    e.register_double(0x0070_3be0, |_, words| {
        assert_eq!(words[1..], [5, 3]);
        Ret {
            eax: 9,
            ..Ret::default()
        }
    });
    e.register_double(0x0070_0320, |_, words| {
        assert_eq!(words, [0x5000, 0xfa9, 0x12]);
        Ret::default()
    });
    e.register_double(0x0040_37d0, |_, _| Ret::default());
    let mut mask = 3;
    set_info_inventory_action(
        &mut e,
        Ptr::new(0x6000),
        0,
        4,
        0x2b,
        false,
        0,
        true,
        &mut mask,
    );
    assert_eq!(mask, 0);

    e.mem.set_u32(0x011d_ea3c, 0x9000);
    e.register_double(0x0057_b460, |_, _| Ret::default());
    e.register_double(0x0047_b250, |_, _| Ret::default());
    e.register_double(0x0050_21a0, |e, words| {
        assert_eq!(words, [0x7000]);
        e.mem.set_u32(0x011d_ea3c, 0x9004);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0057_85e0, |_, words| {
        assert_eq!(words, [0x6000, 0x9004, 1]);
        Ret::default()
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, [0x011d_45a0]);
        Ret {
            eax: 0x7400,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_1350, |_, words| {
        assert_eq!(words, [0x5000, 0xfc4, 0x7400, 1]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    set_info_inventory_action(
        &mut e,
        Ptr::new(0x6000),
        0,
        8,
        0x1c,
        false,
        0x7000,
        false,
        &mut mask,
    );
    assert_eq!(mask, 2);
    let calls = e.call_log.take().unwrap();
    let locked = calls
        .iter()
        .position(|(address, _)| *address == 0x0050_21a0)
        .unwrap();
    let owner = calls
        .iter()
        .position(|(address, _)| *address == 0x0057_85e0)
        .unwrap();
    assert!(locked < owner);

    // 00777846 uses signed JGE, so a negative target type still indexes
    // the preceding table word through 32-bit wrapping arithmetic.
    e.mem.set_u32(0x011d_515c, 0x011d_38dc);
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, [0x011d_38dc]);
        Ret {
            eax: 0x7400,
            ..Ret::default()
        }
    });
    mask = 0;
    set_info_inventory_action(
        &mut e,
        Ptr::new(0x6000),
        0,
        u32::MAX,
        0x15,
        false,
        0,
        true,
        &mut mask,
    );
    assert_eq!(mask, 2);

    // 0077754f: MOV ECX,[0x011d517c] gives 00403df0 the Setting stored in table
    // slot 011d5160[7] for an actor 00566950 accepts, not the slot's address.
    e.mem.set_u32(0x011d_517c, 0x011d_3a00);
    e.register_double(0x0057_9690, |_, words| {
        assert_eq!(words, [0x6000]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0056_6950, |_, words| {
        assert_eq!(words, [0x6000]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_3df0, |_, words| {
        assert_eq!(words, [0x011d_3a00]);
        Ret {
            eax: 0x7400,
            ..Ret::default()
        }
    });
    mask = 0;
    set_info_inventory_action(
        &mut e,
        Ptr::new(0x6000),
        0,
        1,
        0x2a,
        true,
        0,
        true,
        &mut mask,
    );
    assert_eq!(mask, 2);
}

/// What one run of the action part of `SetInfoForRef` did: the settings whose text went to
/// the action tile (`00403df0`'s words, in order), the display mask, how many times the base
/// form was asked (`007af430`), and whether the opacity after the action text was read
/// (`00403e20`).
struct AshPileRun {
    settings: Vec<u32>,
    mask: u32,
    base_asks: usize,
    opacity_read: bool,
}

/// One run of `set_info_inventory_action` (the translation of `SetInfoForRef`, PC
/// 007773fe-00777c90, which holds `0x77765A`) for the reference `0x6000` whose base form is
/// `base`; the ash pile form is 0x1111, the goo pile form 0x2222; setting table word 1
/// (`0x11D5164`, target type 6) is 0x011d_3b00.
fn ash_pile_run(base: u32, target_type: u32, form_type: u32) -> AshPileRun {
    let mut e = Engine::new();
    e.map(0x011c_a000, 0x1000);
    e.map(0x011d_2000, 0xd000);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_u32(0x011c_a27c, 0x1111);
    e.mem.set_u32(0x011c_a280, 0x2222);
    e.mem.set_u32(0x011d_5164, 0x011d_3b00);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f32(0x011d_9774, 0.5);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0x9c, 0x5000);
    e.register_double(0x0040_c0e0, |_, _| Ret::default());
    e.register_double(0x0040_48e0, |_, _| Ret::default());
    e.mem.set_u32(0x011d_a000, base);
    e.register_double(0x007a_f430, |e, words| {
        assert_eq!(words, [0x6000], "the base of the reference");
        Ret {
            eax: e.mem.u32(0x011d_a000),
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_43fb, |_, _| Ret::default());
    e.register_double(0x0040_3df0, |_, words| Ret {
        eax: 0x7400 + words[0] - 0x011d_0000,
        ..Ret::default()
    });
    e.register_double(0x0040_3e20, |_, _| Ret {
        eax: 0x011d_9774,
        ..Ret::default()
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x00a0_1860, |_, _| Ret {
        eax: 0xfa9,
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.register_double(0x004b_71d0, |_, _| Ret::default());
    e.register_double(0x0087_7720, |_, _| Ret::default());
    e.register_double(0x0070_3be0, |_, _| Ret::default());
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x0040_37d0, |_, _| Ret::default());
    let mut mask = 0x10;
    e.call_log = Some(vec![]);
    set_info_inventory_action(
        &mut e,
        Ptr::new(0x6000),
        0,
        target_type,
        form_type,
        false,
        0,
        true,
        &mut mask,
    );
    let calls = e.call_log.take().unwrap();
    AshPileRun {
        settings: calls
            .iter()
            .filter(|(address, _)| *address == 0x0040_3df0)
            .map(|(_, words)| words[0])
            .collect(),
        mask,
        // The first ask is the action name's (`00ec43fb`'s base), before the compares.
        base_asks: calls
            .iter()
            .filter(|(address, _)| *address == 0x007a_f430)
            .count(),
        opacity_read: calls.iter().any(|(address, _)| *address == 0x0040_3e20),
    }
}

/// The ash and goo pile forms get the "Search" text (`0x11D38DC`) whatever the target type;
/// any other base goes on to the target type tests: type 6 has its own text, type 2 with a
/// creature (0x2B) is still "Search", type 4 with a creature clears the mask's low two bits.
#[test]
fn set_info_inventory_action_names_the_two_pile_forms() {
    const ASH: u32 = 0x011d_38dc;
    const TYPE_6: u32 = 0x011d_3b00;
    for (base, setting, asks) in [(0x1111, ASH, 2), (0x2222, ASH, 3), (0x3333, TYPE_6, 3)] {
        let run = ash_pile_run(base, 6, 0x15);
        assert_eq!(run.settings, [setting], "{base:#x}");
        assert_eq!(run.base_asks, asks, "{base:#x}");
        assert_eq!(run.mask, 0x12);
        assert!(run.opacity_read);
    }
    let run = ash_pile_run(0x3333, 2, 0x2b);
    assert_eq!(run.settings, [ASH]);
    let run = ash_pile_run(0x3333, 4, 0x2b);
    assert_eq!((run.settings, run.mask), (vec![], 0x10));
    let run = ash_pile_run(0x1111, 4, 0x2b);
    assert_eq!((run.settings, run.mask), (vec![ASH], 0x12));
}

#[test]
fn set_info_item_details_cover_water_and_unordered_numeric_values() {
    let mut e = Engine::new();
    e.map(0x011d_2000, 0xd000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_e2c0, 50.0);
    e.mem.set_u32(0x011d_9c34, 1);
    e.mem.set_u32(0x011d_9c30, 0x5300);
    let menu = e.new_object::<HUDMainMenu>();
    let next_menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    for offset in (0x9c_u32..=0xc4).step_by(4).chain([0x138, 0x13c]) {
        e.mem.set_u32(menu.addr() + offset, 0x5000 + offset);
        e.mem.set_u32(next_menu.addr() + offset, 0x6000 + offset);
    }
    let reference = e.mem.alloc(0x20);
    let form = e.mem.alloc(0x20);
    let mut reference_slots = [0_u32; 0x8a];
    reference_slots[0x224 / 4] = 0x0300_1224;
    e.put_vtable(0x0300_1000, &reference_slots);
    e.mem.set_u32(reference, 0x0300_1000);
    let mut form_slots = [0_u32; 0x51];
    form_slots[0x140 / 4] = 0x0300_2140;
    e.put_vtable(0x0300_2000, &form_slots);
    e.mem.set_u32(form, 0x0300_2000);
    e.register_double(0x0300_1224, |_, _| Ret::default());
    e.register_double(0x007a_f430, move |_, _| Ret {
        eax: form,
        ..Ret::default()
    });
    e.register_double(0x004b_c550, |_, _| Ret {
        eax: 0x8abc,
        ..Ret::default()
    });
    e.register_double(0x004b_c650, |e, words| {
        assert_eq!(words[1], 0x8abc);
        e.mem.set_u32(words[0], 0x8000);
        Ret::default()
    });
    e.register_double(0x004b_c5f0, |_, _| Ret::default());
    e.register_double(0x005d_43c0, |_, _| Ret {
        eax: 0x8100,
        ..Ret::default()
    });
    e.register_double(0x005a_e3d0, |_, _| Ret::default());
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x15,
        ..Ret::default()
    });
    e.register_double(0x0300_2140, |_, _| Ret {
        eax: 0x8200,
        ..Ret::default()
    });
    e.register_double(0x0077_8950, |_, _| Ret {
        eax: 7,
        ..Ret::default()
    });
    e.register_double(0x0077_8970, |_, _| Ret {
        eax: 9,
        ..Ret::default()
    });
    e.register_double(0x0077_8a90, |_, words| {
        assert_eq!(words, [9, 0x23, 0x24]);
        Ret::default()
    });
    e.register_double(0x0077_8990, |_, words| {
        assert_eq!(words, [7, 0x25, 0x26]);
        Ret::default()
    });
    e.register_double(0x0057_9690, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.register_double(0x00a0_7530, |_, words| {
        assert_eq!(words, [0x5300, 8]);
        Ret::default()
    });
    e.register_double(0x00a0_11b0, move |e, words| {
        if words[1] == 0x100c {
            assert_eq!(words[0], 0x5000 + 0xa8);
            e.mem.set_u32(0x011d_96c0, next_menu.addr());
        } else if words[1] == 0xfba || words[1] == 0xfb9 {
            assert_eq!(words[0], 0x6000 + 0xa8);
        }
        Ret {
            st0: 20.0,
            ..Ret::default()
        }
    });
    e.register_double(0x00ec_62c0, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(0x00a0_11f0, |_, words| {
        assert_eq!(words, [0x6000 + 0xa8, 0xfc4]);
        Ret {
            eax: 0x8300,
            ..Ret::default()
        }
    });
    e.register_double(0x005b_d5b0, |_, _| Ret {
        eax: 0x8400,
        ..Ret::default()
    });
    e.register_double(0x00a1_b020, |e, words| {
        e.mem.set_f32(words[1] + 4, 5.0);
        Ret::default()
    });
    e.register_double(0x00a0_1860, |_, _| Ret {
        eax: 0xf00,
        ..Ret::default()
    });
    e.register_double(0x00a0_12d0, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    assert!(set_info_item_details(
        &mut e,
        Ptr::new(reference),
        false,
        false,
        4
    ));
    let calls = e.call_log.take().unwrap();
    let health = calls
        .iter()
        .position(|(address, _)| *address == 0x0077_8a90)
        .unwrap();
    let radiation = calls
        .iter()
        .position(|(address, _)| *address == 0x0077_8990)
        .unwrap();
    assert!(health < radiation);
    assert!(calls.iter().any(|(address, words)| *address == 0x0070_0320
        && words == &args![0x6000_u32 + 0xc4_u32, 0xfa3_u32, 1_u32]));
    assert_eq!(calls.last().unwrap().0, 0x004b_c5f0);
    let temporary = calls
        .iter()
        .find(|(address, _)| *address == 0x004b_c550)
        .unwrap()
        .1[0];
    let first_destructor = calls
        .iter()
        .find(|(address, _)| *address == 0x004b_c5f0)
        .unwrap();
    assert_eq!(
        first_destructor.1.as_slice(),
        args![temporary].to_vec().as_slice()
    );

    // FCOMP followed by TEST AH,0x41 selects the zero-format for NaN as
    // well as for nonpositive values; both item value and weight do this.
    e.register_double(0x0040_1170, |_, _| Ret {
        eax: 0x29,
        ..Ret::default()
    });
    e.register_double(0x004b_d400, |_, _| Ret {
        st0: f64::NAN,
        ..Ret::default()
    });
    e.register_double(0x0044_ddc0, move |_, _| Ret {
        eax: form,
        ..Ret::default()
    });
    e.register_double(0x004d_1360, |_, _| Ret::default());
    e.register_double(0x0048_ebc0, |_, _| Ret {
        st0: f64::NAN,
        ..Ret::default()
    });
    e.register_double(0x0040_6d30, |_, words| {
        assert!(words[0] == 0x011d_9c40 || words[0] == 0x011d_9c38);
        assert_eq!(words[1..], [8, 0x0104_7008]);
        Ret::default()
    });
    e.register_double(0x0040_3df0, |_, _| Ret {
        eax: 0x8500,
        ..Ret::default()
    });
    e.register_double(0x00a0_1350, |_, _| Ret::default());
    e.register_double(0x00a0_11b0, |_, _| Ret {
        st0: 20.0,
        ..Ret::default()
    });
    e.call_log = Some(vec![]);
    assert!(set_info_item_details(
        &mut e,
        Ptr::new(reference),
        false,
        false,
        4
    ));
    let calls = e.call_log.take().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|(address, _)| *address == 0x0040_6d30)
            .count(),
        2
    );
    assert!(!calls.iter().any(|(address, _)| *address == 0x0040_6d00));
}
