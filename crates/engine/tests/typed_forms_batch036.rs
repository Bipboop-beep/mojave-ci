use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::scales;

const VALUES: Input = Input::Of(&[
    0,
    0x8000_0000,
    1,
    0x3f00_0000,
    0x3f80_0000,
    0x4000_0000,
    0xbf80_0000,
    0x7f80_0000,
    0x7f80_1234,
    0xffc0_0001,
]);

fn scale_data(e: &mut Engine) {
    for (at, value) in [
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0102_0758, 10.0),
        (0x0101_6408, 0.01),
        (0x0101_7a40, 100.0),
        (0x0103_1148, 0.01),
    ] {
        e.map(at, 8);
        e.set_global::<f64>(at, value);
    }
    e.map(0x0101_7b78, 4);
    e.mem.set_u32(0x0101_7b78, 10f32.to_bits());
    let slot = e.mem.alloc(4);
    e.register_double(0x0040_3e20, move |e, a| {
        let v = match a[0] {
            0x011d_003c => 0.25f32,
            0x011d_0138 => 1.5,
            0x011d_0c00 => 2.,
            0x011d_0cc0 => -2.,
            0x011d_0e1c => 6.,
            0x011d_05ec => 1.,
            0x011d_0fd8 => 0.75,
            _ => unreachable!(),
        };
        e.mem.set_u32(slot, v.to_bits());
        slot.into_ret()
    });
    e.register_double(0x0045_79e0, |_, a| f32::from_bits(a[0]).sqrt().into_ret());
}

