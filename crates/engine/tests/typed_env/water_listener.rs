//! Differential tests for the native TESWaterListener contact and buoyancy paths.
use super::*;
use env::water_listener;

/// Typed callees are kept by address in these focused comparisons. Each function has its own
/// test, so a callee can be replaced without hiding the function under test.
const BY_ADDRESS: &[u32] = &[
    0x0040_3e20,
    0x0056_0d30,
    0x0062_b4e0,
    0x007a_f430,
    0x00ec_43fb,
    0x0040_8d60,
    0x0045_2440,
    0x008c_7aa0,
    0x0070_ec90,
    0x0045_37b0,
    0x0087_b760,
    0x0087_b4a0,
    0x0087_b4f0,
    0x004e_5c80,
    0x0043_b4f0,
    0x0043_b4d0,
    0x004b_5400,
    0x0068_15c0,
    0x0056_0d50,
    0x0040_8820,
    0x005f_36f0,
    0x0045_72e0,
    0x0062_eb50,
    0x0087_b700,
    0x0041_a250,
    0x00ad_8ce0,
    0x0045_3a70,
    0x00ad_7550,
    0x0041_8900,
    0x0048_3710,
    0x00ad_8830,
    0x008d_6f30,
    0x0054_7770,
    0x0058_0060,
    0x004a_4240,
    0x0040_3df0,
    0x0068_9210,
    0x0062_f2f0,
    0x0052_4c90,
    0x0045_bb80,
    0x0054_71e0,
    0x0062_f310,
    0x004a_3e90,
    0x004a_3e00,
    0x0043_8af0,
    0x004a_4460,
    0x0055_9450,
    0x0062_0b80,
    0x0062_ff10,
    0x0063_0170,
    0x0043_b560,
    0x0045_87d0,
    0x0057_b200,
    0x0057_b240,
    0x0072_6070,
    0x0082_5c00,
    0x0044_ddc0,
    0x006a_7ad0,
    0x004b_59f0,
    0x0057_c850,
    0x0084_e3a0,
    0x0057_b0d0,
    0x0061_f6c0,
    0x0062_f8f0,
    0x0057_5c90,
    0x0062_f8e0,
    0x0062_0340,
    0x0062_0300,
    0x005d_43c0,
    0x0042_f180,
    0x0044_0d80,
    0x0068_38b0,
    0x006f_a820,
    0x0062_fc70,
    0x0063_17a0,
    0x007b_52d0,
    0x0040_1000,
    0x00ec_61c0,
    0x0047_00d0,
    0x0062_e500,
    0x0062_e970,
    0x0042_f1d0,
    0x004b_9ba0,
    0x006b_7f20,
    0x004b_5a80,
    0x004a_3c90,
    0x0045_8a10,
    0x0063_0100,
    0x0045_86d0,
    0x0056_31e0,
    0x00c9_bff0,
    0x0056_09f0,
    0x00c9_d600,
    0x0045_8620,
    0x0040_6d90,
    0x0063_0120,
    0x0045_8700,
    0x0043_7c10,
    0x0051_7670,
    0x00c8_cce0,
    0x0084_d310,
    0x0063_0aa0,
    0x0046_0140,
    0x0056_0dc0,
    0x0062_b310,
    0x0040_8840,
    0x005d_bf20,
    0x0063_0ae0,
    0x00c9_c380,
    0x00c8_d390,
    0x0055_32a0,
    0x0063_1070,
    0x0062_40d0,
    0x0063_0bb0,
    0x0063_10c0,
    0x0055_3f70,
    0x0063_1140,
    0x0063_1100,
    0x0063_0b40,
    0x0062_7920,
    0x0056_16d0,
    0x0056_0e50,
    0x0056_1800,
    0x004b_4ec0,
    0x004b_4ea0,
    0x0063_1370,
    0x0062_8f30,
    0x004a_3f10,
    0x0062_b0a0,
    0x0056_1240,
    0x009d_9f40,
    0x0087_eaa0,
    0x00c9_c1d0,
    0x00ec_ae30,
];

