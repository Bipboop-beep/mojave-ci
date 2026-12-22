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
        .goes_by_address(&[0x0064_6cb0])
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

use engine_typed::forms::biped;

#[test]
fn biped_form_kind_uses_the_entire_return_word() {
    Diff::new(entry!(0x0048_0db0,biped::model_of(Ptr)->Ptr))
        .goes_by_address(&[0x0040_1170])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x18, 0x60, 0x1a, 0x118])])
        .setup(|e, c| {
            let kind = c.word(1);
            e.register_double(0x0040_1170, move |_, _| kind.into_ret());
            vec![if c.word(0) == 0 { 0 } else { e.mem.alloc(0x80) }]
        })
        .run()
        .assert_same();
}

#[test]
fn biped_slot_search_checks_container_and_flag_override() {
    Diff::new(entry!(0x0048_0af0,biped::fills_slot(Ptr,u32,u8,Ptr)->bool))
        .family(&engine_typed::forms::FORMS)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0050_0940, 0x0040_1170])
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 31, 33]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let model = e.mem.alloc(8);
            e.mem.set_u32(model + 4, c.word(0));
            let container = e.mem.alloc(8);
            let head = e.mem.alloc(0x28);
            let form = e.mem.alloc(0x80);
            e.mem.set_u32(form + 0x74, 2);
            e.mem.set_u32(head + 0x1c, head + 0x20);
            e.mem.set_u32(head + 0x20, form);
            if c.word(3) == 2 {
                e.mem.set_u32(container + 4, head);
            }
            e.register_double(0x0050_0940, |_, a| (a[0] + 0x18).into_ret());
            e.register_double(0x0040_1170, |_, _| 0x18u32.into_ret());
            vec![
                model,
                c.word(1),
                c.word(2),
                if c.word(3) == 0 { 0 } else { container },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn biped_save_writes_both_variants_and_restores_byte_order() {
    Diff::new(entry!(0x0048_0610, biped::save_biped(Ptr)))
        .goes_by_address(&[
            0x0040_1500,
            0x0048_5990,
            0x0048_a520,
            0x0048_9240,
            0x0048_e370,
            0x0047_a240,
            0x0048_91d0,
        ])
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            let model = e.mem.alloc(0xe0);
            e.mem.set_u32(model + 4, 0x1234_5678);
            let swap = c.word(0);
            e.register_double(0x0040_1500, move |_, _| swap.into_ret());
            e.register_double(0x0050_3210, |e, a| {
                let value = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], value.swap_bytes());
                Ret::default()
            });
            e.register_double(0x0048_5990, move |e, a| {
                assert_eq!(
                    e.mem.u32(a[1]),
                    if swap == 1 { 0x7856_3412 } else { 0x1234_5678 }
                );
                Ret::default()
            });
            for at in [
                0x0048_a520,
                0x0048_9240,
                0x0048_e370,
                0x0047_a240,
                0x0048_91d0,
            ] {
                e.register_double(at, |_, _| Ret::default());
            }
            vec![model]
        })
        .goes_by_address(&[0x0050_3210])
        .run()
        .assert_same();
}

