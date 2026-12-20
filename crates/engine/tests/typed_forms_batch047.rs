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
        .run()
        .assert_same();
}
#[test]
fn image_space_old_layout_inserts_exposure_before_swap() {
    Diff::new(entry!(0x0052_b440,record_loaders::load_image_space(Ptr,Ptr)->bool))
        .goes_by_address(CALLS)
        .goes_by_address(&[0x004b_7580])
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