const SCRATCH: u32 = 0x0300_0000;
const VTABLE: u32 = SCRATCH + 0x1000;
const SLOT_38: u32 = 0x0700_0038;
const SLOT_40: u32 = 0x0700_0040;
const SLOT_58: u32 = 0x0700_0058;
const SLOT_5C: u32 = 0x0700_005c;
const SLOT_D8: u32 = 0x0700_00d8;
const SLOT_F8: u32 = 0x0700_00f8;
const SLOT_140: u32 = 0x0700_0140;
const SLOT_1D0: u32 = 0x0700_01d0;
const SLOT_1F4: u32 = 0x0700_01f4;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn install_defaults(e: &mut Engine, entry: u32) {
    for &address in BY_ADDRESS {
        if address != entry {
            e.register_double(address, |_, _| Ret::default());
        }
    }
}

fn base(e: &mut Engine, entry: u32) {
    e.map(DATA, DATA_SIZE);
    e.map(SCRATCH, 0x2000);
    for (address, value) in [
        (0x0101_2060, 0.0),
        (0x0101_e788, 0.001),
        (0x0102_41b0, f64::from(f32::MIN)),
        (0x0102_90b0, 0.25),
        (0x0101_9de8, f64::from(0.85f32)),
        (0x0101_6ff0, 1.5),
        (0x0101_ffa0, f64::from(0.1f32)),
        (0x0101_a6b0, -1.0),
    ] {
        e.set_global(address, value);
    }
    for (address, value) in [
        (0x0101_3ea4, 0.01f32),
        (0x0101_5f5c, f32::MIN),
        (0x0101_2054, -1.0f32),
        (0x0119_af38, 2.0f32),
        (0x0119_af3c, -0.3f32),
        (0x0119_af40, 0.5f32),
        (0x0119_af44, 0.3f32),
        (0x0119_af48, 0.75f32),
        (0x0119_af4c, 1.2f32),
        (0x011c_c5e0, 0.0f32),
        (0x011c_c5e4, 0.0f32),
    ] {
        e.set_global(address, value);
    }
    let mut slots = vec![0u32; 0x80];
    for slot in [
        SLOT_38, SLOT_40, SLOT_58, SLOT_5C, SLOT_D8, SLOT_F8, SLOT_140, SLOT_1D0, SLOT_1F4,
    ] {
        slots[((slot & 0xfff) / 4) as usize] = slot;
        e.register_double(slot, |_, _| Ret::default());
    }
    e.put_vtable(VTABLE, &slots);
    install_defaults(e, entry);
    // The original fixtures use the setting address itself as the value address.
    e.register_double(0x0040_3e20, |_, a| ret(a[0]));
    e.register_double(0x0040_3df0, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x0068_15c0, |_, a| ret(a[0]));
    e.register_double(0x0056_0d30, |_, a| ret(a[0] + 4 * a[1]));
}

fn setting(e: &mut Engine, address: u32, value: f32) {
    e.set_global(address, value);
}

fn listener(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x40);
    e.mem.set_f32(this + 0x1c, 1.0);
    this
}

fn vtable_object(e: &mut Engine, size: u32) -> u32 {
    let address = e.mem.alloc(size);
    e.mem.set_u32(address, VTABLE);
    address
}

