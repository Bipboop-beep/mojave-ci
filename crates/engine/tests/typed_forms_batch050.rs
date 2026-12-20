use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::models;
const MODES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
const TAGS: &[&[u8; 4]] = &[
    b"MODL", b"PNAM", b"MODD", b"MOSD", b"MODT", b"MODS", b"NONE", b"MODL", b"MODT",
];
fn object(e: &mut Engine, slot: u32, value: u32) -> u32 {
    let base = e.mem.alloc(32);
    let table = e.mem.alloc(slot + 4);
    e.mem.set_u32(base, table);
    e.mem.set_u32(table + slot, table);
    e.register_double(table, move |_, _| value.into_ret());
    base
}
#[test]
fn model_chunk_tags_exclude_pnam_and_mods() {
    Diff::new(entry!(0x0048_9280,models::is_model_chunk(u32)->bool))
        .inputs(&[MODES])
        .setup(|_, c| vec![u32::from_le_bytes(*TAGS[c.word(0) as usize])])
        .run()
        .assert_same();
}
#[test]
fn model_load_dispatches_name_flags_and_textures() {
    Diff::new(entry!(0x0048_92d0, models::load_model(Ptr, Ptr)))
        .goes_by_address(&[
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0048_93c0,
            0x0048_93e0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = object(e, 0x18, 0);
            let tag = u32::from_le_bytes(*TAGS[mode as usize]);
            e.register_double(0x0047_26b0, move |_, _| tag.into_ret());
            e.register_double(0x0040_1660, |_, _| 12u32.into_ret());
            e.register_double(0x0047_2890, |e, a| {
                e.mem.set_u8(a[1], 0xf1);
                true.into_ret()
            });
            e.register_double(0x0048_93c0, |e, a| {
                e.mem.set_u8(a[0] + 8, a[1] as u8);
                Ret::default()
            });
            e.register_double(0x0048_93e0, |_, _| Ret::default());
            vec![
                if mode == 7 { 0 } else { model },
                if mode == 8 { 0 } else { e.mem.alloc(8) },
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn model_compare_distinguishes_null_empty_and_different_paths() {
    Diff::new(entry!(0x0048_9480,models::different_model(Ptr,u32)->bool))
        .goes_by_address(&[0x00ec_43fb])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let path = e.mem.alloc(8);
            e.mem.set_u8(path, u8::from(mode > 3));
            let left = object(e, 0x14, if mode & 1 == 0 { 0 } else { path });
            let right = object(e, 0x14, if mode & 2 == 0 { 0 } else { path });
            e.register_double(0x00ec_43fb, move |_, _| {
                if mode == 0 { 0 } else { right }.into_ret()
            });
            e.register_double(0x0040_4dc0, move |_, _| {
                if mode == 7 { 0x100u32 } else { 0 }.into_ret()
            });
            vec![left, right]
        })
        .run()
        .assert_same();
}
fn heap(e: &mut Engine) {
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register_double(0x0040_1030, |_, _| Ret::default());
}
#[test]
fn texture_buffer_checks_table_settings_keys_and_missing_file_warnings() {
    Diff::new(entry!(
        0x0048_9670,
        models::decode_textures(Ptr, u32, u32, u32, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(&[
        0x0048_98f0,
        0x0048_98a0,
        0x0040_8d60,
        0x0040_1000,
        0x0048_9860,
        0x00af_6540,
        0x0048_98e0,
    ])
    .inputs(&[MODES])
    .setup(|e, c| {
        let mode = c.word(0);
        heap(e);
        let form = object(e, 0x130, 0x4567);
        e.mem.set_u32(form + 12, 0x3344);
        let settings = e.mem.alloc(2);
        e.mem.set_u8(settings, u8::from(mode != 2));
        e.mem.set_u8(settings + 1, u8::from(mode != 3));
        let bytes = e.mem.alloc(48);
        for i in 0..48 {
            e.mem.set_u8(bytes + i, (i + 1) as u8);
        }
        e.register_double(0x0048_98f0, move |_, _| {
            if mode == 0 { 0u32 } else { 0x1000 }.into_ret()
        });
        e.register_double(0x0048_98a0, move |_, _| (mode != 1).into_ret());
        e.register_double(0x0040_8d60, move |_, a| {
            (settings + u32::from(a[0] == 0x011c_555c)).into_ret()
        });
        e.register_double(0x0048_9860, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[5]);
            a[0].into_ret()
        });
        e.register_double(0x00af_6540, |e, a| {
            if e.mem.u32(a[2]) == 1 { 0u32 } else { 0x4567 }.into_ret()
        });
        e.register_double(0x0048_98e0, move |_, _| (mode != 4).into_ret());
        e.register_double(0x005b_5e40, |_, _| Ret::default());
        vec![
            e.mem.alloc(8),
            bytes,
            if mode == 8 { 0 } else { 2 },
            if mode == 6 { 0 } else { form },
            if mode == 5 { 0 } else { 0x1234 },
        ]
    })
    .run()
    .assert_same();
}
#[test]
fn texture_load_rejects_partial_records_and_reads_complete_chunks() {
    Diff::new(entry!(
        0x0048_9940,
        models::load_textures(Ptr, u32, u32, u32)
    ))
    .goes_by_address(&[0x0040_1660, 0x0040_3d30, 0x0047_2890, 0x0048_9670])
    .inputs(&[Input::Of(&[0, 23, 24, 25, 48])])
    .setup(|e, c| {
        let bytes = c.word(0);
        e.register_double(0x0040_1660, move |_, _| bytes.into_ret());
        e.register_double(0x0040_3d30, |_, a| a[0].into_ret());
        e.register_double(0x0047_2890, |e, a| {
            e.mem.set_u8(a[1], 0x41);
            true.into_ret()
        });
        e.register_double(0x0048_9670, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![e.mem.alloc(8), 123, 456, 789]
    })
    .run()
    .assert_same();
}
fn name_list(e: &mut Engine, mode: u32) -> u32 {
    let base = e.mem.alloc(24);
    let names = e.mem.alloc(8);
    e.mem.set_u32(names, 0x0062_0061);
    if mode != 0 {
        let next = e.mem.alloc(8);
        if mode != 1 {
            e.mem.set_u32(base + 4, names);
        }
        e.mem.set_u32(base + 8, next);
        e.mem.set_u32(next, names + 2);
    }
    heap(e);
    e.register_double(0x0044_a670, |_, _| 1u32.into_ret());
    e.register_double(0x0040_4dc0, move |_, a| {
        (mode == 3 || a[0] != names + 2).into_ret()
    });
    base
}
#[test]
fn models_clear_removes_every_node_before_releasing_texture_array() {
    Diff::new(entry!(0x0048_9b40, models::clear_models(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0063_f7b0, 0x0040_1030, 0x0048_a010])
        .inputs(&[MODES])
        .setup(|e, c| {
            let base = name_list(e, c.word(0));
            e.register_double(0x0063_f7b0, |e, a| {
                let next = e.mem.u32(a[0] + 4);
                let name = if next == 0 { 0 } else { e.mem.u32(next) };
                e.mem.set_u32(a[0], name);
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register_double(0x0048_a010, |_, _| Ret::default());
            vec![base]
        })
        .run()
        .assert_same();
}
#[test]
fn models_contains_skips_empty_names_and_compares_later_entries() {
    Diff::new(entry!(0x0048_9f20,models::contains_model(Ptr,u32)->bool))
        .family(&LEAVES)
        .inputs(&[MODES])
        .setup(|e, c| {
            vec![
                name_list(e, c.word(0)),
                if c.word(0) == 4 { 0 } else { 123 },
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn models_save_serializes_double_terminated_paths() {
    Diff::new(entry!(0x0048_9ba0, models::save_models(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_1000,
            0x0040_1030,
            0x0044_a670,
            0x0040_6d30,
            0x0048_56f0,
            0x0045_34f0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let base = name_list(e, c.word(0));
            e.register_double(0x0040_6d30, |e, a| {
                e.mem.set_u16(a[0], e.mem.u16(a[2]));
                0u32.into_ret()
            });
            e.register_double(0x0048_56f0, |e, a| {
                assert_eq!(e.mem.u16(a[1] + a[2] - 2), 0);
                Ret::default()
            });
            e.register_double(0x0045_34f0, |_, _| Ret::default());
            vec![base, 0x5a46_494e, 0x5446_494e]
        })
        .run()
        .assert_same();
}
#[test]
fn models_load_nifz_names_and_nift_arrays() {
    Diff::new(entry!(0x0048_9ce0, models::load_models(Ptr, u32, Ptr)))
        .goes_by_address(&[
            0x0047_26b0,
            0x0048_a0d0,
            0x0040_1660,
            0x0040_1000,
            0x0047_2890,
            0x0048_9fa0,
            0x0044_a670,
            0x0040_1030,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let base = name_list(e, 0);
            let tag = match mode {
                2 => b"NIFT",
                3 => b"????",
                _ => b"NIFZ",
            };
            e.register_double(0x0047_26b0, move |_, _| u32::from_le_bytes(*tag).into_ret());
            e.register_double(0x0040_1660, |_, _| 5u32.into_ret());
            e.register_double(0x0047_2890, move |e, a| {
                if mode != 4 {
                    e.mem.set_u32(a[1], 0x0062_0061);
                }
                e.mem.set_u8(a[1] + 4, 0);
                true.into_ret()
            });
            e.register_double(0x0048_a0d0, |_, _| Ret::default());
            e.register_double(0x0048_9fa0, |_, _| Ret::default());
            vec![
                base,
                if mode == 0 { 0 } else { base },
                if mode == 1 { 0 } else { 123 },
            ]
        })
        .run()
        .assert_same();
}
const ARRAY_CALLS: &[u32] = &[0x0048_a010, 0x0040_1000, 0x0048_8fd0];
fn array_world(e: &mut Engine, mode: u32) -> u32 {
    heap(e);
    e.register_double(0x0048_a010, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register_double(0x0048_8fd0, |_, a| a[0].into_ret());
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, mode + 1);
    array
}
#[test]
fn texture_array_copy_allocates_each_source_entry() {
    Diff::new(entry!(0x0048_a2c0, models::copy_texture_array(Ptr, u32)))
        .goes_by_address(ARRAY_CALLS)
        .goes_by_address(&[0x0048_99f0])
        .inputs(&[MODES])
        .setup(|e, c| {
            let count = c.word(0);
            let array = array_world(e, count);
            let source = e.mem.alloc(8);
            let entries = e.mem.alloc(32);
            e.mem.set_u32(source, count);
            e.mem.set_u32(source + 4, entries);
            for i in 0..count {
                e.mem.set_u32(entries + i * 4, 100 + i);
            }
            e.register_double(0x0048_99f0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![array, source]
        })
        .run()
        .assert_same();
}
#[test]
fn texture_array_load_tracks_offsets_names_and_swapped_counts() {
    Diff::new(entry!(
        0x0048_a0d0,
        models::load_texture_array(Ptr, u32, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(ARRAY_CALLS)
    .goes_by_address(&[
        0x0040_1660,
        0x0047_2890,
        0x0040_1460,
        0x0040_1680,
        0x0040_1080,
        0x00ec_43fb,
        0x0048_9670,
    ])
    .inputs(&[MODES])
    .setup(|e, c| {
        let mode = c.word(0);
        let array = array_world(e, mode);
        let owner = e.mem.alloc(24);
        e.mem.set_u32(owner + 4, 123);
        e.mem.set_u32(owner + 8, owner + 12);
        e.mem.set_u32(owner + 12, 456);
        e.register_double(0x0040_1660, |_, _| 78u32.into_ret());
        e.register_double(0x0047_2890, move |e, a| {
            let count = if mode == 0 { 0u32 } else { 2 };
            e.mem.set_u32(
                a[1],
                if mode & 1 == 0 {
                    count
                } else {
                    count.swap_bytes()
                },
            );
            e.mem.set_u8(a[1] + 4, 1);
            e.mem.set_u8(a[1] + 29, 2);
            true.into_ret()
        });
        e.register_double(0x0040_1460, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[1]));
            a[0].into_ret()
        });
        e.register_double(0x0040_1680, move |_, _| (mode & 1).into_ret());
        e.register_double(0x0040_1080, |e, a| {
            e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
            Ret::default()
        });
        e.register_double(0x0071_7e50, move |_, _| (owner + 4).into_ret());
        e.register_double(0x00ec_43fb, move |_, _| {
            if mode == 2 { 0 } else { owner }.into_ret()
        });
        e.register_double(0x0048_9670, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            e.mem.set_u32(a[0] + 4, a[4]);
            Ret::default()
        });
        vec![array, owner, 123]
    })
    .run()
    .assert_same();
}