#[test]
fn biped_attachment_falls_back_and_applies_loaded_constraints() {
    Diff::new(entry!(0x0048_0bd0, biped::attach_model(Ptr, u32, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0048_cee0,
            0x00ec_43fb,
            0x0048_0ce0,
            0x0063_3c90,
            0x0044_72a0,
            0x0043_b230,
            0x0043_f010,
            0x008b_bc40,
            0x0040_c110,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let model = e.mem.alloc(0xe0);
            let variant = c.word(1);
            let constraint = c.word(2);
            e.map(0x011c_3b3c, 4);
            e.set_global::<u32>(0x011c_3b3c, 0x1234);
            e.register_double(0x0048_cee0, move |_, a| {
                if a[0] == model + 0x2c {
                    variant
                } else {
                    constraint
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, |_, _| 0x1200u32.into_ret());
            e.register_double(0x004a_bad0, |_, _| Ret::default());
            e.register_double(0x0048_0ce0, |_, _| 0x4567u32.into_ret());
            e.register_double(0x0063_3c90, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
            e.register_double(0x0044_72a0, move |e, a| {
                if constraint == 2 {
                    e.mem.set_u32(a[2], 0x2345);
                }
                (constraint == 2).into_ret()
            });
            e.register_double(0x0043_b230, |_, _| 0x3456u32.into_ret());
            e.register_double(0x0043_f010, |_, _| 0x5678u32.into_ret());
            e.register_double(0x008b_bc40, |_, _| true.into_ret());
            e.register_double(0x0040_c110, |_, _| Ret::default());
            vec![model, 0x4560, c.word(0), 7]
        })
        .goes_by_address(&[0x004a_bad0])
        .run()
        .assert_same();
}

use engine_typed::forms::ammunition;

#[test]
fn ammunition_teardown_restores_component_tables_before_cleanup() {
    const PARTS: &[u32] = &[
        0x0046_ffb0,
        0x0040_37d0,
        0x0047_b520,
        0x0047_5380,
        0x0047_50e0,
        0x0048_e7d0,
        0x0047_a1a0,
        0x0040_2c40,
        0x0048_a490,
        0x0059_1300,
        0x0050_e9f0,
    ];
    Diff::new(entry!(0x0050_2880, ammunition::destruct(Ptr)))
        .goes_by_address(PARTS)
        .setup(|e, _| {
            let ammo = e.mem.alloc(0xdc);
            for &at in PARTS {
                e.register_double(at, move |e, a| {
                    assert_eq!(e.mem.u32(ammo), 0x0102_6064);
                    assert_eq!(e.mem.u32(ammo + 0x9c), 0x0102_5f84);
                    e.mem.set_u32(a[0] + 4, at);
                    Ret::default()
                });
            }
            vec![ammo]
        })
        .run()
        .assert_same();
}

#[test]
fn ammunition_resolves_projectile_consumption_and_effect_list() {
    Diff::new(entry!(0x0050_2a50, ammunition::init_item(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0040_13e0,
            0x0048_cd90,
            0x0047_8be0,
            0x008d_80e0,
            0x0097_ae90,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x00ec_43fb,
            0x0050_2c90,
            0x0050_2cb0,
            0x0092_3000,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .goes_by_address(&[0x0048_aa80])
        .setup(|e, c| {
            let ammo = e.mem.alloc(0xdc);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(ammo, table);
            e.mem.set_u32(table + 0x130, 0x00ab_1000);
            let mode = c.word(0);
            if mode >= 2 {
                e.mem.set_u32(ammo + 0xb0, 0x11);
                e.mem.set_u32(ammo + 0xbc, 0x22);
                e.mem.set_u32(ammo + 0xd4, 0x33);
                let next = e.mem.alloc(8);
                e.mem.set_u32(ammo + 0xd8, next);
                e.mem.set_u32(next, 0x44);
            }
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            for at in [
                0x0048_cd90,
                0x0047_8be0,
                0x0048_aa80,
                0x0047_b6a0,
                0x005b_5e40,
                0x0048_4ab0,
            ] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x00ab_1000, |_, _| 0x9000u32.into_ret());
            for (get, set, offset) in [
                (0x008d_80e0, 0x0050_2c90, 0xb0),
                (0x0097_ae90, 0x0050_2cb0, 0xbc),
            ] {
                e.register_double(get, move |e, a| e.mem.u32(a[0] + offset).into_ret());
                e.register_double(set, move |e, a| {
                    e.mem.set_u32(a[0] + offset, a[1]);
                    Ret::default()
                });
            }
            e.register_double(0x0048_4e60, |_, _| 0x8000u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], id | 0x0300_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                if mode == 2 { 0 } else { a[0] + 16 }.into_ret()
            });
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0092_3000, |_, a| (a[0] + 0xd4).into_ret());
            vec![ammo]
        })
        .goes_by_address(&[0x0047_b6a0])
        .run()
        .assert_same();
}

#[test]
fn ammunition_clone_removes_surplus_arrows_for_signed_counts() {
    Diff::new(entry!(0x0050_3820,ammunition::clone_3d(Ptr,u32,u8)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0050_ee50,
            0x005d_43c0,
            0x0041_8770,
            0x0043_d4d0,
            0x0050_39e0,
            0x0096_11e0,
            0x00c8_ecf0,
            0x0040_37b0,
            0x0043_8170,
            0x0043_81b0,
            0x0040_37d0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0xffff, 0, 1, 2, 3, 4]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let clone = e.mem.alloc(4);
            let owner = e.mem.alloc(4);
            let table = e.mem.alloc(0xec);
            e.mem.set_u32(clone, table);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 0x9c, 0x00ab_2000);
            e.mem.set_u32(table + 0xe8, 0x00ab_2100);
            let limit = e.mem.alloc(4);
            e.mem.set_u32(limit, 3);
            let count = c.word(1);
            let node: u32 = if c.word(2) == 0 { 0 } else { 0x9000 };
            let result = if c.word(0) == 0 { 0 } else { clone };
            e.register_double(0x0050_ee50, move |_, _| result.into_ret());
            e.register_double(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
            e.register_double(0x0041_8770, move |_, _| count.into_ret());
            e.register_double(0x0043_d4d0, move |_, _| limit.into_ret());
            e.register_double(0x0050_39e0, |_, _| 0x1234u32.into_ret());
            e.register_double(0x00ab_2000, move |_, _| node.into_ret());
            e.register_double(0x0096_11e0, move |_, _| owner.into_ret());
            for at in [0x00ab_2100, 0x00c8_ecf0, 0x0043_81b0, 0x0040_37d0] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0040_37b0, |_, a| a[0].into_ret());
            e.register_double(0x0040_6f60, |e, a| {
                e.mem.set_u32(a[0], a[2].wrapping_add(0x2000));
                Ret::default()
            });
            e.register_double(0x0043_8170, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            vec![0x4000, if c.word(0) == 1 { 0 } else { 0x5000 }, 0x101]
        })
        .run()
        .assert_same();
}

#[test]
fn ammunition_effect_text_preserves_double_precision_and_unknown_codes() {
    Diff::new(entry!(0x0059_a1e0, ammunition::effect_text(Ptr, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0040_6d30, 0x0040_3df0, 0x0075_9450])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, u32::MAX]),
        ])
        .setup(|e, c| {
            let effect = e.mem.alloc(0x30);
            e.mem.set_u32(effect + 0x28, c.word(0));
            let kind = c.word(1);
            e.register_double(0x0059_bb30, move |_, _| kind.into_ret());
            e.register_double(0x0040_3df0, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0040_6d30, |e, a| {
                e.mem.set_u8(a[0], a[2] as u8);
                0i32.into_ret()
            });
            e.register_double(0x0075_9450, |_, _| (-1.0000000001f64).into_ret());
            e.register_double(0x0040_6d00, |e, a| {
                assert_eq!(a.len(), 7);
                let symbol = e.mem.u8(a[4]);
                e.mem.set_u8(a[0], symbol);
                Ret::default()
            });
            vec![effect, e.mem.alloc(64), 64]
        })
        .goes_by_address(&[0x0059_bb30])
        .run()
        .assert_same();
}