#[test]
fn first_words_compare() {
    Diff::new(entry!(0x0063_1820, water_listener::first_words_differ(Ptr, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let a = e.mem.alloc(4);
            let b = e.mem.alloc(4);
            e.mem.set_u32(a, 3);
            e.mem.set_u32(b, if c.word(0) == 0 { 3 } else { 4 });
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn splash_waits_for_timer_and_plays_when_surface_allows() {
    Diff::new(entry!(
        0x0062_e970,
        water_listener::splash_enter_water(Ptr, u32, f32)
    ))
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let path = c.word(0);
        base(e, 0x0062_e970);
        let this = listener(e);
        e.mem
            .set_f32(this + 0x1c, if path == 0 { 1.0 } else { 0.0 });
        let object = if path == 4 { 0 } else { 0x500 };
        e.register_double(0x0043_b4f0, |_, _| ret(0x10));
        e.register_double(0x0043_b4d0, move |_, _| ret(if path == 3 { 8 } else { 3 }));
        e.register_double(0x004b_5400, |_, _| st0(2.0));
        e.register_double(0x0056_0d50, |e, a| {
            e.mem.set_f32(a[1] + 8, -3.0);
            Ret::default()
        });
        e.register_double(0x0040_8820, |_, a| {
            assert_eq!(a, &[(-3.0f32).to_bits()]);
            st0(3.0)
        });
        e.register_double(0x0056_0bc0, |e, a| {
            e.mem.set_f32(a[1], 1.0);
            e.mem.set_f32(a[1] + 4, 2.0);
            e.mem.set_f32(a[1] + 8, 3.0);
            Ret::default()
        });
        e.register_double(0x005f_36f0, move |_, _| ret(u32::from(path != 2)));
        e.register_double(0x0045_72e0, |e, a| {
            e.mem.set_f32(a[2], 20.0);
            ret(1)
        });
        e.register_double(0x008c_7aa0, |_, _| ret(1));
        e.register_double(0x0045_37b0, |_, _| ret(0x4000));
        setting(e, 0x011d_00a8, 0.5);
        setting(e, 0x011d_0ab4, 2.0);
        setting(e, 0x011d_135c, 4.0);
        vec![this, object, 10.0f32.to_bits()]
    })
    .goes_by_address(&[0x0056_0bc0])
    .run()
    .assert_same();
}

#[test]
fn play_splash_effects_picks_sound_and_starts_particles() {
    Diff::new(entry!(
        0x0062_eb50,
        water_listener::play_splash_effects(f32, f32, f32, f32)
    ))
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let path = c.word(0);
        base(e, 0x0062_eb50);
        e.register_double(0x0041_a250, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        e.register_double(0x00ad_8ce0, |e, a| ret(u32::from(e.mem.u32(a[0]) != 0)));
        e.register_double(0x0041_8900, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0045_3a70, |_, _| ret(0x300));
        e.register_double(0x00ad_7550, |_, a| ret(a[2]));
        e.register_double(0x00ad_8b60, |_, _| Ret::default());
        e.register_double(0x00ad_8830, |_, _| Ret::default());
        e.register_double(0x008c_7aa0, |_, _| ret(0));
        e.register_double(0x0070_ec90, |_, _| ret(0x900));
        e.register_double(0x004e_8510, |_, _| Ret::default());
        for (threshold, volume) in [
            (0x011d_0c78, 0x011d_1458),
            (0x011d_07f0, 0x011d_012c),
            (0x011d_0310, 0x011d_091c),
        ] {
            setting(e, threshold, 0.0);
            setting(e, volume, 0.0);
        }
        setting(e, 0x011d_0c78, 10.0);
        setting(e, 0x011d_07f0, 4.0);
        setting(e, 0x011d_0310, 1.0);
        setting(e, 0x011d_1458, 0.9);
        setting(e, 0x011d_012c, 0.5);
        setting(e, 0x011d_091c, 0.2);
        if path == 1 {
            let player = vtable_object(e, 0x10);
            e.set_global(0x011d_ea3c, player);
            e.register_double(0x008d_6f30, |_, _| ret(0x600));
            e.register_double(0x0054_7770, |_, _| ret(0x700));
            e.register_double(0x0058_0060, |_, _| ret(0));
            e.register_double(0x004a_4240, |_, _| st0(0.5));
            e.register_double(0x004a_0c90, |_, _| Ret::default());
            e.register_double(0x0040_3df0, |_, _| ret(0x42));
        } else {
            e.register_double(0x008d_6f30, |_, _| ret(0));
        }
        let strength = match path {
            0 => 5.0f32,
            1 => 20.0f32,
            _ => 0.5f32,
        };
        vec![
            strength.to_bits(),
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
        ]
    })
    .goes_by_address(&[0x004a_0c90, 0x004e_8510])
    .run()
    .assert_same();
}

#[test]
fn contact_added_adds_reference_or_records_player_water() {
    Diff::new(entry!(0x0062_f6b0, water_listener::contact_point_added(Ptr, u32) -> bool))
        .goes_by_address(BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let path = c.word(0);
            base(e, 0x0062_f6b0);
            let this = listener(e);
            let player = vtable_object(e, 0x10);
            let target = vtable_object(e, 0x10);
            let water = vtable_object(e, 0x10);
            let form = vtable_object(e, 0x10);
            let event = e.mem.alloc(0x4c);
            e.mem.set_u32(event + 0x48, 0x48);
            e.mem.set_u32(event + 0x20, 0x20);
            e.set_global(0x011d_ea3c, if path == 0 { target } else { player });
            let first = if path == 0 || path == 3 { target } else { 0 };
            let second = if path == 3 { 0 } else { water };
            e.register_double(0x0062_b4e0, move |_, a| {
                ret(match a[0] {
                    0x48 => first,
                    0x20 => second,
                    _ => 0,
                })
            });
            e.register_double(0x007a_f430, move |_, _| ret(form));
            e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
            e.register_double(0x0040_8d60, |_, _| ret(SCRATCH));
            e.register_double(0x0045_2440, move |_, _| ret(u32::from(path == 2)));
            e.register_double(SLOT_140, |_, _| ret(0x999));
            e.register_double(0x0061_f6c0, |_, _| ret(0x8000));
            e.register_double(0x0043_b560, move |_, _| {
                ret(if path == 4 { 0x49 } else { 0x48 })
            });
            let bound = e.mem.alloc(16);
            e.mem.set_f32(bound + 8, 7.5);
            e.register_double(SLOT_1F4, move |_, _| ret(bound));
            e.register_double(0x0062_f310, |e, a| {
                e.set_global(0x011c_7a3c, a[0]);
                Ret::default()
            });
            e.register_double(0x0062_f8f0, |e, a| {
                e.set_global(0x011c_7a5c, f32::from_bits(a[0]));
                Ret::default()
            });
            e.register_double(0x0062_f8e0, |e, a| {
                e.set_global(0x011c_7a5a, a[0] != 0);
                Ret::default()
            });
            e.register_double(0x0062_0340, |_, _| ret(0x7777));
            e.register_double(0x008c_7aa0, |_, _| ret(0));
            e.register_double(0x0070_ec90, |_, _| ret(0x900));
            e.register_double(0x0063_1370, |_, _| Ret::default());
            vec![this, event]
        })
        .run()
        .assert_same();
}

