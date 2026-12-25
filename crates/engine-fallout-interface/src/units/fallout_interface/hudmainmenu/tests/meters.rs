use super::*;

#[test]
fn meter_nan_uses_zero_and_preserves_st0_precision() {
    let (mut e, target) = meter_engine();
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match words[1] {
            0x101 => 15.999_999_8,
            0x102 => 4.0,
            _ => 30.0,
        },
        ..Ret::default()
    });
    hud_main_menu_update_meter(&mut e, target, f32::NAN, 0, 0, 0);
    let changes: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(
        changes,
        vec![
            args![target, 0xfb1_u32, 0_u32].to_vec(),
            args![target, 0xfa1_u32, 30_u32].to_vec()
        ]
    );
    let conversions: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x00ec_62c0)
        .map(|(_, words)| f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32)))
        .collect();
    assert_eq!(conversions[0], 15.999_999_8);
}

#[test]
fn meter_reloads_zero_after_image_callback() {
    let (mut e, target) = meter_engine();
    e.register_double(0x00a0_11b0, |e, words| {
        if words[1] == 0x102 {
            e.mem.set_f64(0x0101_2060, 1.0);
        }
        Ret {
            st0: match words[1] {
                0x101 => 16.0,
                0x102 => 4.0,
                _ => 30.0,
            },
            ..Ret::default()
        }
    });
    hud_main_menu_update_meter(&mut e, target, 0.99, 0, 0, 0);
    let changes: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(changes[0], args![target, 0xfb1_u32, 0_u32].to_vec());
}

fn meter_pair_engine() -> (Engine, Ptr, Ptr, u32) {
    let (mut e, first) = meter_engine();
    let second: Ptr = Ptr::new(e.mem.alloc(0x20));
    let child = e.mem.alloc(0x20);
    let child_storage = e.mem.alloc(4);
    e.mem.set_u32(child_storage, child);
    e.map(0x0102_3000, 0x1000);
    e.mem.set_f32(0x0102_3cd8, 255.0);
    e.mem.set_u32(0x011d_9c2c, 15);
    e.mem.set_u32(0x011d_9c28, 0x101);
    e.mem.set_u32(0x011d_9c24, 0x102);
    e.mem.set_u32(0x011d_9c20, 0x103);
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match words[1] {
            0x101 => 20.0,
            0x102 => 4.0,
            0x103 => 100.0,
            _ => panic!("unexpected trait"),
        },
        ..Ret::default()
    });
    e.register_double(0x004a_8f20, |_, words| Ret {
        eax: (words[0] as i32).min(words[1] as i32) as u32,
        ..Ret::default()
    });
    e.register_double(0x0073_ac90, move |_, words| {
        assert_eq!(words, &[second.addr() + 4]);
        Ret {
            eax: child_storage,
            ..Ret::default()
        }
    });
    e.register_double(0x00a0_7ed0, |_, _| Ret::default());
    e.register_double(0x00a0_7c60, |_, _| Ret::default());
    (e, first, second, child)
}

#[test]
fn meter_pair_positions_both_tiles_and_center_child() {
    for (anchor, expected) in [
        (0, vec![(0xfb1, 8), (0xfa1, 100), (0xfb1, 12), (0xfa1, 108)]),
        (1, vec![(0xfb1, 8), (0xfa1, 92), (0xfb1, 4), (0xfa1, 88)]),
        (2, vec![(0xfb1, 8), (0xfa1, 96), (0xfb1, 4), (0xfa1, 92)]),
    ] {
        let (mut e, first, second, child) = meter_pair_engine();
        hud_main_menu_update_meter_ov2(&mut e, first, second, 0.4, 0.6, anchor, 0);
        let writes: Vec<_> = e
            .call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x0070_0320)
            .map(|(_, words)| (words[0], words[1], words[2]))
            .collect();
        let mut expected_writes = Vec::new();
        if anchor == 2 {
            expected_writes.extend([(child, 0xfb1, 4), (child, 0xfa1, 104)]);
        }
        expected_writes.extend(expected.into_iter().enumerate().map(
            |(index, (trait_id, value))| {
                (
                    if index < 2 {
                        first.addr()
                    } else {
                        second.addr()
                    },
                    trait_id,
                    value,
                )
            },
        ));
        assert_eq!(writes, expected_writes, "anchor {anchor}");
        let fades: Vec<_> = e
            .call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(address, _)| *address == 0x00a0_7c60)
            .map(|(_, words)| words.clone())
            .collect();
        let targets = if anchor == 2 {
            vec![child, second.addr()]
        } else {
            vec![second.addr()]
        };
        assert_eq!(
            fades,
            targets
                .into_iter()
                .map(|target| args![target, 0xfa9_u32, 0.0_f32, 255.0_f32, 1.0_f32, 1_u32].to_vec())
                .collect::<Vec<_>>()
        );
    }
}