#[test]
fn explosion_falloff_preserves_unordered_and_threshold_cases() {
    Diff::new(entry!(0x0064_7960,scales::falloff(f32,f32)->f32))
        .goes_by_address(&[0x0045_79e0])
        .inputs(&[VALUES, VALUES])
        .setup(|e, c| {
            scale_data(e);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_79a0,scales::danger_radius(f32,f32,f32)->f32))
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0045_79e0])
        .inputs(&[VALUES, VALUES])
        .setup(|e, c| {
            scale_data(e);
            vec![12f32.to_bits(), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn health_percentage_handles_missing_forms_and_zero_rates() {
    Diff::new(entry!(0x0064_7a30,scales::health_percentage(u32,Ptr,f32)->f32))
        .goes_by_address(&[0x0064_7ac0])
        .inputs(&[VALUES, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            scale_data(e);
            let owner = e.mem.alloc(8);
            let other = e.mem.alloc(0x70);
            e.put_vtable(0x0f00_0000, &[0, 0x0f00_1000]);
            e.mem.set_u32(owner, 0x0f00_0000);
            let mode = c.word(1);
            let value = f32::from_bits(c.word(0));
            e.register_double(0x0f00_1000, move |_, a| {
                assert_eq!(a[1], 0x10);
                value.into_ret()
            });
            e.register_double(0x0064_7ac0, move |_, _| {
                if mode == 2 { 0u32 } else { 30 }.into_ret()
            });
            vec![
                if mode == 0 { 0 } else { owner },
                if mode == 1 { 0 } else { other },
                9f32.to_bits(),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn item_scaling_rounds_only_at_the_magnitude_threshold() {
    Diff::new(entry!(0x0064_7c00,scales::scaled_magnitude(f32,f32)->f32))
        .goes_by_address(&[0x0040_3e20, 0x004d_d130, 0x0040_8860, 0x004b_d510])
        .inputs(&[VALUES, VALUES])
        .setup(|e, c| {
            scale_data(e);
            e.register_double(0x004d_d130, |_, a| {
                f32::from_bits(a[0]).powf(f32::from_bits(a[1])).into_ret()
            });
            e.register_double(0x0040_8860, |_, a| f32::from_bits(a[0]).abs().into_ret());
            e.register_double(0x004b_d510, |_, a| f32::from_bits(a[0]).round().into_ret());
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn speed_interpolation_and_endurance_rate() {
    Diff::new(entry!(0x0064_7fd0,scales::owner_speed(u32)->f32))
        .goes_by_address(&[0x0040_3e20])
        .inputs(&[VALUES, Input::Of(&[0, 1])])
        .setup(|e, c| {
            scale_data(e);
            let owner = e.mem.alloc(8);
            e.put_vtable(0x0f00_0000, &[0, 0, 0, 0x0f00_1000]);
            e.mem.set_u32(owner, 0x0f00_0000);
            let value = if c.word(1) == 0 {
                f32::from_bits(c.word(0))
            } else {
                75.0
            };
            e.register_double(0x0f00_1000, move |_, a| {
                assert_eq!(a[1], 0x15);
                value.into_ret()
            });
            vec![owner]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_8050,scales::endurance_rate(f32)->f32))
        .goes_by_address(&[0x0040_3e20])
        .inputs(&[VALUES])
        .setup(|e, c| {
            scale_data(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tracked_damage_compares_signed_percentage_and_limit() {
    Diff::new(entry!(0x0067_0700,scales::damage_above_limit(f32,f32)->bool))
        .goes_by_address(&[0x0043_d4d0, 0x00ec_62c0])
        .inputs(&[VALUES, VALUES])
        .setup(|e, c| {
            scale_data(e);
            let limit = e.mem.alloc(4);
            e.mem.set_u32(limit, 50);
            e.register_double(0x0043_d4d0, move |_, _| limit.into_ret());
            e.register_double(0x00ec_62c0, |_, a| {
                let v = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                (v as i64 as u64).into_ret()
            });
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn walk_speed_combines_equipment_injury_and_actor_overrides() {
    Diff::new(entry!(0x0064_7d10,scales::walk_speed(u32,u32,u32,u8,u8,u8,u8)->f32))
        .goes_by_address(&[0x0040_3e20, 0x0051_4410, 0x0044_6390, 0x0064_6800])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 6, 7, 8, 15]),
        ])
        .setup(|e, c| {
            for (addr, v) in [
                (0x0101_2060, 0.),
                (0x0101_2070, 1.),
                (0x0101_1590, 2.),
                (0x0103_1148, 0.01),
            ] {
                e.map(addr, 8);
                e.set_global::<f64>(addr, v);
            }
            let actor = e.mem.alloc(4);
            let setting = e.mem.alloc(4);
            let mode = c.word(0);
            let legs = c.word(1);
            let flags = c.word(2);
            e.put_vtable(0x0f00_0000, &[0, 0, 0x0f00_1000, 0x0f00_1010]);
            e.mem.set_u32(actor, 0x0f00_0000);
            e.register_double(0x0f00_1000, move |_, _| (mode == 2).into_ret());
            e.register_double(0x0f00_1010, |_, _| 75f32.into_ret());
            e.register_double(0x0051_4410, move |_, _| (mode % 3).into_ret());
            e.register_double(0x0064_6cb0, move |_, _| (mode != 1).into_ret());
            e.register_double(0x0044_6390, move |_, _| {
                [0u32, 1, 2, 8, 9, 10][mode as usize].into_ret()
            });
            e.register_double(0x0064_6800, move |_, a| {
                let bit = a[1] - 0x1d;
                if legs == 3 {
                    f32::NAN
                } else {
                    ((legs >> bit) & 1) as f32
                }
                .into_ret()
            });
            e.register_double(0x0040_3e20, move |e, a| {
                let v = match a[0] {
                    0x011d_0eac => 0.12f32,
                    0x011d_0024 => 0.8,
                    0x011d_09ac => 0.35,
                    0x011d_08bc => 0.55,
                    0x011d_11b8 => 0.7,
                    0x011d_0268 => 0.25,
                    0x011d_0448 => 128.,
                    0x011d_0c30 => 1.5,
                    0x011c_fff4 => 0.5,
                    _ => unreachable!(),
                };
                e.mem.set_u32(setting, v.to_bits());
                setting.into_ret()
            });
            vec![
                actor,
                mode,
                mode,
                flags & 1,
                (flags >> 1) & 1,
                (flags >> 2) & 1,
                (flags >> 3) & 1,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_value_copy_bounds_the_array_and_fills_unused_slots() {
    use engine_typed::forms::shared_queries;
    Diff::new(entry!(
        0x0067_0430,
        shared_queries::copy_actor_value_info(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00ec_43fb, 0x0050_1c10, 0x0048_51b0])
    .inputs(&[
        Input::Of(&[u32::MAX, 0, 1, 14, 15, 16, 0x7fff_ffff]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let dest = e.mem.alloc(0xa0);
        let source = e.mem.alloc(0xa4);
        let other = source + 4;
        for offset in (0x38..0x98).step_by(4) {
            e.mem.set_u32(other + offset, offset + 100);
        }
        e.mem.set_u32(other + 0x58, c.word(0));
        e.put_vtable(0x0f00_0000, &[0, 0, 0, 0, 0, 0, 0x0f00_1000]);
        e.mem.set_u32(dest, 0x0f00_0000);
        e.register_double(0x0f00_1000, |e, a| {
            e.mem.set_u32(a[0] + 0x48, 9);
            Ret::default()
        });
        let cast = if c.word(1) == 0 { 0 } else { other };
        e.register_double(0x00ec_43fb, move |_, a| {
            assert_eq!(a, [source, 0, 0x0118_3028, 0x0119_a554, 0]);
            cast.into_ret()
        });
        e.register_double(0x0050_1c10, move |_, a| {
            assert_eq!(a, [dest + 0x3c, other + 0x3c]);
            a[0].into_ret()
        });
        e.register_double(0x0048_51b0, move |_, a| {
            assert_eq!(a, [dest, source]);
            Ret::default()
        });
        vec![dest, source]
    })
    .run()
    .assert_same();
}

#[test]
fn package_cleanup_releases_only_present_members_in_order() {
    use engine_typed::forms::destroy;
    Diff::new(entry!(0x0067_0a50, destroy::release_package_members(Ptr)))
        .goes_by_address(&[
            0x0067_0b30,
            0x007b_3fa0,
            0x0067_0b60,
            0x0087_eaa0,
            0x0068_0fe0,
            0x0048_3710,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 15])])
        .setup(|e, c| {
            let package = e.mem.alloc(0x90);
            e.put_vtable(0x0f00_0000, &[0x0f00_1000]);
            for i in 0..4 {
                if c.word(0) & (1 << i) != 0 {
                    let member = e.mem.alloc(8);
                    e.mem.set_u32(member, 0x0f00_0000);
                    e.mem.set_u32(package + 0x28 + 4 * i, member);
                }
            }
            for address in [0x0067_0b30, 0x007b_3fa0, 0x0067_0b60, 0x0f00_1000] {
                e.register_double(address, |e, a| {
                    assert_eq!(a[1], 1);
                    e.mem.set_u32(a[0] + 4, 1);
                    a[0].into_ret()
                });
            }
            e.register_double(0x0087_eaa0, |_, a| (a[0] + 0x40).into_ret());
            e.register_double(0x0068_0fe0, |_, _| Ret::default());
            e.register_double(0x0048_3710, |_, _| Ret::default());
            vec![package]
        })
        .run()
        .assert_same();
}