#[test]
fn contact_removed_queues_once_or_clears_player_water() {
    Diff::new(entry!(0x0062_f900, water_listener::contact_point_removed(Ptr, u32) -> bool))
        .goes_by_address(BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let path = c.word(0);
            base(e, 0x0062_f900);
            let this = listener(e);
            let player = vtable_object(e, 0x10);
            let target = vtable_object(e, 0x10);
            let water = vtable_object(e, 0x10);
            let form = vtable_object(e, 0x10);
            let event = e.mem.alloc(0x4c);
            e.mem.set_u32(event + 0x48, 0x48);
            e.mem.set_u32(event + 0x20, 0x20);
            e.set_global(0x011d_ea3c, player);
            let first = if path <= 2 || path >= 5 { target } else { 0 };
            let second = if path == 5 { 0 } else { water };
            e.register_double(0x0062_b4e0, move |_, a| {
                ret(match a[0] {
                    0x48 => first,
                    0x20 => second,
                    _ => 0,
                })
            });
            e.register_double(0x007a_f430, move |_, _| ret(form));
            e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
            e.register_double(0x0040_8d60, |_, _| ret(SCRATCH));
            e.register_double(0x0045_2440, move |_, _| ret(u32::from(path == 6)));
            e.register_double(SLOT_140, |_, _| ret(0x999));
            e.register_double(0x0044_0d80, move |_, _| ret(u32::from(path == 7)));
            e.register_double(SLOT_1D0, |_, _| ret(0x10));
            e.register_double(0x0068_38b0, move |_, _| {
                ret(if path == 2 { 0 } else { target })
            });
            e.register_double(SLOT_38, move |_, _| ret(target));
            e.register_double(0x006f_a820, move |_, _| ret(target));
            e.register_double(SLOT_40, |_, _| ret(0x44));
            e.register_double(0x0055_9450, move |_, _| ret(if path == 1 { 1 } else { 0 }));
            let queued = e.mem.alloc(0x14);
            e.mem.set_u32(queued + 4, 0x44);
            e.register_double(0x0063_17a0, move |e, _| {
                let slot = e.mem.alloc(4);
                e.mem.set_u32(slot, queued);
                ret(slot)
            });
            e.register_double(0x007b_52d0, |_, _| ret(0));
            e.register_double(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
            e.register_double(0x00ec_61c0, |e, a| {
                for offset in (0..a[2]).step_by(4) {
                    e.mem.set_u32(a[0] + offset, 0);
                }
                Ret::default()
            });
            e.register_double(0x008d_6f30, |_, _| ret(0x600));
            e.register_double(0x0061_f6c0, |_, _| ret(0x8000));
            e.register_double(0x0043_b560, move |_, _| {
                ret(if path == 4 { 0x49 } else { 0x48 })
            });
            e.register_double(0x0054_71e0, |_, _| st0(3.5));
            e.register_double(0x005d_43c0, |_, _| ret(0x650));
            e.register_double(0x0042_f180, |_, _| ret(0));
            e.register_double(0x0054_7770, |_, _| ret(0x888));
            e.register_double(0x0062_f310, |e, a| {
                e.set_global(0x011c_7a3c, a[0]);
                Ret::default()
            });
            e.register_double(0x0062_f8f0, |e, a| {
                e.set_global(0x011c_7a5c, f32::from_bits(a[0]));
                Ret::default()
            });
            e.register_double(0x0062_f8e0, |e, a| {
                e.set_global(0x011c_7a5a, a[0] != 0);
                Ret::default()
            });
            vec![this, event]
        })
        .run()
        .assert_same();
}