use engine_typed::forms::caravan_load;

fn caravan_file(e: &mut Engine, kind: u32, tags: &'static [u32], mode: u32) -> Vec<u32> {
    let form = e.mem.alloc(0xc0);
    let file = e.mem.alloc(8);
    let table = e.mem.alloc(0x138);
    e.mem.set_u32(form, table);
    e.mem.set_u32(table + 0xe0, 0x00ab_3000);
    e.mem.set_u32(table + 0x134, 0x00ab_3100);
    if mode >= 2 {
        let list = e.mem.alloc(8);
        e.mem.set_u32(form + 0x24, list);
        if mode == 3 {
            e.mem.set_u32(list, 1);
        }
    }
    e.register_double(0x0047_2660, move |_, _| {
        if mode == 0 { 0 } else { kind | 0x100 }.into_ret()
    });
    e.register_double(0x0047_26b0, move |e, _| {
        tags.get(e.mem.u32(file) as usize)
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
    e.register_double(0x0047_26f0, move |e, _| {
        let index = e.mem.u32(file) + 1;
        e.mem.set_u32(file, index);
        (mode != 1 || index < tags.len() as u32).into_ret()
    });
    for at in [
        0x0048_5110,
        0x0048_4ab0,
        0x0048_7050,
        0x00ab_3000,
        0x00ab_3100,
        0x0048_92d0,
        0x0048_e3d0,
        0x0048_a7b0,
        0x0048_61f0,
        0x006e_cd40,
        0x0048_cd90,
        0x0047_a290,
        0x0040_3550,
        0x0048_5d50,
        0x0072_6c60,
        0x005a_e3d0,
        0x0050_3210,
    ] {
        e.register_double(at, |_, _| Ret::default());
    }
    e.register_double(0x0040_1660, |_, _| 12u32.into_ret());
    e.register_double(0x0040_3570, |_, _| 0x10003u32.into_ret());
    e.register_double(0x0040_1680, move |_, _| (mode & 1).into_ret());
    e.register_double(0x0048_39c0, |_, a| (a[0] + 0x100).into_ret());
    for at in [0x0047_27f0, 0x0047_2890] {
        e.register_double(at, move |e, a| {
            let id = e.mem.u32(file) + 0x200;
            e.mem.set_u32(a[1], id);
            true.into_ret()
        });
    }
    vec![form, file]
}

const RECORD_CALLS: &[u32] = &[
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0048_5110,
    0x0048_4ab0,
    0x0040_1660,
    0x0047_2890,
    0x0048_7050,
    0x0048_61f0,
    0x0047_27f0,
];

#[test]
fn caravan_card_reads_components_and_repeated_values() {
    Diff::new(entry!(0x0059_a800,caravan_load::load_card(Ptr,Ptr)->bool))
        .goes_by_address(RECORD_CALLS)
        .goes_by_address(&[
            0x0040_3570,
            0x006e_cd40,
            0x0048_cd90,
            0x0047_a290,
            0x0040_3550,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .goes_by_address(&[0x0048_92d0])
        .goes_by_address(&[0x0048_a7b0])
        .setup(|e, c| {
            caravan_file(
                e,
                0x73,
                &[
                    0x4449_4445,
                    0x444e_424f,
                    0x4c4c_5546,
                    0x4c44_4f4d,
                    0x5444_4f4d,
                    0x4444_4f4d,
                    0x4453_4f4d,
                    0x5344_4f4d,
                    0x4e4f_4349,
                    0x4f43_494d,
                    0x4952_4353,
                    0x4d41_4e59,
                    0x4d41_4e5a,
                    0x4154_4144,
                    0x3030_5854,
                    0x3130_5854,
                    0x5654_4e49,
                    u32::MAX,
                    0x5654_4e49,
                    0x5654_4e49,
                ],
                c.word(0),
            )
        })
        .goes_by_address(&[0x0048_e3d0])
        .run()
        .assert_same();
}

#[test]
fn caravan_deck_handles_null_empty_and_occupied_lists() {
    Diff::new(entry!(0x0059_bb50,caravan_load::load_deck(Ptr,Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(RECORD_CALLS)
        .goes_by_address(&[0x0040_1680, 0x0048_5d50, 0x0048_39c0, 0x0072_6c60])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            caravan_file(
                e,
                0x75,
                &[
                    0x4449_4445,
                    0x444e_424f,
                    0x4c4c_5546,
                    0x4154_4144,
                    u32::MAX,
                    0x4452_4143,
                ],
                c.word(0),
            )
        })
        .goes_by_address(&[0x0050_3210, 0x005a_e3d0])
        .run()
        .assert_same();
}

#[test]
fn money_loads_both_additional_models_and_sound_ids() {
    Diff::new(entry!(0x0059_b290,caravan_load::load_money(Ptr,Ptr)->bool))
        .goes_by_address(RECORD_CALLS)
        .goes_by_address(&[
            0x0040_3570,
            0x006e_cd40,
            0x0047_a290,
            0x0040_3550,
            0x0048_92d0,
            0x0048_a7b0,
            0x0048_e3d0,
            0x0048_93e0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let args = caravan_file(
                e,
                0x74,
                &[
                    0x4449_4445,
                    0x444e_424f,
                    0x4c4c_5546,
                    0x4c44_4f4d,
                    0x5444_4f4d,
                    0x4444_4f4d,
                    0x4453_4f4d,
                    0x5344_4f4d,
                    0x4e4f_4349,
                    0x4f43_494d,
                    0x4d41_4e59,
                    0x4d41_4e5a,
                    0x4154_4144,
                    u32::MAX,
                    0x3244_4f4d,
                    0x3344_4f4d,
                ],
                c.word(0),
            );
            let table = e.mem.alloc(0x1c);
            e.mem.set_u32(table + 0x18, 0x00ab_3200);
            e.mem.set_u32(args[0] + 0x8c, table);
            e.mem.set_u32(args[0] + 0xac, table);
            e.register_double(0x00ab_3200, |e, a| {
                e.mem.set_u32(a[0] + 4, e.mem.u32(a[1]));
                Ret::default()
            });
            e.register_double(0x0048_93e0, |_, _| Ret::default());
            args
        })
        .run()
        .assert_same();
}
