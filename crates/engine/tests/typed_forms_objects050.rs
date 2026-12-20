use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::object_records as objects;
const MODES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
const READ: &[u32] = &[
    0x0047_2660,
    0x0048_5110,
    0x0048_4ab0,
    0x0047_26b0,
    0x0047_26f0,
    0x0040_1660,
    0x0047_2890,
    0x0047_27f0,
    0x0047_2840,
    0x0048_7050,
    0x0047_81e0,
    0x0048_92d0,
    0x0048_a7b0,
    0x0040_3570,
    0x006e_cd40,
    0x0048_cd90,
    0x0040_1000,
    0x0040_1030,
    0x0048_61f0,
    0x0040_1680,
    0x0048_3170,
    0x0040_3550,
];
const EQUIPMENT: &[u32] = &[
    0x0048_93e0,
    0x0048_a990,
    0x0048_9100,
    0x0047_a380,
    0x0051_2810,
    0x0040_3d30,
    0x0053_5aa0,
];
const PARTS: &[&[u8; 4]] = &[
    b"EDID", b"OBND", b"FULL", b"BMDT", b"BMCT", b"MODL", b"MOD2", b"MOD3", b"MOD4", b"MODT",
    b"MO2T", b"MO3T", b"MO4T", b"MODS", b"MO2S", b"MO3S", b"MO4S", b"MODD", b"MOSD", b"ICON",
    b"ICO2", b"MICO", b"MIC2", b"DEST", b"DSTD", b"ETYP", b"DNAM", b"DATA", b"????",
];
fn doubles(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}
fn record(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x1a0);
    let table = e.mem.alloc(0x138);
    e.mem.set_u32(base, table);
    for slot in [0x18, 0xe0, 0x130, 0x134] {
        e.mem.set_u32(table + slot, 0x00ab_1000 + slot);
        e.register_double(0x00ab_1000 + slot, |_, _| 0x1234u32.into_ret());
    }
    base
}
fn reader(e: &mut Engine, mode: u32, kind: u32, tags: &[&[u8; 4]]) -> Vec<u32> {
    let form = record(e);
    let file = e.mem.alloc(8);
    let table = e.mem.u32(form);
    let shift = if kind == 0x1a { 8 } else { 0 };
    if matches!(kind, 0x60 | 0x18 | 0x1a) {
        for offset in [0x7c, 0x9c, 0xbc, 0xdc, 0x134] {
            e.mem.set_u32(form + offset - shift, table);
        }
    }
    let tags: Vec<u32> = tags.iter().map(|t| u32::from_le_bytes(**t)).collect();
    let len = tags.len() as u32;
    doubles(e, READ);
    doubles(e, EQUIPMENT);
    doubles(e, &[0x0050_3210, 0x004f_15a0, 0x0048_e3d0]);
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
        let i = e.mem.u32(file) + 1;
        e.mem.set_u32(file, i);
        (mode != 1 && (mode & 1 == 0 || i < len)).into_ret()
    });
    e.register_double(0x0040_1660, move |_, _| {
        if mode == 2 { 1u32 } else { 17 }.into_ret()
    });
    e.register_double(0x0040_3570, move |_, _| {
        if mode < 6 { 10u32 } else { 0x1000b }.into_ret()
    });
    e.register_double(0x0040_1680, move |_, _| (mode & 1).into_ret());
    e.register_double(0x0047_2890, |e, a| {
        let size = if a[2] == 0 { 1 } else { a[2].min(4) };
        for i in 0..size {
            e.mem.set_u8(a[1] + i, 0x38 + i as u8);
        }
        true.into_ret()
    });
    e.register_double(0x0047_27f0, move |e, a| {
        e.mem.set_u32(a[1], if mode == 4 { 0 } else { 0x1234 });
        true.into_ret()
    });
    e.register_double(0x0047_2840, |e, a| {
        e.mem.set_u16(a[1], 0xabcd);
        true.into_ret()
    });
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    vec![form, file]
}
#[test]
fn activator_load_resolves_prompt_and_optional_component_ids() {
    const EXTRA: &[u32] = &[
        0x004f_ebd0,
        0x004f_ebb0,
        0x004f_b090,
        0x0044_2a80,
        0x008a_c890,
        0x0040_c0e0,
        0x0051_0ea0,
    ];
    Diff::new(entry!(0x0051_0a90,objects::load_activator(Ptr,Ptr)->bool))
        .goes_by_address(READ)
        .goes_by_address(EXTRA)
        .inputs(&[MODES])
        .setup(|e, c| {
            let args = reader(
                e,
                c.word(0),
                0,
                &[
                    b"EDID", b"OBND", b"FULL", b"MODL", b"MODT", b"MODD", b"MOSD", b"MODS",
                    b"SCRI", b"SNAM", b"INAM", b"RNAM", b"VNAM", b"WNAM", b"DEST", b"DSTD",
                    b"XATO", b"????",
                ],
            );
            doubles(e, EXTRA);
            e.register_double(0x0040_c0e0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, 0x4321);
                a[0].into_ret()
            });
            args
        })
        .run()
        .assert_same();
}
#[test]
fn addon_load_reads_aligned_names_and_old_slot_masks() {
    Diff::new(entry!(0x0051_20a0,objects::load_addon(Ptr,Ptr)->bool))
        .goes_by_address(READ)
        .goes_by_address(EQUIPMENT)
        .inputs(&[MODES])
        .setup(|e, c| reader(e, c.word(0), 0x60, PARTS))
        .run()
        .assert_same();
}
#[test]
fn clothing_load_uses_its_own_model_offsets() {
    Diff::new(entry!(0x0051_5760,objects::load_clothing(Ptr,Ptr)->bool))
        .goes_by_address(READ)
        .goes_by_address(EQUIPMENT)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mut tags = PARTS.to_vec();
            tags.extend([b"SCRI", b"ENAM", b"EITM", b"ANAM", b"EAMT"]);
            reader(e, c.word(0), 0x1a, &tags)
        })
        .run()
        .assert_same();
}
#[test]
fn book_load_handles_description_enchantment_and_sounds() {
    Diff::new(entry!(0x0051_4930,objects::load_book(Ptr,Ptr)->bool))
        .goes_by_address(READ)
        .goes_by_address(&[0x0048_2d50, 0x0047_a290])
        .inputs(&[MODES])
        .setup(|e, c| {
            doubles(e, &[0x0048_2d50, 0x0047_a290]);
            reader(
                e,
                c.word(0),
                0x19,
                &[
                    b"EDID", b"OBND", b"FULL", b"MODL", b"MODT", b"MODD", b"MOSD", b"MODS",
                    b"ICON", b"MICO", b"SCRI", b"ENAM", b"EITM", b"ANAM", b"EAMT", b"DESC",
                    b"DEST", b"DSTD", b"YNAM", b"ZNAM", b"DATA", b"????",
                ],
            )
        })
        .run()
        .assert_same();
}
#[test]
fn armor_load_switches_between_template_and_sound_entries() {
    const EXTRA: &[u32] = &[
        0x0048_6620,
        0x0040_1460,
        0x0096_a2d0,
        0x0051_3d60,
        0x0048_3710,
    ];
    Diff::new(entry!(0x0051_2fd0,objects::load_armor(Ptr,Ptr)->bool))
        .goes_by_address(READ)
        .goes_by_address(EQUIPMENT)
        .goes_by_address(EXTRA)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let mut tags = PARTS.to_vec();
            tags.extend([
                b"SCRI", b"ENAM", b"EITM", b"REPL", b"BIPL", b"ANAM", b"EAMT", b"YNAM", b"ZNAM",
                b"TNAM", b"SNAM", b"BNAM", b"TNAM", b"SNAM", b"SNAM",
            ]);
            if mode >= 6 {
                tags.retain(|t| *t != b"TNAM");
            } else if mode != 4 {
                tags.retain(|t| *t != b"BNAM");
            }
            let args = reader(e, mode, 0x18, &tags);
            e.register_double(0x0048_6620, move |_, _| {
                if mode == 3 || mode == 6 { 15u32 } else { 0 }.into_ret()
            });
            e.register_double(0x0040_1460, |e, a| {
                e.mem.set_u16(a[0], e.mem.u16(a[1]));
                a[0].into_ret()
            });
            e.register_double(0x0096_a2d0, |_, a| a[0].into_ret());
            e.register_double(0x0051_3d60, |_, a| a[0].into_ret());
            doubles(e, &[0x0048_3710, 0x005a_e3d0]);
            args
        })
        .run()
        .assert_same();
}
fn sounds(e: &mut Engine, form: u32, mode: u32) {
    let sound = e.mem.alloc(16);
    e.mem.set_u32(sound + 12, 0x8765);
    if mode == 0 {
        return;
    }
    if mode & 1 == 0 {
        e.mem.set_u32(form + 0x188, sound);
        return;
    }
    e.mem.set_u8(form + 0x18c, 1);
    let head = e.mem.alloc(16);
    e.mem.set_u32(form + 0x188, head);
    e.mem.set_u32(head + 4, head + 8);
    for offset in [0, 8] {
        let entry = e.mem.alloc(12);
        e.mem.set_u32(head + offset, entry);
        e.mem
            .set_u32(entry, if mode == 3 && offset == 0 { 0 } else { sound });
        e.mem.set_u8(entry + 4, 0x81);
        e.mem.set_u32(entry + 8, 0x7f80_1234);
    }
}
fn armor_replacement(e: &mut Engine, a: &[u32]) -> Option<u32> {
    assert_eq!(a.len(), 2);
    assert_eq!(e.mem.u32(a[0] + 12), 0x8765);
    assert_eq!(e.mem.u32(a[1] + 12), 0x4567);
    Some(0x2222)
}
#[test]
fn armor_init_preserves_both_jip_fixes_sites_and_lookup_fallbacks() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    const INIT: &[u32] = &[
        0x0040_13e0,
        0x0048_cd90,
        0x0048_3210,
        0x0047_8be0,
        0x0048_0750,
        0x0047_b8e0,
        0x0047_4da0,
        0x0048_39c0,
        0x0048_4ab0,
    ];
    Diff::new(entry!(0x0051_2e60, objects::init_armor(Ptr)))
        .family(&LEAVES)
        .goes_by_address(INIT)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let form = record(e);
            sounds(e, form, mode);
            e.mem.set_u32(form + 12, 0x4567);
            e.mem.set_u32(form + 0x74, mode & 1);
            doubles(e, INIT);
            doubles(e, &[0x0047_b6a0, 0x005b_5e40]);
            e.register_double(0x0040_13e0, move |_, _| (mode == 1).into_ret());
            e.register_double(0x0048_39c0, |_, _| 0x1111u32.into_ret());
            if mode >= 6 {
                e.set_jip_patches(jip_patches::FIXES);
            }
            if matches!(mode, 4 | 5 | 8 | 9) {
                for site in [0x0051_2f3d, 0x0051_2faf] {
                    e.on_site(SiteSlot::new(Owner::Jip, site), armor_replacement);
                }
            }
            vec![form]
        })
        .run()
        .assert_same();
}
const SAVE: &[u32] = &[
    0x0048_55a0,
    0x0048_7010,
    0x0047_7f20,
    0x0048_5910,
    0x0048_5680,
];
#[test]
fn armor_save_writes_template_or_sound_ids_and_restores_byte_order() {
    const EXTRA: &[u32] = &[
        0x0047_bd70,
        0x0048_0610,
        0x0047_b8a0,
        0x0047_4d60,
        0x0047_9350,
        0x0047_b560,
        0x0048_5e00,
        0x0040_1500,
        0x0053_5aa0,
        0x0048_5990,
        0x0051_3d60,
        0x0048_3710,
    ];
    Diff::new(entry!(0x0051_3d90, objects::save_armor(Ptr)))
        .family(&LEAVES)
        .goes_by_address(SAVE)
        .goes_by_address(EXTRA)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let form = record(e);
            sounds(e, form, mode);
            doubles(e, SAVE);
            doubles(e, EXTRA);
            doubles(e, &[0x0048_cca0]);
            e.register_double(0x0040_1500, move |_, _| ((mode >> 1) & 1).into_ret());
            for addr in [0x0053_5aa0, 0x0048_3710] {
                e.register_double(addr, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                    Ret::default()
                });
            }
            e.register_double(0x0048_5990, move |e, a| {
                e.mem.set_u32(form + 0x190, e.mem.u32(a[1]));
                Ret::default()
            });
            vec![form]
        })
        .run()
        .assert_same();
}
#[test]
fn activator_save_skips_null_links_and_copies_prompt_twice() {
    const EXTRA: &[u32] = &[
        0x0048_a520,
        0x0040_48e0,
        0x0051_10e0,
        0x0048_56f0,
        0x0040_37d0,
    ];
    Diff::new(entry!(0x0051_0f00, objects::save_activator(Ptr)))
        .family(&LEAVES)
        .goes_by_address(SAVE)
        .goes_by_address(EXTRA)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let form = record(e);
            for i in 0..5 {
                if mode != 0 && i != mode {
                    let target = e.mem.alloc(16);
                    e.mem.set_u32(target + 12, 0x100 + i);
                    e.mem.set_u32(form + 0x74 + i * 4, target);
                }
            }
            doubles(e, SAVE);
            doubles(e, EXTRA);
            doubles(e, &[0x0048_cca0]);
            e.register_double(0x0040_48e0, move |_, _| (mode & 3).into_ret());
            e.register_double(0x0051_10e0, |e, a| {
                e.mem.set_u32(a[1], 0x1234);
                a[1].into_ret()
            });
            vec![form]
        })
        .run()
        .assert_same();
}