#[test]
fn queued_removal_keeps_group_shared_by_another_zone() {
    Diff::new(entry!(
        0x0062_fc70,
        water_listener::carry_out_removal(Ptr, u32)
    ))
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let path = c.word(0);
        base(e, 0x0062_fc70);
        let this = listener(e);
        let water = vtable_object(e, 0x10);
        let bound = e.mem.alloc(16);
        e.mem.set_f32(bound + 8, 7.5);
        e.register_double(SLOT_1F4, move |_, _| ret(bound));
        let zone = e.mem.alloc(0x20);
        e.mem.set_u32(zone + 0x1c, 0x99);
        let other = SCRATCH + 0x500;
        e.mem
            .set_u32(other + 0x1c, if path == 0 { 0x99 } else { 0x98 });
        e.register_double(0x005d_43c0, |_, _| ret(0x650));
        e.register_double(0x0042_f180, move |_, _| {
            ret(if path == 3 { 0x123 } else { 0 })
        });
        e.register_double(0x0042_f1d0, move |_, _| {
            ret(if path == 2 { 0 } else { 0x660 })
        });
        e.register_double(0x004b_9ba0, |_, _| ret(1));
        e.register_double(0x006b_7f20, move |e, a| {
            e.mem.set_u32(a[2], other);
            e.mem.set_u32(a[1], 0);
            Ret::default()
        });
        e.register_double(0x008c_7aa0, move |_, _| ret(u32::from(path != 4)));
        e.register_double(0x0045_37b0, |_, _| ret(0x4000));
        e.register_double(0x0070_ec90, |_, _| ret(0x900));
        e.register_double(0x004e_5df0, |_, _| Ret::default());
        e.register_double(0x0062_8f30, |_, _| Ret::default());
        e.set_global(0x011d_ea10, 0x9000);
        let removal = e.mem.alloc(0x14);
        e.mem.set_u32(removal, 0x5000);
        e.mem.set_u32(removal + 4, if path == 2 { 0 } else { 0x44 });
        e.mem.set_u32(removal + 8, water);
        e.mem
            .set_u32(removal + 0x0c, if path == 2 { 0 } else { zone });
        e.mem.set_u32(removal + 0x10, 0x48);
        vec![this, removal]
    })
    .run()
    .assert_same();
}

