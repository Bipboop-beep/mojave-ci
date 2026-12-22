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
        .goes_by_address(&[0x0048_92d0])
        .goes_by_address(&[0x0048_a7b0])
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
        .goes_by_address(&[0x0048_e3d0])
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
        .goes_by_address(&[0x0048_e3d0])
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
        .goes_by_address(&[0x0048_e3d0])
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
        .goes_by_address(&[0x0048_e3d0])
        .run()
        .assert_same();
}

#[test]
fn climate_limits_textures_and_reports_new_weather_warnings() {
    Diff::new(entry!(0x0052_ac90,record_loaders::load_climate(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x0046_e8a0, 0x0043_b2b0, 0x0058_2940])
        .inputs(&[CASES])
        .goes_by_address(&[0x0048_92d0])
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
        .goes_by_address(&[0x0048_e3d0])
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
        .goes_by_address(&[0x0048_92d0])
        .goes_by_address(&[0x0048_a7b0])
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
use engine_core::typed::leaf::LEAVES;
use engine_typed::forms::factions;

#[test]
fn faction_change_flags_are_independent() {
    Diff::new(entry!(0x005f_d730, factions::load_changes(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 2, 0x8000_0000, 0x8000_0002, 0xffff_ffff])])
        .goes_by_address(&[
            0x0048_4da0,
            0x0048_ca90,
            0x0042_8110,
            0x0042_80f0,
            0x0086_4980,
        ])
        .setup(|e, c| {
            let form = e.mem.alloc(0x50);
            let buffer = e.mem.alloc(4);
            let flags = c.word(0);
            for addr in [0x0048_4da0, 0x0048_ca90] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0042_8110, move |e, a| {
                e.mem.set_u32(a[1], flags);
                a[1].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| {
                (0x100 | u32::from(e.mem.u32(a[0]) & a[1] != 0)).into_ret()
            });
            e.register_double(0x0086_4980, |e, a| {
                assert_eq!(a[2], 4);
                let value = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], value);
                e.mem.set_u32(a[1], value);
                Ret::default()
            });
            vec![form, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn faction_reciprocal_reactions_report_then_repair() {
    Diff::new(entry!(0x005f_d850, factions::check_reactions()))
        .family(&LEAVES)
        .goes_by_address(&[0x0087_1a30, 0x0040_1170, 0x0048_c1b0, 0x005f_d430])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011c_3f2c, 4);
            e.set_global::<u32>(0x011c_3f2c, 0x3000);
            let head = e.mem.alloc(16);
            let link = e.mem.alloc(16);
            let reaction = e.mem.alloc(12);
            let form = e.mem.alloc(0x50);
            let other = e.mem.alloc(0x50);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(head + 4, head + 8);
            e.mem.set_u32(head + 8, if mode == 1 { 0 } else { form });
            e.mem.set_u32(link + 4, link + 8);
            e.mem
                .set_u32(link + 8, if mode == 2 { 0 } else { reaction });
            e.mem.set_u32(reaction, if mode == 3 { 0 } else { other });
            e.mem.set_u32(
                reaction + 8,
                match mode {
                    4 => 1,
                    5 => 2,
                    _ => 3,
                },
            );
            e.mem.set_u32(form, table);
            e.mem.set_u32(other, table);
            e.mem.set_u32(form + 12, 0x1234);
            e.mem.set_u32(other + 12, 0x5678);
            e.mem.set_u32(table + 0x130, 0x00ab_8010);
            e.register_double(0x00ab_8010, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0087_1a30, move |_, _| {
                if mode == 0 { 0 } else { head }.into_ret()
            });
            e.register_double(0x0071_7e50, move |_, _| link.into_ret());
            e.register_double(0x0040_1170, move |_, _| {
                match mode {
                    6 => 7u32,
                    7 => 0x108,
                    _ => 8,
                }
                .into_ret()
            });
            e.register_double(0x0048_c1b0, move |_, _| {
                match mode {
                    8 => 2u32,
                    9 => 3,
                    _ => 1,
                }
                .into_ret()
            });
            e.register_double(0x005b_5e40, |_, a| {
                assert_eq!(a.len(), 13);
                Ret::default()
            });
            e.register_double(0x005f_d430, move |e, a| {
                assert_eq!(a, &[other, form, 3]);
                e.mem.set_u32(other + 0x24, a[2]);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}
const RANK_CALLS: &[u32] = &[0x00ec_43fb, 0x006a_9540, 0x009e_32d0, 0x005a_8080];
fn rank_world(e: &mut Engine, mode: u32) -> Vec<u32> {
    let form = e.mem.alloc(0x50);
    let source = e.mem.alloc(0x50);
    let table = e.mem.alloc(16);
    e.mem.set_u32(table + 8, 0x00ab_8020);
    e.mem.set_u32(table + 12, 0x00ab_8024);
    e.register_double(0x00ab_8020, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(0x00ab_8024, move |_, _| {
        (0x100 | u32::from(mode == 9)).into_ret()
    });
    for owner in [form, source] {
        let first = owner + 0x3c;
        let second = e.mem.alloc(8);
        if mode == 4 || (mode == 5 && owner == source) {
            continue;
        }
        if mode != 6 || owner != form {
            e.mem.set_u32(first + 4, second);
        }
        for node in [first, second] {
            let rank = e.mem.alloc(0x1c);
            e.mem.set_u32(node, rank);
            e.mem.set_u32(rank, 0x1200);
            e.mem.set_u32(rank + 8, 0x1300);
            e.mem.set_u32(rank + 16, table);
        }
    }
    e.register_double(0x00ec_43fb, move |_, _| {
        if mode == 0 { 0 } else { source }.into_ret()
    });
    e.register_double(0x006a_9540, |_, a| (a[0] + 0x34).into_ret());
    e.register_double(0x009e_32d0, move |_, _| u32::from(mode == 3).into_ret());
    e.register_double(0x005a_8080, |_, a| (a[0] + 0x3c).into_ret());
    vec![form, source + 4]
}
#[test]
fn faction_compare_rank_lengths_titles_and_insignia() {
    Diff::new(entry!(0x005f_d000,factions::different(Ptr,Ptr)->bool))
        .family(&LEAVES)
        .goes_by_address(RANK_CALLS)
        .goes_by_address(&[0x0048_5270, 0x00ec_4835, 0x0040_48e0, 0x0040_8a80])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(|e, c| {
            let mode = c.word(0);
            let args = rank_world(e, mode);
            let first = e.mem.u32(args[0] + 0x3c);
            e.register_double(0x0048_5270, move |_, _| {
                (0x100 | u32::from(mode == 1)).into_ret()
            });
            e.register_double(0x00ec_4835, move |_, _| u32::from(mode == 2).into_ret());
            e.register_double(0x0040_48e0, move |_, a| {
                if mode == 11 {
                    0u32
                } else if mode == 7 && a[0] == first {
                    2
                } else {
                    4
                }
                .into_ret()
            });
            e.register_double(0x0040_8a80, move |_, a| {
                u32::from(mode == 8 && a[0] == first + 8).into_ret()
            });
            args
        })
        .run()
        .assert_same();
}
#[test]
fn faction_copy_uses_original_form_and_distinct_rank_nodes() {
    Diff::new(entry!(0x005f_d210, factions::copy_faction(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(RANK_CALLS)
        .goes_by_address(&[
            0x0048_51b0,
            0x0040_1460,
            0x0040_e500,
            0x005f_c860,
            0x0040_1000,
            0x005f_cf10,
            0x0040_37f0,
            0x0090_5820,
        ])
        .inputs(&[Input::Of(&[0, 4, 6, 10])])
        .setup(|e, c| {
            let args = rank_world(e, c.word(0));
            let original = args[1];
            let first = e.mem.u32(args[0] + 0x3c);
            let table = if first == 0 { 0 } else { e.mem.u32(first + 16) };
            e.register_double(0x0048_51b0, move |_, a| {
                assert_eq!(a[1], original);
                Ret::default()
            });
            e.register_double(0x0040_1460, |_, a| a[0].into_ret());
            e.register_double(0x0040_e500, |e, a| {
                e.mem.set_u32(a[0] + 0x38, a[1]);
                Ret::default()
            });
            e.register_double(0x005f_c860, |_, _| Ret::default());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x005f_cf10, move |e, a| {
                e.mem.set_u32(a[0] + 16, table);
                a[0].into_ret()
            });
            e.register_double(0x0040_37f0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                true.into_ret()
            });
            e.register_double(0x0090_5820, |e, a| {
                let rank = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], rank);
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();
}

use engine_typed::forms::climate_flora;

#[test]
fn climate_default_weather_success_and_failed_cast() {
    const CALLS: &[u32] = &[
        0x0048_9100,
        0x0052_b260,
        0x0052_b2c0,
        0x0052_ac50,
        0x0047_0470,
        0x0040_1000,
        0x0082_4340,
        0x0048_39c0,
        0x00ec_43fb,
        0x0040_1030,
    ];
    Diff::new(entry!(0x0052_b0f0, climate_flora::default_climate(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        // Both implementations write through the null entry if allocation fails.
        .expect_stops(|c| c.word(0) == 0)
        .goes_by_address(CALLS)
        .setup(|e, c| {
            let mode = c.word(0);
            let form = e.mem.alloc(0x60);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(form + 0x18, table);
            e.mem.set_u32(table + 0x18, 0x00ab_8050);
            for a in [
                0x00ab_8050,
                0x0048_9100,
                0x0052_b260,
                0x0052_b2c0,
                0x0052_ac50,
                0x0047_0470,
                0x0040_1030,
                0x005b_5e40,
            ] {
                e.register_double(a, |_, _| Ret::default());
            }
            e.register_double(0x0040_1000, move |e, a| {
                if mode == 0 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register_double(0x0082_4340, |_, a| a[0].into_ret());
            e.register_double(0x0048_39c0, |_, a| {
                assert_eq!(a[0], 0x15e);
                0x3456u32.into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 2 { a[0] } else { 0 }.into_ret()
            });
            e.register_double(0x005a_e3d0, |e, a| {
                let entry = e.mem.u32(a[1]);
                assert_eq!(e.mem.u32(entry + 4), 100);
                e.mem.set_u32(a[0], entry);
                Ret::default()
            });
            vec![form]
        })
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}
#[test]
fn flora_comparison_adjusts_cast_and_tests_low_byte() {
    Diff::new(entry!(0x0050_89d0,climate_flora::flora_differs(Ptr,Ptr)->bool))
        .inputs(&[Input::Of(&[0, 0x100, 0x101])])
        .goes_by_address(&[0x00ec_43fb, 0x0048_5270])
        .setup(|e, c| {
            let answer = c.word(0);
            e.register_double(0x00ec_43fb, move |_, _| {
                if answer == 0 { 0u32 } else { 0x9900 }.into_ret()
            });
            e.register_double(0x0048_5270, move |_, a| {
                assert_eq!(a[1], 0x990c);
                answer.into_ret()
            });
            vec![0x4000, 0x5000]
        })
        .run()
        .assert_same();
}
#[test]
fn flora_harvest_roll_script_allocation_and_player_messages() {
    const CALLS: &[u32] = &[
        0x00ec_43fb,
        0x0050_8d70,
        0x0086_7ca0,
        0x0050_8d90,
        0x0048_7f50,
        0x0048_26d0,
        0x0040_1000,
        0x0041_0360,
        0x0041_9ad0,
        0x0041_8800,
        0x0041_9ed0,
        0x005a_bf60,
        0x0041_9f80,
        0x0055_a2f0,
        0x0041_8830,
        0x005a_c1e0,
        0x0040_37b0,
        0x0040_8da0,
        0x0040_3df0,
        0x0040_6f60,
        0x0041_a250,
        0x0045_3a70,
        0x00ad_7550,
        0x0041_8900,
        0x0048_3710,
        0x0040_37d0,
        0x0070_6f30,
        0x0048_4580,
    ];
    Diff::new(entry!(0x0050_8a40,climate_flora::harvest(Ptr,u32,u32,u32,u32,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011d_ea3c, 4);
            e.map(0x0101_62c0, 4);
            let plant = e.mem.alloc(0x90) + 12;
            let actor = e.mem.alloc(0x40);
            let table = e.mem.alloc(0x194);
            e.mem.set_u32(actor, table);
            e.mem.set_u32(table + 0x190, 0x00ab_8060);
            e.mem.set_u32(plant - 8, if mode == 3 { 0 } else { 0x5560 });
            e.mem
                .set_u32(0x011d_ea3c, if matches!(mode, 6 | 13) { 0 } else { actor });
            e.mem.set_u32(0x0101_62c0, 0x7f80_1234);
            for a in [
                0x00ab_8060,
                0x0057_4fa0,
                0x0041_9ad0,
                0x0040_37b0,
                0x0041_a250,
                0x0041_8900,
                0x0048_3710,
                0x0040_37d0,
                0x0070_6f30,
                0x00ad_8830,
            ] {
                e.register_double(a, |_, _| Ret::default());
            }
            e.register_double(0x00ec_43fb, move |_, _| {
                if mode == 1 { 0 } else { actor }.into_ret()
            });
            e.register_double(0x0050_8d70, move |_, _| {
                (0x100 | u32::from(matches!(mode, 2 | 13))).into_ret()
            });
            e.register_double(0x0086_7ca0, |_, _| 2u32.into_ret());
            e.register_double(0x0050_8d90, move |_, _| {
                if mode == 4 { 0x100u32 } else { 0x132 }.into_ret()
            });
            e.register_double(0x0048_7f50, move |_, _| {
                if mode == 5 { 150u32 } else { 149 }.into_ret()
            });
            e.register_double(0x0048_26d0, move |_, _| {
                if mode < 8 { 0u32 } else { 0x8822 }.into_ret()
            });
            e.register_double(0x0040_1000, move |e, a| {
                if mode == 8 || (mode == 10 && a[0] == 0x68) {
                    0
                } else {
                    e.mem.alloc(a[0])
                }
                .into_ret()
            });
            e.register_double(0x0041_0360, |_, a| a[0].into_ret());
            e.register_double(0x0041_8800, move |e, a| {
                if mode == 9 { 0x99 } else { e.mem.u32(a[0]) }.into_ret()
            });
            e.register_double(0x0041_9ed0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x005a_bf60, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0041_9f80, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register_double(0x0055_a2f0, |_, a| a[0].into_ret());
            e.register_double(0x0041_8830, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register_double(0x005a_c1e0, |_, a| {
                assert_eq!(a[2], 0x8826);
                true.into_ret()
            });
            e.register_double(0x0040_8da0, |_, _| 0x2200u32.into_ret());
            e.register_double(0x0040_3df0, |_, a| a[0].into_ret());
            e.register_double(0x0040_6f60, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret::default()
            });
            e.register_double(0x0070_52f0, |_, a| {
                assert_eq!(a[4], 0x7fc0_1234);
                Ret::default()
            });
            e.register_double(0x0045_3a70, |_, _| 0x7880u32.into_ret());
            e.register_double(0x00ad_7550, |_, a| a[1].into_ret());
            e.register_double(0x0048_4580, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![
                plant,
                if mode == 0 { 0 } else { e.mem.alloc(8) },
                actor,
                1,
                2,
                3,
            ]
        })
        .goes_by_address(&[0x00ad_8830])
        .goes_by_address(&[0x0057_4fa0])
        .run()
        .assert_same();
}

#[test]
fn reputation_load_reads_icons_and_endian_sensitive_amount() {
    Diff::new(entry!(0x0061_6290,record_loaders::load_reputation(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x0048_e3d0, 0x0047_a290, 0x0050_3210])
        .inputs(&[CASES])
        .setup(|e, c| {
            let args = record(
                e,
                0,
                c.word(0),
                &[
                    b"EDID", b"OBND", b"FULL", b"ICON", b"MICO", b"DATA", b"????",
                ],
            );
            e.register_double(0x0047_a290, |_, _| Ret::default());
            e.register_double(0x0050_3210, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();
}

#[test]
fn skill_data_swaps_all_five_words_in_order() {
    Diff::new(entry!(0x0061_80a0, record_loaders::swap_skill(Ptr)))
        .goes_by_address(&[0x0040_1080])
        .setup(|e, _| {
            let data = e.mem.alloc(20);
            for i in 0..5 {
                e.mem.set_u32(data + i * 4, 0xabc00000 + i);
            }
            e.register_double(0x0040_1080, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                Ret::default()
            });
            vec![data]
        })
        .run()
        .assert_same();
}
#[test]
fn skill_record_checks_type_and_routes_all_four_rank_descriptions() {
    Diff::new(entry!(0x0061_8130,record_loaders::load_skill(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x0048_e3d0, 0x0048_2d50, 0x0061_80a0, 0x0040_1080])
        .inputs(&[CASES])
        .setup(|e, c| {
            let args = record(
                e,
                0xf,
                c.word(0),
                &[
                    b"EDID", b"OBND", b"DESC", b"ICON", b"DATA", b"ANAM", b"JNAM", b"ENAM",
                    b"MNAM", b"FULL",
                ],
            );
            e.register_double(0x0048_2d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register_double(0x0040_1080, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();
}
#[test]
fn script_chunk_uses_the_attached_form_id_or_emits_nothing() {
    Diff::new(entry!(0x0048_cca0, record_loaders::save_script(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0048_5910])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let script = e.mem.alloc(16);
            let owner = e.mem.alloc(12);
            e.mem.set_u32(script + 12, 0xff123456);
            if c.word(0) != 0 {
                e.mem.set_u32(owner + 4, script)
            }
            e.register_double(0x0048_5910, move |e, a| {
                e.mem.set_u32(owner, a[0]);
                e.mem.set_u32(owner + 8, a[1]);
                Ret::default()
            });
            vec![owner]
        })
        .run()
        .assert_same();
}

use engine_typed::forms::tes_sounds;
#[test]
fn brush_sound_uses_walk_without_player_and_prioritizes_sneaking() {
    Diff::new(entry!(0x005e_2a70,tes_sounds::pass_through(i32)->u32))
        .goes_by_address(&[
            0x0049_97b0,
            0x0088_4730,
            0x005e_2b50,
            0x0040_6d00,
            0x0046_16c0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, u32::MAX])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011d_e000, 4096);
            e.map(0x011c_3000, 4096);
            e.set_global(0x011d_ea3c, mode);
            e.set_global(0x011c_3f2c, 0x4000u32);
            e.register_double(0x0049_97b0, move |_, _| {
                (0x100 | u32::from(mode == 3)).into_ret()
            });
            e.register_double(0x0088_4730, move |_, _| (mode >= 2).into_ret());
            e.register_double(0x005e_2b50, |_, a| a[0].wrapping_add(10).into_ret());
            e.register_double(0x0040_6d00, |e, a| {
                e.mem
                    .set_u32(a[0], a[3] ^ a.get(4).copied().unwrap_or_default());
                Ret::default()
            });
            e.register_double(0x0046_16c0, |e, a| e.mem.u32(a[1]).into_ret());
            vec![c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn sound_comparison_skips_padding_and_defers_component_checks_until_fields_match() {
    Diff::new(entry!(0x005e_2d90,tes_sounds::differs(Ptr,u32)->bool))
        .goes_by_address(&[0x00ec_43fb, 0x0048_5270])
        .inputs(&[
            Input::Of(&[
                0, 1, 0x44, 0x45, 0x46, 0x47, 0x48, 0x4c, 0x4f, 0x50, 0x59, 0x5a, 0x5c, 0x60, 0x67,
                0x68,
            ]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let a = e.mem.alloc(112);
            let b = e.mem.alloc(112);
            let offset = c.word(0);
            let result = c.word(1);
            e.mem.set_u8(b + offset, 0x80);
            e.register_double(0x00ec_43fb, move |_, a| {
                if offset == 0 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x0048_5270, move |_, _| (0x100 | result).into_ret());
            vec![a, b]
        })
        .run()
        .assert_same();
}
#[test]
fn sound_output_reads_the_swap_flag_on_both_sides_of_the_data_chunk() {
    Diff::new(entry!(0x005e_2fa0, tes_sounds::save_sound(Ptr)))
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_cea0,
            0x0048_58f0,
            0x0040_1500,
            0x005e_3020,
            0x0048_5990,
            0x0048_5680,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let mode = c.word(0);
            let sound = e.mem.alloc(128);
            e.mem.set_u8(sound + 104, 0xfd);
            e.mem.set_u32(sound + 72, 0x12345678);
            for addr in [0x0048_55a0, 0x0048_cea0, 0x0048_58f0, 0x0048_5680] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0040_1500, move |e, _| {
                (mode == 1 || mode == 2 && e.mem.u32(sound + 108) == 0).into_ret()
            });
            e.register_double(0x005e_3020, |e, a| {
                e.mem.set_u32(a[0] + 4, e.mem.u32(a[0] + 4).swap_bytes());
                Ret::default()
            });
            e.register_double(0x0048_5990, move |e, a| {
                e.mem.set_u32(sound + 108, e.mem.u32(a[1] + 4));
                Ret::default()
            });
            vec![sound]
        })
        .run()
        .assert_same();
}
#[test]
fn sound_input_preserves_legacy_padding_and_replaces_only_the_default_curve() {
    Diff::new(entry!(0x005e_3160,tes_sounds::load_sound(Ptr,Ptr)->bool))
        .goes_by_address(COMMON)
        .goes_by_address(&[0x005e_3020, 0x005e_3510, 0x0040_7a90])
        .inputs(&[CASES])
        .setup(|e, c| {
            let mode = c.word(0);
            let args = record(
                e,
                13,
                mode,
                &[
                    b"EDID", b"OBND", b"FNAM", b"SNDD", b"SNDX", b"ANAM", b"RNAM", b"GNAM",
                    b"HNAM", b"????",
                ],
            );
            let table = e.mem.alloc(20);
            e.mem.set_u32(args[0] + 48, table);
            e.mem.set_u32(table + 16, 0xef000010);
            e.register_double(0xef000010, |_, _| Ret::default());
            e.register_double(0x0048_61f0, move |e, a| {
                for i in 0..a[3] {
                    e.mem.set_u8(a[2] + i, (i + a[3]) as u8)
                }
                if a[3] == 10 && mode < 5 {
                    for (i, value) in [100u16, 75, 50, 25, 0].into_iter().enumerate() {
                        e.mem.set_u16(
                            a[2] + 2 * i as u32,
                            if mode & 1 == 0 {
                                value
                            } else {
                                value.swap_bytes()
                            },
                        );
                    }
                }
                Ret::default()
            });
            e.register_double(0x0040_7a90, |e, a| {
                e.mem.set_u16(a[0], e.mem.u16(a[0]).swap_bytes());
                Ret::default()
            });
            for addr in [0x005e_3020, 0x005e_3510] {
                e.register_double(addr, |e, a| {
                    e.mem.set_u32(a[0] + 4, e.mem.u32(a[0] + 4).swap_bytes());
                    Ret::default()
                });
            }
            args
        })
        .run()
        .assert_same();
}
#[test]
fn texture_chunk_preserves_null_empty_and_single_prefix_semantics() {
    const PATHS: &[&[u8]] = &[
        b"",
        b"\0",
        b"\\\0",
        b"plain.dds\0",
        b"\\\\nested.dds\0",
        b"\\0123456789abcdef.dds\0",
    ];
    Diff::new(entry!(0x0048_e3d0, record_loaders::load_texture(Ptr, Ptr)))
        .goes_by_address(&[0x0040_1660, 0x0047_2890, 0x00ec_6130, 0x0048_9100])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let path = PATHS[c.word(0) as usize];
            let texture = e.mem.alloc(32);
            let file = e.mem.alloc(8);
            e.register_double(0x0040_1660, move |_, _| (path.len() as u32).into_ret());
            e.register_double(0x0047_2890, move |e, a| {
                assert_eq!(a[2], 0);
                e.mem.write(a[1], path);
                true.into_ret()
            });
            e.register_double(0x00ec_6130, |e, a| {
                let mut n = 0u32;
                while e.mem.u8(a[0] + n) != 0 {
                    n += 1;
                }
                n.into_ret()
            });
            e.register_double(0x0048_9100, move |e, a| {
                if a[1] == 0 {
                    assert!(path.is_empty());
                    e.mem.set_u32(a[0], u32::MAX);
                } else {
                    let expected = path.strip_prefix(b"\\").unwrap_or(path);
                    let actual = e.mem.bytes(a[1], expected.len() as u32);
                    assert_eq!(actual, expected);
                    e.mem.write(a[0], &actual);
                }
                Ret::default()
            });
            vec![
                if c.word(1) & 1 != 0 { texture } else { 0 },
                if c.word(1) & 2 != 0 { file } else { 0 },
            ]
        })
        .run()
        .assert_same();
}
