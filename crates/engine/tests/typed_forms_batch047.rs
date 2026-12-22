use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::{idle_order, record_loaders};

#[test]
fn furniture_marker_bounds() {
    Diff::new(entry!(0x0050_9450,record_loaders::marker_enabled(Ptr,u32)->bool))
        .inputs(&[Input::Of(&[0, 1, 2, 30, 31, 32, 33, u32::MAX])])
        .setup(|e, c| {
            let form = e.mem.alloc(0x94);
            e.mem.set_u32(form + 0x90, 0x8000_0005);
            vec![form, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn health_component_full_form_type_and_null() {
    Diff::new(entry!(0x0048_72e0,record_loaders::health_component(Ptr)->u32))
        .goes_by_address(&[0x0040_1170])
        .inputs(&[Input::Of(&[0, 1, 0x18, 0x28, 0x2a, 0x2b, 0x118, 0x128])])
        .setup(|e, c| {
            let kind = c.word(0);
            e.register_double(0x0040_1170, move |_, _| kind.into_ret());
            vec![if kind == 0 { 0 } else { e.mem.alloc(0xc0) }]
        })
        .run()
        .assert_same();
}
const CALLS: &[u32] = &[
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
const MODES: Input = Input::Of(&[0, 1, 2, 3, 4, 5]);
fn stream(e: &mut Engine, mode: u32, kind: u32, tags: &'static [&'static [u8; 4]]) -> Vec<u32> {
    let form = e.mem.alloc(0xc0);
    let file = e.mem.alloc(8);
    let table = e.mem.alloc(0x138);
    e.mem.set_u32(form, table);
    for slot in [0x134, 0xe0, 0x130] {
        e.mem.set_u32(table + slot, 0x00ab_2100);
    }
    for addr in [
        0x00ab_2100,
        0x0048_5110,
        0x0048_4ab0,
        0x0048_7050,
        0x0048_92d0,
        0x0048_e3d0,
        0x0048_61f0,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0047_2660, move |_, _| {
        match mode {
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
        let i = e.mem.u32(file) + 1;
        e.mem.set_u32(file, i);
        (mode & 1 == 0 || i < tags.len() as u32).into_ret()
    });
    e.register_double(0x0040_1660, move |_, _| {
        [16u32, 17, 0x94, 0x97, 0x98, 0xa0][mode as usize].into_ret()
    });
    e.register_double(0x0040_1680, move |_, _| (mode & 1).into_ret());
    e.register_double(0x0047_27f0, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        true.into_ret()
    });
    e.register_double(0x0047_2890, |e, a| {
        for i in 0..a[2].min(8) {
            e.mem.set_u8(a[1] + i, i as u8 + 1);
        }
        true.into_ret()
    });
    vec![form, file]
}
#[test]
fn hair_load_accepts_only_exact_type() {
    Diff::new(entry!(0x005f_dcb0,record_loaders::load_hair(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .inputs(&[MODES])
        .goes_by_address(&[0x0048_92d0])
        .setup(|e, c| {
            stream(
                e,
                c.word(0),
                10,
                &[
                    b"EDID", b"OBND", b"FULL", b"MODL", b"MODT", b"DATA", b"ICON", b"XXXX",
                ],
            )
        })
        .goes_by_address(&[0x0048_e3d0])
        .run()
        .assert_same();
}
#[test]
fn image_space_old_layout_inserts_exposure_before_swap() {
    Diff::new(entry!(0x0052_b440,record_loaders::load_image_space(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(&[0x00b8_ad00, 0x004b_7580])
        .inputs(&[MODES])
        .setup(|e, c| {
            e.register_double(0x004b_7580, |e, a| {
                assert!(a[1] >= a[3]);
                for i in 0..a[3] {
                    let v = e.mem.u8(a[2] + i);
                    e.mem.set_u8(a[0] + i, v);
                }
                0u32.into_ret()
            });
            e.register_double(0x00b8_ad00, |_, _| Ret::default());
            stream(e, c.word(0), 0x53, &[b"EDID", b"OBND", b"DNAM", b"XXXX"])
        })
        .run()
        .assert_same();
}
#[test]
fn furniture_loads_script_swaps_and_marker_bits() {
    const PARTS: &[u32] = &[0x0047_81e0, 0x006e_cd40, 0x0048_cd90];
    Diff::new(entry!(0x0050_8fd0,record_loaders::load_furniture(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(PARTS)
        .goes_by_address(&[0x0040_3570])
        .inputs(&[MODES])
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
            stream(
                e,
                c.word(0),
                0,
                &[
                    b"EDID", b"FULL", b"MODL", b"MODD", b"MOSD", b"MODT", b"OBND", b"MODS",
                    b"SCRI", b"DEST", b"DSTD", b"MNAM", b"XXXX",
                ],
            )
        })
        .run()
        .assert_same();
}
#[test]
fn idle_load_conditions_and_link_ids() {
    const PARTS: &[u32] = &[0x0068_0960, 0x0040_3d30, 0x0046_2230, 0x005f_ea20];
    Diff::new(entry!(0x005f_e810,record_loaders::load_idle(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(PARTS)
        .goes_by_address(&[0x0043_6aa0])
        .inputs(&[MODES])
        .goes_by_address(&[0x0048_92d0])
        .setup(|e, c| {
            e.map(0x011c_b6a0, 4);
            e.mem.set_u32(0x011c_b6a0, 0x5678);
            for &at in PARTS {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0043_6aa0, |_, a| (a[0] + 0x30).into_ret());
            e.register_double(0x005f_fbf0, |_, a| {
                assert_eq!(a[0], 0x5678);
                Ret::default()
            });
            stream(
                e,
                c.word(0),
                0x48,
                &[
                    b"EDID", b"FULL", b"OBND", b"MODL", b"MODT", b"CTDA", b"DATA", b"ANAM", b"XXXX",
                ],
            )
        })
        .goes_by_address(&[0x005f_fbf0])
        .run()
        .assert_same();
}
fn idle_world(e: &mut Engine) -> u32 {
    let idle = e.mem.alloc(0x50);
    let table = e.mem.alloc(0x134);
    e.mem.set_u32(idle, table);
    e.mem.set_u32(idle + 12, 0x4567);
    e.mem.set_u32(table + 0x90, 0x00ab_2104);
    e.mem.set_u32(table + 0x130, 0x00ab_2108);
    e.map(0x011c_b6a0, 4);
    e.mem.set_u32(0x011c_b6a0, 0x7900);
    e.register_double(0x00ab_2104, |e, a| {
        e.mem.set_u32(a[1], 0x7733);
        Ret::default()
    });
    e.register_double(0x00ab_2108, |_, _| 0x4433u32.into_ret());
    for at in [0x0040_37b0, 0x0040_37d0, 0x005b_5e40] {
        e.register_double(at, |_, _| Ret::default());
    }
    idle
}
const IDLE_CALLS: &[u32] = &[0x0040_37b0, 0x0040_37d0, 0x00ec_43fb];
#[test]
fn idle_resolves_compiled_ids_and_validates_sections() {
    Diff::new(entry!(0x005f_eb90, idle_order::initialize_idle(Ptr)))
        .family(&LEAVES)
        .goes_by_address(IDLE_CALLS)
        .goes_by_address(&[
            0x0040_13e0,
            0x0043_6aa0,
            0x0068_0a20,
            0x005f_f160,
            0x005f_f190,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x008d_8040,
            0x0067_3400,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0, 7, 8, 19, 20, 21, 22, u32::MAX])])
        .setup(|e, c| {
            let section = c.word(0);
            let form = idle_world(e);
            if section > 7 {
                e.mem.set_u32(form + 0x44, 0x12);
                e.mem.set_u32(form + 0x48, 0x13);
            }
            e.register_double(0x0040_13e0, move |_, _| (section == 0).into_ret());
            e.register_double(0x0043_6aa0, |_, a| (a[0] + 0x30).into_ret());
            e.register_double(0x0068_0a20, |_, _| Ret::default());
            e.register_double(0x005f_f160, move |_, _| section.into_ret());
            e.register_double(0x005f_f190, |e, a| {
                e.mem.set_u32(a[0] + 0x38, a[1]);
                Ret::default()
            });
            e.register_double(0x0048_4e60, |_, _| 0x1234u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                let v = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], v | 0x1100_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| a[0].into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                if a[0] & 1 == section & 1 { 0 } else { a[0] }.into_ret()
            });
            for (at, offset) in [(0x008d_8040, 0x44), (0x0067_3400, 0x48), (0x0048_4ab0, 8)] {
                e.register_double(at, move |e, a| {
                    e.mem.set_u32(a[0] + offset, a[1]);
                    Ret::default()
                });
            }
            vec![form]
        })
        .run()
        .assert_same();
}
#[test]
fn idle_inserts_into_root_child_or_loose_arrays() {
    Diff::new(entry!(0x005f_edb0,idle_order::insert_idle(Ptr)->bool))
        .goes_by_address(&[0x005f_efa0])
        .family(&LEAVES)
        .goes_by_address(IDLE_CALLS)
        .goes_by_address(&[0x005f_f200, 0x005f_e770])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            let mode = c.word(0);
            let idle = idle_world(e);
            let array = e.mem.alloc(16);
            if mode >= 4 {
                e.mem.set_u32(idle + 0x44, 0x5500);
            }
            if mode >= 6 {
                e.mem.set_u32(idle + 0x48, 0x5600);
            }
            if mode == 9 {
                e.mem.set_u32(idle + 8, 0x20);
            }
            e.register_double(0x005f_f200, move |_, _| (mode < 3).into_ret());
            e.register_double(0x0060_0690, move |e, _| {
                if mode == 0 || (mode == 1 && e.mem.u32(array) != 0) {
                    array
                } else {
                    0
                }
                .into_ret()
            });
            e.register_double(0x0060_04f0, move |e, _| {
                e.mem.set_u32(array, 1);
                array.into_ret()
            });
            e.register_double(0x005f_e770, move |_, _| {
                if mode == 4 { 0 } else { array }.into_ret()
            });
            e.register_double(0x004d_6100, move |_, _| {
                match mode {
                    6 => u32::MAX,
                    7 => u32::MAX - 1,
                    _ => 4,
                }
                .into_ret()
            });
            e.register_double(0x0061_bc10, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1]);
                Ret::default()
            });
            vec![idle]
        })
        .goes_by_address(&[0x004d_6100, 0x0060_04f0, 0x0060_0690, 0x0061_bc10])
        .run()
        .assert_same();
}
#[test]
fn idle_reorders_followers_and_reports_duplicates() {
    Diff::new(entry!(0x005f_efa0, idle_order::order_successors(Ptr, u32)))
        .goes_by_address(&[0x005f_efa0])
        .family(&LEAVES)
        .goes_by_address(IDLE_CALLS)
        .goes_by_address(&[0x0067_33e0])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let idle = idle_world(e);
            let array = e.mem.alloc(16);
            let data = e.mem.alloc(16);
            let follower = e.mem.alloc(0x50);
            let other = e.mem.alloc(0x50);
            e.mem.set_u32(follower + 0x48, idle);
            if mode == 5 {
                e.mem.set_u32(other + 0x48, idle);
            }
            let entries = match mode {
                0 | 1 => [0, other, 0, 0],
                2 => [idle, follower, other, 0],
                3 => [follower, other, idle, 0],
                _ => [idle, 0, other, follower],
            };
            for (i, v) in entries.into_iter().enumerate() {
                e.mem.set_u32(data + i as u32 * 4, v);
            }
            e.mem.set_u32(array + 4, data);
            e.mem.set_u32(array + 12, 4);
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0067_33e0, |e, a| e.mem.u32(a[0] + 0x48).into_ret());
            e.register_double(0x0061_bd20, move |e, a| {
                let ptr = data + a[1] * 4;
                let v = e.mem.u32(ptr);
                e.mem.set_u32(a[2], v);
                e.mem.set_u32(ptr, 0);
                Ret::default()
            });
            e.register_double(0x0061_bdc0, |_, _| Ret::default());
            e.register_double(0x0061_bc10, |e, a| {
                e.mem.set_u32(a[0] + 8, a[2]);
                Ret::default()
            });
            vec![idle, if mode == 0 { 0 } else { array }]
        })
        .goes_by_address(&[0x0061_bc10, 0x0061_bd20, 0x0061_bdc0])
        .run()
        .assert_same();
}
#[test]
fn screen_type_swaps_after_the_final_chunk() {
    Diff::new(entry!(0x005a_72f0,record_loaders::load_screen_type(Ptr,Ptr)->bool))
        .inputs(&[MODES])
        .goes_by_address(CALLS)
        .goes_by_address(&[0x005a_7400])
        .setup(|e, c| {
            e.register_double(0x005a_7400, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                Ret::default()
            });
            stream(e, c.word(0), 0, &[b"EDID", b"OBND", b"DATA", b"XXXX"])
        })
        .run()
        .assert_same();
}
#[test]
fn screen_load_locations_and_legacy_warning() {
    Diff::new(entry!(0x005a_68d0,record_loaders::load_screen_record(Ptr,Ptr)->bool))
        .inputs(&[MODES])
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0040_37f0, 0x0040_1000, 0x005a_6b10, 0x0089_1170])
        .setup(|e, c| {
            e.register_double(0x0040_37f0, |_, _| true.into_ret());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x005a_6b10, |_, _| Ret::default());
            e.register_double(0x005a_e3d0, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], v);
                Ret::default()
            });
            e.register_double(0x0089_1170, |_, _| 0x7799u32.into_ret());
            e.register_double(0x005b_5e40, |_, a| {
                assert_eq!(a[1], 0x7799);
                Ret::default()
            });
            stream(
                e,
                c.word(0),
                0,
                &[
                    b"EDID", b"OBND", b"ICON", b"DESC", b"LNAM", b"FNAM", b"WMI1", b"XXXX",
                ],
            )
        })
        .goes_by_address(&[0x0048_e3d0])
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}
#[test]
fn screen_matching_uses_cell_id_or_world_and_grid() {
    Diff::new(entry!(0x005a_6ec0,record_loaders::can_display_screen(Ptr,Ptr)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_1170,
            0x0042_5fd0,
            0x0054_ddd0,
            0x0054_4c60,
            0x0054_4c30,
            0x0058_7410,
            0x008d_6f30,
            0x0057_5d70,
            0x0058_7440,
        ])
        .inputs(&[Input::Of(&[0, 0x39, 0x3a, 0x40, 0x41, 0x69, 0x139]), MODES])
        .setup(|e, c| {
            let kind = c.word(0);
            let mode = c.word(1);
            let screen = e.mem.alloc(0x40);
            let form = e.mem.alloc(0x50);
            let table = e.mem.alloc(0x1f8);
            let cell = e.mem.alloc(16);
            let world = e.mem.alloc(16);
            let node = e.mem.alloc(8);
            let first = e.mem.alloc(12);
            let second = e.mem.alloc(12);
            e.mem.set_u32(form, table);
            e.mem.set_u32(table + 0x1f4, 0x00ab_210c);
            e.mem.set_u32(form + 12, 0x315);
            e.mem.set_u32(cell + 12, 0x315);
            e.mem.set_u32(world + 12, 0x569);
            if mode != 5 {
                e.mem.set_u32(screen + 0x2c, first);
                e.mem.set_u32(screen + 0x30, node);
                e.mem.set_u32(node, second);
                e.mem.set_u32(second, 0x315);
                e.mem.set_u32(second + 4, 0x569);
                e.mem
                    .set_u32(second + 8, if mode == 4 { 7 } else { 0x9876 });
            }
            e.register_double(0x0040_1170, move |_, _| kind.into_ret());
            e.register_double(0x0042_5fd0, move |_, _| (mode == 1).into_ret());
            for at in [0x0054_ddd0, 0x0057_5d70] {
                e.register_double(at, move |_, _| if mode == 0 { 0 } else { world }.into_ret());
            }
            e.register_double(0x008d_6f30, move |_, _| {
                if mode == 3 { 0 } else { cell }.into_ret()
            });
            e.register_double(0x0054_4c60, |_, _| 0xffff_fffeu32.into_ret());
            e.register_double(0x0054_4c30, |_, _| 0x10003u32.into_ret());
            e.register_double(0x0058_7410, |_, a| {
                assert_eq!(a, &[0x10003, 0xffff_fffe]);
                0x9876u32.into_ret()
            });
            e.register_double(0x00ab_210c, |_, a| (a[0] + 0x30).into_ret());
            e.register_double(0x0058_7440, |_, _| 0x9876u32.into_ret());
            vec![screen, form]
        })
        .run()
        .assert_same();
}
use engine_typed::forms::land_records;
#[test]
fn land_load_reads_zero_tags_and_only_appends_nonzero_grass() {
    const TAGS: &[&[u8; 4]] = &[
        b"EDID",
        b"OBND",
        b"HNAM",
        b"SNAM",
        b"GNAM",
        b"GNAM",
        b"\0\0\0\0",
        b"TNAM",
    ];
    Diff::new(entry!(0x0054_12a0,land_records::load_land(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0089_1170, 0x0090_5820])
        .inputs(&[MODES])
        .setup(|e, c| {
            let args = stream(e, c.word(0), 0x12, TAGS);
            let file = args[1];
            e.register_double(0x0047_26f0, move |e, _| {
                let i = e.mem.u32(file) + 1;
                e.mem.set_u32(file, i);
                (i < TAGS.len() as u32).into_ret()
            });
            e.register_double(0x0047_27f0, move |e, a| {
                let i = e.mem.u32(file);
                if i != 4 {
                    e.mem.set_u32(a[1], 0x40 + i);
                }
                true.into_ret()
            });
            e.register_double(0x0089_1170, |_, a| (a[0] + 0x20).into_ret());
            e.register_double(0x0090_5820, |e, a| {
                let id = e.mem.u32(a[1]);
                assert_eq!(id, 0x45);
                e.mem.set_u32(a[0], id);
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();
}
#[test]
fn land_compare_checks_grass_order_and_length() {
    Diff::new(entry!(0x0054_0ec0,land_records::different_land(Ptr,Ptr)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_5270,
            0x00ec_4835,
            0x0096_11e0,
            0x0089_1170,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let mode = c.word(0);
            let a = e.mem.alloc(0x30);
            let b = e.mem.alloc(0x30);
            e.mem.set_u8(b + 0x1f, u8::from(mode == 3));
            e.mem.set_u32(b + 0x20, u32::from(mode == 5));
            if mode == 6 {
                let tail = e.mem.alloc(8);
                e.mem.set_u32(a + 0x24, tail);
            }
            e.register_double(0x00ec_43fb, move |_, _| {
                if mode == 0 { 0 } else { b }.into_ret()
            });
            e.register_double(0x0048_5270, move |_, _| {
                (0x100 | u32::from(mode == 1)).into_ret()
            });
            e.register_double(0x00ec_4835, move |_, _| u32::from(mode == 2).into_ret());
            e.register_double(0x0096_11e0, move |_, _| u32::from(mode == 4).into_ret());
            e.register_double(0x0089_1170, |_, a| (a[0] + 0x20).into_ret());
            vec![a, b + 4]
        })
        .run()
        .assert_same();
}
const RESOLVE: &[u32] = &[
    0x0048_4e60,
    0x0048_5d50,
    0x0048_39c0,
    0x00ec_43fb,
    0x0063_f7b0,
];
fn resolution(e: &mut Engine) -> u32 {
    let owner = idle_world(e);
    e.register_double(0x0048_4e60, |_, _| 0x5500u32.into_ret());
    e.register_double(0x0048_5d50, |e, a| {
        let v = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], v + 1);
        Ret::default()
    });
    e.register_double(0x0048_39c0, |_, a| {
        if a[0] == 2 { 0 } else { a[0] - 1 }.into_ret()
    });
    e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
    e.register_double(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let value = if next == 0 { 0 } else { e.mem.u32(next) };
        e.mem.set_u32(a[0], value);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    owner
}
#[test]
fn land_grass_resolution_removes_missing_nodes_and_checks_textures() {
    Diff::new(entry!(0x0054_0fe0, land_records::resolve_land(Ptr)))
        .family(&LEAVES)
        .goes_by_address(RESOLVE)
        .goes_by_address(&[
            0x0040_13e0,
            0x0089_1170,
            0x0090_5330,
            0x0072_6c60,
            0x0054_1250,
            0x0048_4ab0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let land = resolution(e);
            let set = e.mem.alloc(0x50);
            let table = e.mem.u32(land);
            e.mem.set_u32(set, table);
            e.mem.set_u32(set + 0x30, table);
            e.mem.set_u32(table + 0x8c, 0x00ab_2110);
            e.mem.set_u32(
                land + 0x18,
                match mode {
                    1 => 0,
                    2 => 1,
                    _ => set,
                },
            );
            let next = e.mem.alloc(8);
            e.mem
                .set_u32(land + 0x20, if mode == 3 { 1 } else { 0x3311 });
            e.mem.set_u32(land + 0x24, next);
            e.mem.set_u32(next, if mode == 4 { 1 } else { 0x3322 });
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x0089_1170, |_, a| (a[0] + 0x20).into_ret());
            e.register_double(0x0090_5330, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register_double(0x0072_6c60, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], v);
                Ret::default()
            });
            e.register_double(0x00ab_2110, move |_, a| {
                u32::from(mode == 5 || a[1] == 0).into_ret()
            });
            for at in [0x0054_1250, 0x0048_4ab0] {
                e.register_double(at, |_, _| Ret::default());
            }
            vec![land]
        })
        .run()
        .assert_same();
}
#[test]
fn leveled_resolution_removes_missing_objects_and_reports_global() {
    Diff::new(entry!(0x0048_8570, land_records::resolve_leveled(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(RESOLVE)
        .goes_by_address(&[0x0048_1760, 0x0040_e7f0])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let owner = resolution(e);
            let list = e.mem.alloc(0x20);
            let node = e.mem.alloc(8);
            let entry = e.mem.alloc(12);
            let other = e.mem.alloc(12);
            e.mem.set_u32(list + 4, entry);
            e.mem.set_u32(list + 8, node);
            e.mem.set_u32(node, other);
            e.mem.set_u32(entry, if mode < 4 { 1 } else { 0x8811 });
            e.mem.set_u32(other, 0x5566);
            e.mem.set_u32(other + 8, 0x6633);
            e.mem.set_u32(
                list + 0x10,
                match mode {
                    4 => 0,
                    5 => 0x5522,
                    _ => 1,
                },
            );
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0048_1760, |e, a| {
                assert_eq!(a[1], 1);
                e.mem.free(a[0]);
                0u32.into_ret()
            });
            e.register_double(0x0040_e7f0, |_, a| {
                assert_eq!(a[0], 0x6633);
                Ret::default()
            });
            e.register_double(0x0047_4cb0, move |_, _| (mode & 1).into_ret());
            vec![list, if mode == 0 { 0 } else { owner }]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}
#[test]
fn furniture_activates_seats_and_checks_every_sleep_denial() {
    use engine_typed::forms::furniture_use;
    const CALLS: &[u32] = &[
        0x00ec_43fb,
        0x0095_0340,
        0x0050_98c0,
        0x0050_9890,
        0x0050_94b0,
        0x0050_94f0,
        0x0095_3d80,
        0x0056_7790,
        0x0057_85e0,
        0x008d_6f30,
        0x0054_44c0,
        0x0057_5d10,
        0x0097_64a0,
        0x0050_98e0,
        0x0082_2e00,
        0x0070_54f0,
        0x0040_3df0,
    ];
    Diff::new(entry!(0x0050_95b0,furniture_use::activate(Ptr,Ptr,Ptr,u32,u32,u32)->bool))
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            let mode = c.word(0);
            let player = e.mem.alloc(0xb0);
            let table = e.mem.alloc(0x44c);
            e.mem.set_u32(player, table);
            e.map(0x011d_ea3c, 4);
            e.map(0x0101_62c0, 4);
            e.mem
                .set_u32(0x011d_ea3c, if mode == 5 { 0 } else { player });
            e.mem.set_u32(0x0101_62c0, 0x7f80_1234);
            for slot in [0x214, 0x418, 0x1f4, 0x448] {
                let address = 0x00ab_3000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, move |_, _| {
                    match slot {
                        0x214 if mode == 1 => 0x100u32,
                        0x1f4 => 0x4000,
                        0x448 if mode == 7 => 1,
                        _ => 0,
                    }
                    .into_ret()
                });
            }
            e.register_double(0x00ec_43fb, move |_, _| {
                if mode == 0 { 0 } else { player }.into_ret()
            });
            for at in [
                0x0095_0340,
                0x0050_98c0,
                0x0050_9890,
                0x0095_3d80,
                0x0070_54f0,
            ] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0056_86b0, move |e, a| {
                e.mem.set_u8(a[4] + 14, 3);
                (mode != 2).into_ret()
            });
            e.register_double(0x0050_94b0, |e, a| {
                (0x100 | u32::from(e.mem.u8(a[0] + 14))).into_ret()
            });
            e.register_double(0x0050_94f0, move |_, a| {
                assert_eq!(a[0], 3);
                (mode != 3).into_ret()
            });
            e.register_double(0x0056_7790, move |_, _| {
                u32::from(matches!(mode, 4 | 5 | 12)).into_ret()
            });
            e.register_double(0x0057_85e0, move |_, _| (mode == 12).into_ret());
            e.register_double(0x008d_6f30, |_, _| 0x4250u32.into_ret());
            e.register_double(0x0054_44c0, move |_, _| (mode == 6).into_ret());
            e.register_double(0x0057_5d10, |_, _| 0x101u32.into_ret());
            e.register_double(0x0097_64a0, move |_, a| {
                assert_eq!(a[1], 1);
                (mode == 8).into_ret()
            });
            e.register_double(0x0050_98e0, move |_, _| (mode == 9).into_ret());
            e.register_double(0x0082_2e00, move |_, _| (mode == 10).into_ret());
            e.register_double(0x0040_3df0, |_, a| a[0].into_ret());
            e.register_double(0x0070_52f0, |_, a| {
                assert_eq!(a[4], 0x7f80_1234);
                Ret::default()
            });
            vec![0x4010, 0x5100, player, 1, 2, 3]
        })
        .run()
        .assert_same();
}
use engine_typed::forms::lights;
#[test]
fn light_load_handles_script_sound_and_data_defaults() {
    Diff::new(entry!(0x0050_caf0,record_loaders::load_light(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(&[
            0x0040_3570,
            0x006e_cd40,
            0x0048_cd90,
            0x0047_81e0,
            0x0047_a290,
            0x0069_3dc0,
        ])
        .inputs(&[MODES])
        .goes_by_address(&[0x0048_92d0])
        .goes_by_address(&[0x0048_a7b0])
        .setup(|e, c| {
            let mode = c.word(0);
            let args = stream(
                e,
                mode,
                0x1e,
                &[
                    b"EDID", b"OBND", b"FULL", b"MODL", b"MODD", b"MOSD", b"MODT", b"MODS",
                    b"ICON", b"MICO", b"DSTD", b"DEST", b"SCRI", b"DATA", b"FNAM", b"SNAM",
                    b"????",
                ],
            );
            e.map(0x0101_2060, 8);
            e.map(0x0102_49d8, 4);
            e.mem.set_u32(0x0102_49d8, 0x7f80_4321);
            for address in [
                0x0048_a7b0,
                0x006e_cd40,
                0x0048_cd90,
                0x0047_81e0,
                0x0047_a290,
                0x0069_3dc0,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x0040_3570, |_, _| 0x1234_5678u32.into_ret());
            e.register_double(0x0048_61f0, move |e, a| {
                e.mem
                    .set_u32(a[2] + 16, if mode > 2 { 0x7f80_0001 } else { 0x8000_0000 });
                e.mem
                    .set_u32(a[2] + 20, if mode > 3 { 0x4000_0000 } else { 0 });
                true.into_ret()
            });
            args
        })
        .goes_by_address(&[0x0048_e3d0])
        .run()
        .assert_same();
}
#[test]
fn light_attenuation_checks_flags_methods_and_zero_distance() {
    Diff::new(entry!(0x0050_c350, lights::attenuate(u32, u32)))
        .goes_by_address(&[
            0x0065_3270,
            0x0040_3e20,
            0x0050_c630,
            0x0050_c660,
            0x0050_c690,
            0x005f_36f0,
            0x0050_e620,
            0x0043_d4d0,
            0x0045_0410,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
            Input::Of(&[0, 7, u32::MAX]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011c_8fa0, 0x100);
            e.map(0x011d_ea10, 4);
            e.map(0x0101_2060, 8);
            e.map(0x0101_6408, 8);
            e.set_global(0x0101_6408, 2.25f64);
            e.mem
                .set_u8(0x011c_8fa0, if mode > 7 { 7 } else { mode as u8 });
            for slot in [
                0x011c_9000,
                0x011c_8fb0,
                0x011c_908c,
                0x011c_906c,
                0x011c_9040,
            ] {
                e.mem.set_u32(
                    slot,
                    if mode == 15 {
                        0x7f80_1234
                    } else {
                        1.375f32.to_bits()
                    },
                );
            }
            for slot in [0x011c_9054, 0x011c_907c] {
                e.mem.set_u32(slot, mode % 4);
            }
            e.register_double(0x0065_3270, move |_, _| {
                if mode == 0 { 0u32 } else { 0x1234 }.into_ret()
            });
            for addr in [0x0040_3e20, 0x0043_d4d0] {
                e.register_double(addr, |_, a| a[0].into_ret());
            }
            for addr in [0x0050_c630, 0x0050_c660, 0x0050_c690] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x005f_36f0, move |_, _| (mode & 1).into_ret());
            e.register_double(0x0050_e620, move |_, _| (mode < 4).into_ret());
            e.register_double(0x0045_0410, |_, _| 1.000000059604645f64.into_ret());
            vec![123, c.word(1)]
        })
        .run()
        .assert_same();
}
fn light_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x200);
    e.mem.set_u32(object, table);
    for &(offset, value) in slots {
        let address = table + offset;
        e.mem.set_u32(address, address);
        e.register_double(address, move |_, _| value.into_ret());
    }
    object
}
fn light_pointers(e: &mut Engine) {
    e.register_double(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
}
fn light_tree(e: &mut Engine, mode: u32) -> Vec<u32> {
    let branch = light_object(e, &[(12, 1)]);
    let mesh = light_object(e, &[(12, 0)]);
    let root = e.mem.alloc(8);
    e.register_double(0x0043_b480, move |_, a| {
        if a[0] == root { 3u32 } else { 0 }.into_ret()
    });
    e.register_double(0x0043_b4a0, move |_, a| {
        [0, branch, mesh][a[1] as usize].into_ret()
    });
    light_pointers(e);
    e.register_double(0x0043_b300, move |_, _| (mode == 2).into_ret());
    e.register_double(0x00a5_9d30, move |_, _| (mode & 1).into_ret());
    e.register_double(0x004b_c450, |_, _| Ret::default());
    vec![if mode == 0 { 0 } else { root }]
}
#[test]
fn light_find_walks_nulls_branches_and_geometry() {
    Diff::new(entry!(0x0050_d6d0,lights::find_light(u32)->u32))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0043_b480,
            0x0043_b4a0,
            0x0063_3c90,
            0x0045_cec0,
            0x0043_b300,
            0x0050_d6d0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| light_tree(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn light_stop_particles_descends_and_skips_missing_properties() {
    Diff::new(entry!(0x0050_d640, lights::stop_particles(u32)))
        .goes_by_address(&[0x0043_b480, 0x0043_b4a0, 0x00a5_9d30, 0x0050_d640])
        .inputs(&[MODES])
        .setup(|e, c| light_tree(e, c.word(0)))
        .goes_by_address(&[0x004b_c450])
        .run()
        .assert_same();
}
#[test]
fn light_model_node_wraps_non_nodes_and_handles_failed_allocations() {
    Diff::new(entry!(0x0050_d4c0,lights::model_node(Ptr,u32)->u32))
        .goes_by_address(&[0x0044_a670, 0x00aa_13e0, 0x00a5_ecb0])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let form = e.mem.alloc(0x70);
            let model = light_object(e, &[(0x14, 0xdead)]);
            e.mem.set_u32(form + 0x3c, e.mem.u32(model));
            let object = light_object(e, &[(12, mode & 1)]);
            let root = light_object(e, &[(12, 1), (0xdc, 0)]);
            e.register_double(0x0044_a670, move |_, _| (mode > 1).into_ret());
            e.register_double(0x0050_fe50, move |_, _| {
                if mode == 4 { 0 } else { object }.into_ret()
            });
            e.register_double(0x00aa_13e0, move |_, _| {
                if mode == 0 { 0 } else { root }.into_ret()
            });
            e.register_double(0x00a5_ecb0, |_, a| a[0].into_ret());
            vec![form, 0x1234]
        })
        .goes_by_address(&[0x0050_fe50])
        .run()
        .assert_same();
}
#[test]
fn light_clone_releases_models_and_covers_named_and_fade_nodes() {
    const EFFECTS: &[u32] = &[
        0x0043_81b0,
        0x00a5_b950,
        0x0069_3ef0,
        0x004a_d050,
        0x004a_d270,
        0x00a5_a040,
        0x0050_d810,
    ];
    Diff::new(entry!(0x0050_d250,lights::clone_3d(Ptr,u32)->u32))
        .family(&LEAVES)
        .goes_by_address(EFFECTS)
        .goes_by_address(&[
            0x0063_3c90,
            0x0045_cec0,
            0x0048_cee0,
            0x0043_8170,
            0x00b4_e150,
            0x0050_d4a0,
            0x0056_7400,
            0x00aa_13e0,
            0x00a5_d2c0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            light_pointers(e);
            let model = light_object(e, &[(0x10, if mode == 1 { 0x4321 } else { 0 })]);
            let form = light_object(
                e,
                &[(0x174, if mode == 0 { 0 } else { model }), (0x130, 0x1234)],
            );
            for &addr in EFFECTS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0047_4cb0, |_, _| 17u32.into_ret());
            e.register_double(0x0048_cee0, move |_, _| (mode > 3).into_ret());
            e.register_double(0x0043_8170, |_, a| a[0].into_ret());
            e.register_double(0x0050_d4a0, move |_, _| (mode & 1).into_ret());
            e.register_double(0x0056_7400, |_, _| 1.375f64.into_ret());
            e.register_double(0x00aa_13e0, move |_, _| {
                if mode == 2 { 0u32 } else { 0xabcd }.into_ret()
            });
            e.register_double(0x00b4_e150, |_, a| a[0].into_ret());
            e.register_double(0x00a5_d2c0, |_, _| 0x8765u32.into_ret());
            vec![form, if mode == 4 { 0 } else { 0x1111 }]
        })
        .run()
        .assert_same();
}
fn jip_light_size(_: &mut Engine, args: &[u32]) -> Option<u32> {
    assert!(args.is_empty());
    Some(0x110)
}
#[test]
fn light_generate_checks_water_addons_and_jip_point_light_size() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    const EFFECTS: &[u32] = &[
        0x0048_4a70,
        0x0050_d640,
        0x0043_81b0,
        0x00a5_b950,
        0x0057_2610,
        0x004b_c280,
        0x0050_dd50,
        0x004b_c2e0,
        0x0050_ddb0,
        0x00b5_c940,
        0x0050_c350,
        0x0050_dd20,
    ];
    Diff::new(entry!(0x0050_d810,lights::generate(Ptr,u32,u32,bool)->u32))
        .family(&LEAVES)
        .goes_by_address(EFFECTS)
        .goes_by_address(&[
            0x008d_6f30,
            0x0057_b0a0,
            0x0040_1170,
            0x0057_8400,
            0x004a_0bd0,
            0x0050_de10,
            0x0050_d6d0,
            0x00aa_13e0,
            0x00a7_d670,
            0x0043_8170,
            0x0056_8cb0,
            0x0043_b230,
            0x004a_8a90,
            0x005d_43c0,
            0x0041_f810,
            0x0050_dd90,
            0x0045_0b80,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x0101_e568, 8);
            e.set_global(0x0101_e568, 255.0f64);
            let position = e.mem.alloc(12);
            e.mem.set_u32(
                position + 8,
                if mode == 7 {
                    0x7f80_1234
                } else {
                    1f32.to_bits()
                },
            );
            let reference = light_object(e, &[(0x1f4, position), (0x100, mode & 1)]);
            let form = light_object(e, &[(0x130, 0x1122)]);
            e.mem.set_u32(reference + 0x20, form);
            e.mem.set_u32(form + 0xa0, 234);
            e.mem.set_u32(form + 0xa4, 0xff20_4080);
            e.mem.set_u32(
                form + 0xa8,
                match mode {
                    2 | 3 => 0x20,
                    4 | 5 => 4,
                    _ => 0,
                },
            );
            e.mem.set_u32(form + 0xb4, 0x7f80_4321);
            let parent = light_object(e, &[(0xdc, 0)]);
            let holder = light_object(e, &[(12, parent)]);
            let node = light_object(e, &[(0x9c, if mode == 5 { holder } else { 0 }), (0xdc, 0)]);
            let controller = light_object(e, &[(0x9c, mode & 1)]);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, mode & 1);
            for &addr in EFFECTS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0040_6d00, |_, _| Ret::default());
            for (addr, answer) in [
                (0x008d_6f30, u32::from(mode != 6)),
                (0x0040_1170, 0x1e),
                (0x0057_8400, 1),
                (0x0050_de10, 0x88),
                (0x0050_d6d0, if mode < 6 { 0x1111 } else { 0 }),
                (0x0043_b230, controller),
                (0x004a_8a90, 0),
                (0x005d_43c0, reference + 0x44),
                (0x0041_f810, if mode > 8 { list } else { 0 }),
                (0x0050_dd90, 0x101),
                (0x0045_0b80, 0x1234),
            ] {
                e.register_double(addr, move |_, _| answer.into_ret());
            }
            e.register_double(0x004a_0bd0, |e, a| {
                for offset in [0, 4, 8] {
                    e.mem
                        .set_u32(a[1] + offset, e.mem.u32(a[0] + offset) ^ 0x8000_0000);
                }
                a[1].into_ret()
            });
            e.register_double(0x0057_b0a0, |_, _| 2.0f64.into_ret());
            e.register_double(0x0056_8cb0, move |_, _| {
                if mode == 9 { f64::NAN } else { -12.75f64 }.into_ret()
            });
            e.register_double(0x0043_8170, |_, a| a[0].into_ret());
            e.register_double(0x00a7_d670, |_, a| a[0].into_ret());
            if mode >= 10 {
                e.set_jip_patches(jip_patches::INSTALLED);
            }
            if mode == 9 || mode == 11 {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0050_da73), jip_light_size);
            }
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], if mode == 11 { 0x110 } else { 0xfc });
                if mode == 8 { 0u32 } else { 0x4444 }.into_ret()
            });
            vec![
                form,
                if mode == 1 { 0 } else { reference },
                if mode == 0 { 0 } else { node },
                mode & 1,
            ]
        })
        .run()
        .assert_same();
}
