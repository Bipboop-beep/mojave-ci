use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::record_loaders;

const COMMON: &[u32] = &[
    0x0047_2660,
    0x0048_5110,
    0x0048_4ab0,
    0x0047_26b0,
    0x0047_26f0,
    0x0040_1660,
    0x0047_2890,
    0x0048_7050,
    0x0048_61f0,
    0x0040_1680,
    0x0047_27f0,
];
const CASES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6]);
fn record(e: &mut Engine, kind: u32, case: u32, tags: &'static [&'static [u8; 4]]) -> Vec<u32> {
    let form = e.mem.alloc(0x230);
    let file = e.mem.alloc(16);
    let table = e.mem.alloc(0x138);
    e.mem.set_u32(form, table);
    for slot in [0x18u32, 0xe0, 0x130, 0x134] {
        let at = 0x00ab_8000 + slot;
        e.mem.set_u32(table + slot, at);
        e.register_double(at, |_, _| 0x7000u32.into_ret());
    }
    if kind == 0x6d {
        for offset in [0x24, 0x44, 0x104, 0x124, 0x144] {
            e.mem.set_u32(form + offset, table);
        }
    }
    e.register_double(0x0047_2660, move |_, _| {
        match case {
            0 => 0,
            1 => kind | 0x100,
            _ => kind,
        }
        .into_ret()
    });
    e.register_double(0x0047_26b0, move |e, _| {
        tags.get(e.mem.u32(file) as usize)
            .map_or(0, |t| u32::from_le_bytes(**t))
            .into_ret()
    });
    e.register_double(0x0047_26f0, move |e, _| {
        let index = e.mem.u32(file) + 1;
        e.mem.set_u32(file, index);
        (case % 2 == 0 || index < tags.len() as u32).into_ret()
    });
    let size = [0u32, 16, 24, 28, 32, 18, 24][case as usize];
    e.register_double(0x0040_1660, move |_, _| size.into_ret());
    e.register_double(0x0040_1680, move |_, _| (case & 1).into_ret());
    e.register_double(0x0047_27f0, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        true.into_ret()
    });
    e.register_double(0x0047_2890, |e, a| {
        if matches!(a[2], 24 | 28) {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, i as u8 + 1);
            }
        }
        true.into_ret()
    });
    e.register_double(0x0048_61f0, |e, a| {
        for i in 0..a[3] {
            e.mem.set_u8(a[2] + i, 0x80 + i as u8);
        }
        Ret::default()
    });
    for at in [
        0x0048_5110,
        0x0048_4ab0,
        0x0048_7050,
        0x0048_92d0,
        0x0048_e3d0,
        0x005b_5e40,
    ] {
        e.register_double(at, |_, _| Ret::default());
    }
    vec![form, file]
}

