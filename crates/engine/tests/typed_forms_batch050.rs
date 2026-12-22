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
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}
use engine_typed::forms::texture_swaps;
fn swap_list(e: &mut Engine, mode: u32) -> u32 {
    let model = object(e, 0x14, 0x1234);
    let head = model + 0x18;
    let tail = e.mem.alloc(8);
    let set = e.mem.alloc(16);
    e.mem.set_u32(set + 12, 0x8877);
    if mode != 0 {
        for (node, index) in [(head, 0u32), (tail, 1u32)] {
            let entry = e.mem.alloc(0x88);
            e.mem.set_u32(node, entry);
            e.mem
                .set_u32(entry, if mode == 2 && index == 0 { 0 } else { set });
            e.mem.set_u32(
                entry + 4,
                if mode == 3 && index == 1 {
                    u32::MAX
                } else {
                    index
                },
            );
            e.mem.set_u32(entry + 8, 0x0063_6261);
        }
        e.mem.set_u32(head + 4, tail);
    }
    heap(e);
    e.register_double(0x0050_0940, |_, a| (a[0] + 24).into_ret());
    e.register_double(0x0044_a670, |_, _| 3u32.into_ret());
    e.register_double(0x0040_1460, |e, a| {
        for offset in 0..a[2] {
            e.mem.set_u8(a[0] + offset, e.mem.u8(a[1] + offset));
        }
        a[0].into_ret()
    });
    e.register_double(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let entry = if next == 0 { 0 } else { e.mem.u32(next) };
        e.mem.set_u32(a[0], entry);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(0x005b_5e40, |_, _| Ret::default());
    model
}
#[test]
fn swap_pack_records_lengths_ids_and_original_count_swaps() {
    Diff::new(entry!(0x0048_a590,texture_swaps::pack(Ptr,u32,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0050_0940,
            0x0044_a670,
            0x0040_1000,
            0x0040_1500,
            0x0040_1080,
            0x0040_1460,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = swap_list(e, mode);
            e.register_double(0x0040_1500, move |_, _| (mode & 1).into_ret());
            e.register_double(0x0040_1080, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                Ret::default()
            });
            vec![model, e.mem.alloc(4), e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}
#[test]
fn swap_unpack_rejects_truncation_and_accepts_legacy_indices() {
    Diff::new(entry!(0x0048_a7b0,texture_swaps::unpack(Ptr,u32,u32,u32)->bool))
        .goes_by_address(&[0x0040_1460, 0x0048_ae30])
        .inputs(&[MODES, Input::Of(&[0, 4, 5, 8, 10, 11, 14, 15, 18, 19, 32])])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = swap_list(e, 0);
            let data = e.mem.alloc(32);
            e.mem.set_u32(data, if mode == 2 { 2 } else { 1 });
            e.mem.set_u32(data + 4, if mode == 3 { 0x104 } else { 3 });
            e.mem
                .set_u32(data + 8, if mode == 4 { 0 } else { 0x0063_6261 });
            e.mem.set_u32(data + 11, if mode == 5 { 0 } else { 0x7890 });
            e.mem.set_u32(data + 15, 0x8000_0004);
            e.register_double(0x0048_ae30, |e, a| {
                e.mem.set_u32(a[0] + 8, a[2]);
                Ret::default()
            });
            vec![
                model,
                if mode == 0 { 0 } else { data },
                c.word(1),
                if mode == 1 { 14 } else { 15 },
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn swap_load_routes_numbered_chunks_and_falls_back_to_models() {
    Diff::new(entry!(0x0048_a990, texture_swaps::load(Ptr, Ptr)))
        .goes_by_address(&[
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0040_3570,
            0x0048_a7b0,
            0x0048_9280,
            0x0048_92d0,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let tags = [
                b"MODS", b"MO2S", b"MO3S", b"MO4S", b"MODL", b"PNAM", b"????", b"MODS", b"MODS",
            ];
            let tag = u32::from_le_bytes(*tags[mode as usize]);
            e.register_double(0x0047_26b0, move |_, _| tag.into_ret());
            e.register_double(0x0040_1660, |_, _| 17u32.into_ret());
            e.register_double(0x0047_2890, |e, a| {
                e.mem.set_u8(a[1] + 16, 1);
                true.into_ret()
            });
            e.register_double(0x0040_3570, |_, _| 0x1000_000fu32.into_ret());
            e.register_double(0x0048_a7b0, |_, _| false.into_ret());
            e.register_double(0x0048_9280, move |_, _| (mode == 4).into_ret());
            e.register_double(0x0048_92d0, |_, _| Ret::default());
            vec![
                if mode == 7 { 0 } else { 123 },
                if mode == 8 { 0 } else { 456 },
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn swap_clear_pops_and_releases_all_entries() {
    Diff::new(entry!(0x0048_ade0, texture_swaps::clear(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0063_f7b0, 0x0040_1030])
        .inputs(&[MODES])
        .setup(|e, c| vec![swap_list(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn swap_add_updates_existing_or_inserts_new_named_entry() {
    Diff::new(entry!(0x0048_ae30, texture_swaps::add(Ptr, u32, i32, u32)))
        .goes_by_address(&[0x0048_ad70, 0x0040_1000, 0x0048_af10, 0x0040_6d30])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = swap_list(e, mode);
            let found = e.mem.u32(model + 0x18);
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, 0x0063_6261);
            e.register_double(0x0048_ad70, move |_, _| {
                if mode == 3 { found } else { 0 }.into_ret()
            });
            e.register_double(0x0048_af10, |_, a| a[0].into_ret());
            e.register_double(0x0040_6d30, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[2]));
                0u32.into_ret()
            });
            e.register_double(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            vec![
                model,
                if mode == 0 { 0 } else { name },
                if mode == 2 { u32::MAX } else { 7 },
                if mode == 1 { 0 } else { 123 },
            ]
        })
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}
#[test]
fn swap_resolve_removes_missing_head_and_later_entries() {
    Diff::new(entry!(0x0048_aa80, texture_swaps::resolve(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0050_0940,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x00ec_43fb,
            0x0090_5330,
            0x0063_f7b0,
            0x0040_1030,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = swap_list(e, mode);
            let owner = object(e, 0x130, 0x1234);
            let calls = e.mem.alloc(4);
            e.register_double(0x0048_4e60, |_, _| 456u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) | 0x1000_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| a[0].into_ret());
            e.register_double(0x00ec_43fb, move |e, a| {
                let index = e.mem.u32(calls);
                e.mem.set_u32(calls, index + 1);
                if mode & (1 << index) == 0 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x0090_5330, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            vec![model, owner]
        })
        .run()
        .assert_same();
}
#[test]
fn swap_apply_reports_invalid_and_unused_indices_and_restores_warnings() {
    Diff::new(entry!(0x0048_afe0, texture_swaps::apply(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0046_e8a0,
            0x0043_b2b0,
            0x0048_b380,
            0x0050_0940,
            0x006f_9a80,
            0x0048_b130,
            0x0048_b460,
        ])
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let model = swap_list(e, mode);
            let warnings = e.mem.alloc(4);
            e.register_double(0x0046_e8a0, move |e, _| e.mem.u32(warnings).into_ret());
            e.register_double(0x0043_b2b0, |_, _| Ret::default());
            e.register_double(0x0048_b380, |e, a| {
                e.mem.set_u32(a[0] + 12, 0);
                a[0].into_ret()
            });
            e.register_double(0x006f_9a80, |e, a| {
                e.mem.set_u32(a[0] + 12, e.mem.u32(a[0] + 12) + 1);
                Ret::default()
            });
            e.register_double(0x0048_b130, move |e, a| {
                e.mem.set_u32(a[1] + 12, mode & 1);
                true.into_ret()
            });
            e.register_double(0x005b_5e40, move |e, _| {
                e.mem.set_u32(warnings, e.mem.u32(warnings) + 1);
                Ret::default()
            });
            e.register_double(0x0048_b460, |_, _| Ret::default());
            vec![model, if mode == 8 { 0 } else { 123 }]
        })
        .run()
        .assert_same();
}
#[test]
fn swap_visit_stops_on_last_match_and_filters_shader_types() {
    Diff::new(entry!(0x0048_b130,texture_swaps::visit_swap_node(u32,u32,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x00b6_6ad0,
            0x0043_b480,
            0x0043_b4a0,
            0x0048_b130,
            0x0085_3130,
            0x0059_3220,
            0x0045_0f90,
            0x00a5_9d30,
            0x0044_1110,
            0x0059_2d20,
            0x0048_b2f0,
            0x0040_5430,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .setup(|e, c| {
            let mode = c.word(0);
            let node = object(e, 0x18, u32::from(mode != 2));
            let table = e.mem.u32(node);
            e.mem.set_u32(table + 12, 0x00ab_0070);
            e.register_double(0x00ab_0070, move |_, _| {
                if mode >= 11 { 123u32 } else { 0 }.into_ret()
            });
            let shader = object(e, 0x108, 0);
            let swaps = e.mem.alloc(16);
            let entry = e.mem.alloc(12);
            e.mem.set_u32(entry, 0x3456);
            e.mem.set_u32(swaps + 12, 2);
            let index = e.mem.alloc(4);
            e.mem.set_u32(index, u32::MAX);
            e.register_double(0x0043_b480, |_, _| 3u32.into_ret());
            let child = object(e, 0x18, 1);
            let child_table = e.mem.u32(child);
            e.mem.set_u32(child_table + 12, 0x00ab_0074);
            e.register_double(0x00ab_0074, |_, _| 0u32.into_ret());
            e.register_double(0x0043_b4a0, move |_, a| {
                if a[1] == 0 { 0 } else { child }.into_ret()
            });
            e.register_double(0x0085_3130, move |e, a| {
                e.mem.set_u32(a[2], if mode == 4 { 0 } else { entry });
                (mode != 3).into_ret()
            });
            e.register_double(0x0059_3220, move |_, _| {
                if mode == 5 { 0x3456u32 } else { 0 }.into_ret()
            });
            e.register_double(0x0045_0f90, |_, _| Ret::default());
            e.register_double(0x00a5_9d30, move |_, _| {
                if mode == 6 { 0 } else { shader }.into_ret()
            });
            e.register_double(0x0044_1110, move |_, _| {
                if mode == 10 { 13 } else { mode }.into_ret()
            });
            e.register_double(0x0059_2d20, |_, _| 0x1111u32.into_ret());
            e.register_double(0x0048_b2f0, |_, _| Ret::default());
            e.register_double(0x00b6_6ad0, |_, _| Ret::default());
            e.register_double(0x0040_5430, move |e, a| {
                e.mem.set_u32(a[0] + 12, mode & 1);
                true.into_ret()
            });
            vec![
                if mode == 0 { 0 } else { node },
                if mode == 1 { 0 } else { swaps },
                index,
            ]
        })
        .run()
        .assert_same();
}