/// `00ec62c0` (`_ftol2_sse`) truncates toward zero.
fn truncating_ftol(e: &mut Engine) {
    e.register_double(0x00ec_62c0, |_, words| {
        let bits = u64::from(words[0]) | (u64::from(words[1]) << 32);
        Ret {
            eax: f64::from_bits(bits).trunc() as i32 as u32,
            ..Ret::default()
        }
    });
}

fn trait_writes(e: &Engine) -> Vec<(u32, u32, u32)> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| (words[0], words[1], words[2]))
        .collect()
}

/// 007748b0: width 100, fraction 0.7f, image 10 under control word
/// 0x007F: FMUL float rounds 69.99999881 to 70.0 at 24 bits (00774a5c), so FIDIV and
/// `00ec62c0` give 7 images, 70 wide (in f64 it would be 6, 60 wide).
#[test]
fn meter_rounds_the_product_and_quotient_to_the_thread_precision() {
    let (mut e, target) = meter_engine();
    truncating_ftol(&mut e);
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match words[1] {
            0x101 => 100.0,
            0x102 => 10.0,
            _ => 0.0,
        },
        ..Ret::default()
    });
    crate::x87::set_control_word(0x007f);
    hud_main_menu_update_meter(&mut e, target, 0.7, 0, 0, 0);
    crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
    assert_eq!(trait_writes(&e)[0], (target.addr(), 0xfb1, 70));
}

/// 00774b00: the same rounding for both widths (00774d3b..00774d56, 00774dc8..00774dce).
#[test]
fn meter_pair_rounds_both_widths_to_the_thread_precision() {
    let (mut e, first, second, _) = meter_pair_engine();
    truncating_ftol(&mut e);
    e.register_double(0x00a0_11b0, |_, words| Ret {
        st0: match words[1] {
            0x101 => 100.0,
            0x102 => 10.0,
            _ => 0.0,
        },
        ..Ret::default()
    });
    crate::x87::set_control_word(0x007f);
    hud_main_menu_update_meter_ov2(&mut e, first, second, 0.7, 0.7, 0, 0);
    crate::x87::set_control_word(crate::x87::DEFAULT_CONTROL_WORD);
    assert_eq!(
        trait_writes(&e),
        vec![
            (first.addr(), 0xfb1, 70),
            (first.addr(), 0xfa1, 0),
            (second.addr(), 0xfb1, 70),
            (second.addr(), 0xfa1, 70),
        ]
    );
}

#[test]
fn meter_pair_initializes_traits_before_null_guard_and_keeps_minimum() {
    let (mut e, first, second, _) = meter_pair_engine();
    e.mem.set_u32(0x011d_9c2c, 0);
    e.register_double(0x00a0_0940, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    hud_main_menu_update_meter_ov2(&mut e, Ptr::new(0), second, 0.0, 0.1, 0, 2);
    let initializers: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x00a0_0940)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(
        initializers,
        vec![
            args![0x0107_3424_u32, u32::MAX].to_vec(),
            args![0x0107_3418_u32, u32::MAX].to_vec(),
            args![0x0107_3430_u32, u32::MAX].to_vec(),
            args![0x0107_34b8_u32, u32::MAX].to_vec(),
        ]
    );
    assert_eq!(e.mem.u32(0x011d_9c2c), 15);

    e.mem.set_u32(0x011d_9c28, 0x101);
    e.mem.set_u32(0x011d_9c24, 0x102);
    e.mem.set_u32(0x011d_9c20, 0x103);
    e.call_log = Some(vec![]);
    hud_main_menu_update_meter_ov2(&mut e, first, second, 0.0, 0.1, 0, 2);
    let writes: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == 0x0070_0320)
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(writes[2], args![second, 0xfb1_u32, 8_u32].to_vec());
}

#[test]
fn shift_ammo_tiles_reads_current_hud_and_sets_each_target() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    let offsets = [0x50_u32, 0x54, 0x4c, 0x180];
    for (index, offset) in offsets.into_iter().enumerate() {
        e.mem.set_u32(hud.addr() + offset, 0x5000 + index as u32);
    }
    e.register_double(0x00a0_11b0, |_, words| {
        assert_eq!(words[1], 0xfa1);
        Ret {
            st0: (words[0] - 0x5000 + 1) as f64 * 10.0,
            ..Ret::default()
        }
    });
    let writes = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let captured = writes.clone();
    e.register_double(0x00a0_12d0, move |_, words| {
        captured.borrow_mut().push(words.to_vec());
        Ret::default()
    });

    fn_0077f890(&mut e, hud, -50);
    assert_eq!(
        &*writes.borrow(),
        &[
            vec![0x5000, 0xfa1, (-40.0_f32).to_bits(), 1],
            vec![0x5001, 0xfa1, (-30.0_f32).to_bits(), 1],
            vec![0x5002, 0xfa1, (-20.0_f32).to_bits(), 1],
            vec![0x5003, 0xfa1, (-10.0_f32).to_bits(), 1],
        ]
    );
}