#[test]
fn casino_chip_components_and_aligned_swaps() {
    const PARTS: &[u32] = &[
        0x0040_37f0,
        0x0047_81e0,
        0x0047_a290,
        0x006e_cd40,
        0x0040_3550,
    ];
    Diff::new(entry!(0x0050_3ef0,record_loaders::load_chips(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(PARTS)
        .goes_by_address(&[0x0040_3570])
        .inputs(&[CASES])
        .setup(|e, c| {
            for &at in PARTS {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0040_3570, |_, _| 0x10007u32.into_ret());
            e.register_double(0x0048_a7b0, |_, a| {
                assert_eq!(a[3], 7);
                Ret::default()
            });
            record(
                e,
                0x6c,
                c.word(0),
                &[
                    b"EDID", b"ONAM", b"MOSD", b"MODD", b"MODL", b"MODT", b"OBND", b"DEST",
                    b"DSTD", b"FULL", b"MICO", b"YNAM", b"ZNAM", b"ICON", b"MODS", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn casino_model_and_icon_indices_advance_independently() {
    Diff::new(entry!(0x0050_48d0,record_loaders::load_casino(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x0048_93e0, 0x004f_aaa0])
        .inputs(&[CASES])
        .setup(|e, c| {
            e.register_double(0x0048_93e0, |_, _| Ret::default());
            e.register_double(0x004f_aaa0, |_, _| Ret::default());
            record(
                e,
                0x6d,
                c.word(0),
                &[
                    b"EDID", b"OBND", b"MODL", b"MOD3", b"MOD2", b"ICO2", b"MOD4", b"DATA",
                    b"FULL", b"ICON", b"MODL", b"ICON", b"ICO2", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn challenge_loads_linked_forms_and_swaps_data() {
    const LINKED: &[u32] = &[
        0x005f_5480,
        0x0048_2d50,
        0x006e_cd40,
        0x0048_cd90,
        0x004f_ebb0,
        0x0044_2a80,
        0x0047_a290,
    ];
    Diff::new(entry!(0x005f_51a0,record_loaders::load_challenge(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(LINKED)
        .inputs(&[CASES])
        .setup(|e, c| {
            for &at in LINKED {
                e.register_double(at, |_, _| Ret::default());
            }
            record(
                e,
                0,
                c.word(0),
                &[
                    b"FULL", b"EDID", b"DATA", b"DESC", b"OBND", b"SCRI", b"ICON", b"SNAM",
                    b"XNAM", b"MICO", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn class_accepts_old_and_current_component_layouts() {
    Diff::new(entry!(0x005f_6930,record_loaders::load_class(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[
            0x0048_6620,
            0x005f_68d0,
            0x005f_6c90,
            0x0048_2d50,
            0x0048_0130,
            0x005f_6e20,
        ])
        .inputs(&[CASES])
        .setup(|e, c| {
            let case = c.word(0);
            for at in [0x005f_68d0, 0x005f_6c90, 0x0048_2d50, 0x0048_0130] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0048_6620, move |_, _| {
                match case {
                    2 => 0u32,
                    4 => 8,
                    6 => 4,
                    _ => 0,
                }
                .into_ret()
            });
            e.register_double(0x005f_6e20, move |_, _| (case & 1).into_ret());
            record(
                e,
                7,
                case,
                &[
                    b"OBND", b"DATA", b"DESC", b"EDID", b"FULL", b"ICON", b"ATTR", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}

#[test]
fn climate_limits_textures_and_reports_new_weather_warnings() {
    Diff::new(entry!(0x0052_ac90,record_loaders::load_climate(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x0046_e8a0, 0x0043_b2b0])
        .inputs(&[CASES])
        .setup(|e, c| {
            let args = record(
                e,
                0x36,
                c.word(0),
                &[
                    b"TNAM", b"WLST", b"FNAM", b"GNAM", b"HNAM", b"PNAM", b"EDID", b"OBND", b"MODL",
                ],
            );
            let counter = args[1] + 4;
            let case = c.word(0);
            e.register_double(0x0046_e8a0, move |e, _| e.mem.u32(counter).into_ret());
            e.register_double(0x0043_b2b0, |_, _| Ret::default());
            e.register_double(0x0058_2940, move |e, _| {
                e.mem.set_u32(counter, case % 2);
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();
}

#[test]
fn description_cache_hook_and_file_lookup() {
    Diff::new(entry!(
        0x0048_2f40,
        record_loaders::load_description(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[
        0x0040_48e0,
        0x0040_37f0,
        0x0048_4e60,
        0x0047_39b0,
        0x0047_23a0,
        0x0047_2660,
        0x0040_1170,
        0x0047_26b0,
        0x0040_1660,
        0x0047_2890,
        0x0048_3080,
        0x0047_26f0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, c| {
        use engine_core::extend::Hook;
        let mode = c.word(0);
        let desc = e.mem.alloc(12);
        let form = e.mem.alloc(16);
        let file = e.mem.alloc(8);
        e.map(0x011c_5490, 16);
        e.map(0x0118_7000, 0x1000);
        e.mem.set_u8(0x0118_7000 + 12 * 0x103, 7);
        e.mem.set_u32(desc + 4, if mode == 5 { 0 } else { 0x40 });
        e.mem.set_u32(desc + 8, mode);
        if mode == 1 {
            e.mem.set_u32(0x011c_5490, desc);
        }
        if mode == 2 || mode == 3 {
            e.add_hook_user(Hook::GetDescription, true);
        }
        e.on_site_for_test(0x0048_2f7f, |e, a| {
            assert_eq!(a[0], e.mem.u32(0x011c_5490));
            let mode = e.mem.u32(a[0] + 8);
            assert!(matches!(mode, 2 | 3));
            (mode == 2).then_some(0)
        });
        e.register_double(0x0040_48e0, |_, _| 5u32.into_ret());
        e.register_double(0x0040_37f0, |_, _| true.into_ret());
        e.register_double(0x0048_4e60, move |_, _| {
            if mode == 4 { 0 } else { file }.into_ret()
        });
        e.register_double(0x0047_39b0, move |e, _| {
            e.mem.set_u32(desc + 4, 0x44);
            file.into_ret()
        });
        e.register_double(0x0047_23a0, move |_, a| {
            assert_eq!(a[1], 0x44);
            (mode != 6).into_ret()
        });
        e.register_double(0x0047_2660, move |_, _| {
            if mode == 7 { 0u32 } else { 0x107 }.into_ret()
        });
        e.register_double(0x0040_1170, |_, _| 0x103u32.into_ret());
        e.register_double(0x0047_26b0, move |e, _| e.mem.u32(file).into_ret());
        e.register_double(0x0047_26f0, move |e, _| {
            e.mem.set_u32(file, 1);
            (mode != 8).into_ret()
        });
        e.register_double(0x0040_1660, |_, _| 12u32.into_ret());
        e.register_double(0x0047_2890, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            true.into_ret()
        });
        e.register_double(0x0048_3080, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(0x011c_5498, v);
            Ret::default()
        });
        vec![
            desc,
            if mode == 0 { 0 } else { form },
            if mode == 10 { 0 } else { 1 },
        ]
    })
    .run()
    .assert_same();
}
#[test]
fn flora_script_texture_and_produce_components() {
    const PARTS: &[u32] = &[0x0047_81e0, 0x006e_cd40, 0x0048_cd90, 0x0048_b670];
    Diff::new(entry!(0x0050_8610,record_loaders::load_flora(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(PARTS)
        .goes_by_address(&[0x0040_3570])
        .inputs(&[Input::Of(&[1, 2, 3, 4, 5])])
        .setup(|e, c| {
            for &at in PARTS {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0040_3570, |_, _| 0x10007u32.into_ret());
            e.register_double(0x0048_a7b0, |_, a| {
                assert_eq!(a[3], 7);
                Ret::default()
            });
            record(
                e,
                0,
                c.word(0),
                &[
                    b"EDID", b"OBND", b"FULL", b"MOSD", b"MODD", b"MODL", b"MODT", b"MODS",
                    b"SCRI", b"DEST", b"DSTD", b"PFIG", b"PFPC", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}