fn length_sequence(e: &mut Engine, values: Vec<f64>) {
    let mut index = 0;
    e.register_double(0x0045_86d0, move |_, _| {
        let value = values[index];
        index += 1;
        st0(value)
    });
}

#[test]
fn update_listener_enabled_disabled_and_player_head() {
    Diff::new(entry!(
        0x0062_ee60,
        water_listener::update_listener(Ptr, f32)
    ))
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let path = c.word(0);
        base(e, 0x0062_ee60);
        let this = listener(e);
        e.mem
            .set_u8(this + 8, u8::from(path == 1 || path == 2 || path == 4));
        e.register_double(0x0062_f2f0, |e, a| ret(u32::from(e.mem.u8(a[0] + 8) != 0)));
        setting(e, 0x011d_05d4, 3.0);
        setting(e, 0x011d_1248, 1.0);
        e.register_double(0x004a_3e90, |_, a| st0(f64::from(f32::from_bits(a[0]))));
        e.register_double(0x0040_8d60, |_, _| ret(SCRATCH));
        e.mem.set_u8(SCRATCH, u8::from(path != 2));
        e.register_double(0x004a_4460, |_, _| ret(0));
        e.register_double(0x0055_9450, |_, _| ret(0x1234));
        e.register_double(0x0062_0b80, |_, _| ret(0x50));
        e.register_double(0x0072_6070, |_, _| ret(0));
        e.register_double(0x0082_5c00, |_, _| ret(0));
        e.register_double(0x0062_ff10, |_, _| ret(0));
        e.register_double(0x0063_0170, |_, _| ret(0));
        e.register_double(0x004a_3e00, |_, _| Ret::default());
        e.register_double(0x0043_8af0, |_, _| Ret::default());
        e.register_double(0x0063_1370, |_, _| Ret::default());

        let player = vtable_object(e, 0x10);
        let head = e.mem.alloc(16);
        e.set_global(0x011d_ea3c, player);
        e.register_double(SLOT_1F4, move |_, _| ret(head));
        let actor = if path == 3 { 0 } else { 0x500 };
        e.register_double(0x0052_4c90, move |_, _| ret(actor));
        e.register_double(0x008d_6f30, move |_, _| {
            ret(if path == 4 { 0 } else { 0x600 })
        });
        let point = SCRATCH + 0x20;
        e.register_double(0x0045_bb80, move |_, _| ret(point));
        e.mem.set_f32(point + 8, if path == 1 { 6.0 } else { 1.0 });
        e.register_double(0x0054_71e0, |_, _| st0(5.0));
        e.register_double(0x0054_7770, |_, _| ret(0x777));
        e.register_double(0x0062_f310, |e, a| {
            e.set_global(0x011c_7a3c, a[0]);
            Ret::default()
        });
        vec![this, 0.25f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn water_test_null_range_zone_and_cell_table_paths() {
    Diff::new(
        entry!(0x0062_ff10, water_listener::water_test(Ptr, u32, u32, f32, u32, u32) -> bool),
    )
    .goes_by_address(BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let path = c.word(0);
        base(e, 0x0062_ff10);
        let this = listener(e);
        let level = e.mem.alloc(4);
        let point = SCRATCH + 0x100;
        let source = SCRATCH + 0x200;
        let top = SCRATCH + 0x300;
        let active = SCRATCH + 0x400;
        let body = if path == 0 { 0 } else { 0x50 };
        let object = if path == 1 { 0 } else { 0x10 };
        e.register_double(0x004b_5a80, move |_, _| ret(object));
        e.register_double(0x004b_4ec0, move |_, _| ret(source));
        e.register_double(0x004a_3c90, |_, _| Ret::default());
        e.register_double(0x0045_8a10, |_, _| Ret::default());
        e.register_double(0x0063_0100, |_, a| ret(a[1]));
        e.register_double(0x0045_8700, move |_, _| ret(top));
        e.register_double(0x004a_3e90, |_, a| st0(f64::from(f32::from_bits(a[0]))));
        setting(e, 0x011d_1248, 0.5);
        let values = match path {
            2 => vec![10.0],
            3 => vec![1.0, 3.0],
            4 => vec![1.0, 2.5],
            5 => vec![1.0, 2.0],
            _ => vec![0.0],
        };
        length_sequence(e, values);
        e.register_double(0x0056_31e0, move |_, _| ret(u32::from(path == 2)));
        e.register_double(0x00c9_bff0, move |_, _| ret(active));
        e.register_double(0x0056_09f0, |_, _| ret(1));
        e.register_double(0x00c9_d600, |_, _| Ret::default());

        let zone = e.mem.alloc(0x20);
        e.mem.set_f32(zone + 0x18, 2.0);
        let zone_arg = if path == 3 || path == 4 { zone } else { 0 };
        let table = e.mem.alloc(16);
        e.mem.set_f32(table + 4, 6.0);
        if path == 5 {
            e.mem.set_u32(this + 0x28, 2);
            e.mem.set_i32(this + 0x2c, 1);
            e.mem.set_i32(this + 0x30, 1);
            e.mem.set_u32(this + 0x20, table);
        }
        e.register_double(0x0045_8620, |e, a| {
            e.mem.set_f32(a[0], 8192.0);
            e.mem.set_f32(a[0] + 4, 4096.0);
            Ret::default()
        });
        e.register_double(0x0040_6d90, |_, a| ret(f32::from_bits(a[0]) as i32 as u32));
        e.register_double(0x0063_0120, move |e, a| {
            let width = e.mem.u32(a[0] + 0x28);
            let index = (a[2] as i32 as u32)
                .wrapping_mul(width)
                .wrapping_add(a[1] as i32 as u32);
            let value = if index < width.wrapping_mul(width) {
                e.mem.f32(table.wrapping_add(index.wrapping_mul(4)))
            } else {
                f32::MIN
            };
            st0(f64::from(value))
        });
        vec![this, body, point, 5.0f32.to_bits(), zone_arg, level]
    })
    .run()
    .assert_same();
}

fn buoyancy_fixture(e: &mut Engine, path: u32) -> u32 {
    base(e, 0x0063_0170);
    let this = listener(e);
    let object = vtable_object(e, 0x10);
    let source = SCRATCH + 0x20;
    let centre = SCRATCH + 0x70;
    let velocity = SCRATCH + 0x80;
    let spin = SCRATCH + 0x200;
    let point = SCRATCH + 0x300;
    let term = SCRATCH + 0x400;
    let length = SCRATCH + 0x500;
    for (address, value) in [
        (source, 1.0),
        (source + 4, 2.0),
        (source + 8, 3.0),
        (centre, 4.0),
        (centre + 4, 5.0),
        (centre + 8, 6.0),
        (velocity, 0.25),
        (velocity + 4, 0.5),
        (velocity + 8, 0.75),
        (spin, 0.1),
        (spin + 4, 0.2),
        (spin + 8, 0.3),
        (point, 7.0),
        (point + 4, 8.0),
        (point + 8, 9.0),
    ] {
        e.mem.set_f32(address, value);
    }
    e.register_double(0x004b_4ec0, move |_, _| ret(source));
    e.register_double(0x004b_5a80, move |_, _| ret(object));
    e.register_double(SLOT_F8, |e, a| {
        e.mem.set_f32(a[1] + 8, 0.0);
        e.mem.set_f32(a[1] + 0x18, 4.0);
        Ret::default()
    });
    e.register_double(0x0045_87d0, |_, a| st0(f64::from(f32::from_bits(a[0]))));
    e.register_double(0x004a_3c90, |e, a| {
        for lane in 0..4u32 {
            let value = e.mem.u32(a[1] + 4 * lane);
            e.mem.set_u32(a[0] + 4 * lane, value);
        }
        Ret::default()
    });
    e.register_double(0x0043_7c10, |_, _| Ret::default());
    e.register_double(0x0062_8f30, |_, _| Ret::default());
    e.register_double(0x0084_d310, |_, _| Ret::default());
    e.register_double(0x0048_3710, |_, _| Ret::default());
    e.register_double(0x0062_e970, |_, _| Ret::default());
    e.register_double(0x0051_7670, |_, _| ret(0));
    e.register_double(0x0046_0140, move |_, _| ret(centre));
    e.register_double(0x0056_0dc0, move |_, _| ret(velocity));
    e.register_double(0x004b_4ea0, |_, _| st0(2.0));
    e.register_double(0x0062_b310, |_, _| st0(1.0));
    e.register_double(0x0045_8700, move |_, _| ret(term));
    e.register_double(0x0040_8840, |_, a| st0(f64::from(f32::from_bits(a[0]))));
    e.register_double(0x00c9_c380, |_, _| ret(1));
    e.register_double(0x0063_10c0, move |_, _| ret(point));
    e.register_double(0x004a_3f10, |e, a| {
        for lane in 0..4u32 {
            let value = e.mem.u32(a[1] + 4 * lane);
            e.mem.set_u32(a[0] + 4 * lane, value);
        }
        Ret::default()
    });
    e.register_double(0x0063_1140, |_, _| Ret::default());
    e.register_double(0x0063_1100, |_, _| Ret::default());
    e.register_double(0x005d_bf20, |e, a| {
        for lane in 0..4u32 {
            e.mem.set_u32(a[0] + 4 * lane, a[1]);
        }
        Ret::default()
    });
    e.register_double(0x0063_0ae0, |e, a| {
        for lane in 0..4u32 {
            let value = e.mem.u32(a[2] + 4 * lane);
            e.mem.set_u32(a[0] + 4 * lane, value);
        }
        Ret::default()
    });
    e.register_double(0x0063_0b40, move |_, _| ret(length));
    e.register_double(0x0056_16d0, |_, _| Ret::default());
    e.register_double(0x0056_0e50, move |_, _| ret(spin));
    e.register_double(0x0062_7920, |_, _| Ret::default());
    e.register_double(0x0056_1800, |_, _| Ret::default());
    e.register_double(0x0063_0aa0, |_, a| {
        st0(f64::from(f32::from_bits(a[0])).exp())
    });
    e.register_double(0x0056_31e0, move |_, _| {
        ret(u32::from(path == 0 || path == 4 || path == 5))
    });
    e.register_double(0x00c8_cce0, move |_, _| ret(u32::from(path >= 3)));
    e.register_double(0x0044_ddc0, move |_, _| {
        ret(if path >= 3 { 0x58 } else { 0 })
    });
    let lengths = match path {
        4 => vec![1.0, 1.0],
        5 => vec![3.0, 1.0],
        _ => vec![1.0],
    };
    length_sequence(e, lengths);
    setting(e, 0x011d_0478, if path == 5 { 0.5 } else { 0.0 });
    setting(e, 0x011d_0cf0, if path == 5 { 0.5 } else { 5.0 });
    setting(e, 0x011d_0ee8, if path == 5 { 0.25 } else { 0.0 });
    setting(e, 0x011d_0580, 0.5);
    this
}

#[test]
fn buoyancy_status_and_damping_paths() {
    Diff::new(entry!(0x0063_0170, water_listener::buoyancy_of(Ptr, u32, f32, f32, bool) -> u32))
        .goes_by_address(BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let path = c.word(0);
            let this = buoyancy_fixture(e, path);
            let (level, in_zone): (f32, bool) = match path {
                0 => (-1.0, false),
                1 => (-1.0, true),
                2 => (2.0, true),
                3 => (0.5, false),
                4 => (2.0, false),
                _ => (2.0, true),
            };
            vec![
                this,
                0x30,
                level.to_bits(),
                0.1f32.to_bits(),
                u32::from(in_zone),
            ]
        })
        .run()
        .assert_same();
}
