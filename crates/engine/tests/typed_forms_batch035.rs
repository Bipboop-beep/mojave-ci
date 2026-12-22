use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{idle, quest_log, shared_queries, skill_topic};

fn idle_tree(e: &mut Engine, case: u32) -> (u32, u32) {
    let root = e.mem.alloc(0x70);
    let child = e.mem.alloc(0x70);
    e.register_double(0x0043_6aa0, |_, a| (a[0] + 0x30).into_ret());
    e.register_double(0x0068_0c30, move |_, a| {
        assert_eq!(&a[1..], &[11, 22]);
        (case != 1 && (case != 2 || a[0] != child + 0x30)).into_ret()
    });
    e.register_double(0x0080_41a0, move |_, a| {
        if a[0] == root { child } else { 0 }.into_ret()
    });
    (root, child)
}

#[test]
fn parent_check_depends_on_flag_and_local_result() {
    Diff::new(entry!(0x005f_f430,idle::conditions_pass(Ptr,u32,u32,u8)->bool))
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0043_6aa0, 0x0068_0c30, 0x0080_41a0])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 0x80])])
        .setup(|e, c| {
            let (root, _) = idle_tree(e, c.word(0));
            vec![root, 11, 22, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn select_checks_exclusions_and_prefers_the_first_playable_child() {
    Diff::new(entry!(0x005f_f2e0,idle::select(Ptr,u32,u32,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0043_6aa0,
            0x0068_0c30,
            0x005f_f280,
            0x005f_f1d0,
            0x005f_f4a0,
            0x005f_f4d0,
            0x005f_f2e0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let case = c.word(0);
            let (root, child) = idle_tree(e, case);
            if case == 7 {
                e.mem.set_u32(root + 8, 0x20);
            }
            e.register_double(0x005f_f280, move |_, _| (case < 5).into_ret());
            e.register_double(0x005f_f1d0, move |_, _| (case == 6).into_ret());
            e.register_double(0x005f_f4a0, move |_, a| {
                if a[0] == root && case < 3 { 3u32 } else { 0 }.into_ret()
            });
            e.register_double(0x005f_f4d0, move |_, a| {
                if a[1] == 1 { child } else { 0 }.into_ret()
            });
            let list = e.mem.alloc(8);
            let item = e.mem.alloc(4);
            e.mem.set_u32(list, item);
            e.mem.set_u32(item, if case == 3 { root } else { child });
            vec![root, 11, 22, if case >= 3 { list } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn text_setter_compares_the_stack_copy_before_writing() {
    let setup = |offset: u32| {
        move |e: &mut Engine, c: &engine_core::typed::diff::Case| {
            let idle = e.mem.alloc(0x520);
            let len = c.word(0);
            let text = e.mem.alloc(len + 1);
            for i in 0..len {
                e.mem.set_u8(text + i, 65);
            }
            let different = c.word(1);
            e.register_double(0x0044_a670, move |_, a| {
                assert_eq!(a, [text]);
                len.into_ret()
            });
            e.register_double(0x0040_6d30, move |e, a| {
                assert_eq!(&a[1..], &[len + 1, text]);
                for i in 0..=len {
                    let b = e.mem.u8(text + i);
                    e.mem.set_u8(a[0] + i, b);
                }
                0u32.into_ret()
            });
            e.register_double(0x0040_8a80, move |e, a| {
                assert_eq!((a[0], a[2]), (idle + offset, 1));
                assert_eq!(e.mem.u8(a[1] + len), 0);
                different.into_ret()
            });
            e.register_double(0x0040_37f0, move |e, a| {
                assert_eq!((a[0], a[2]), (idle + offset, 0));
                e.mem.set_u32(a[0], len + 1);
                true.into_ret()
            });
            vec![idle, text]
        }
    };
    Diff::new(entry!(0x0060_dab0,quest_log::set_quest_editor_id(Ptr,Ptr)->bool))
        .goes_by_address(&[0x0044_a670, 0x0040_6d30, 0x0040_8a80, 0x0040_37f0])
        .inputs(&[Input::Of(&[0, 15, 16, 31, 32]), Input::Of(&[0, 1])])
        .setup(setup(0x64))
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_84f0,skill_topic::set_editor_id(Ptr,Ptr)->bool))
        .goes_by_address(&[0x0044_a670, 0x0040_6d30, 0x0040_8a80, 0x0040_37f0])
        .inputs(&[Input::Of(&[0, 15, 16, 31, 32]), Input::Of(&[0, 1])])
        .setup(setup(0x40))
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f7f0,idle::set_idle_text(Ptr,u32)->bool))
        .goes_by_address(&[0x0044_a670, 0x0040_6d30, 0x0040_8a80, 0x0040_37f0])
        .inputs(&[Input::Of(&[0, 15, 16, 31, 32]), Input::Of(&[0, 1])])
        .setup(setup(0x4c))
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_5330,shared_queries::set_race_text(Ptr,u32)->bool))
        .goes_by_address(&[0x0044_a670, 0x0040_6d30, 0x0040_8a80, 0x0040_37f0])
        .inputs(&[Input::Of(&[0, 15, 16, 31, 32]), Input::Of(&[0, 1])])
        .setup(setup(0x50c))
        .run()
        .assert_same();
}

#[test]
fn race_texture_checks_bounds_and_falls_back_across_sexes() {
    Diff::new(entry!(0x0061_51f0,shared_queries::race_body_texture(Ptr,i32,i32)->u32))
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0040_48e0])
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 2]),
            Input::Of(&[1, 2, 3, 4, 5, 0x80000000]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let race = e.mem.alloc(0x520);
            let paths = c.word(2);
            e.register_double(0x0040_48e0, move |_, a| {
                let sex = u32::from(a[0] >= race + 0x380);
                ((paths >> sex) & 1).into_ret()
            });
            vec![race, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

fn reputation_case(e: &mut Engine, mode: u32, hook: u32) -> u32 {
    let form = e.mem.alloc(0x50);
    let mut slots = [0u32; 19];
    slots[18] = 0x0f00_1000;
    e.put_vtable(0x0f00_0000, &slots);
    e.mem.set_u32(form, 0x0f00_0000);
    e.mem.set_u32(form + 0x40, 10f32.to_bits());
    e.mem.set_u32(form + 0x44, 7f32.to_bits());
    e.mem.set_u32(form + 0x48, 3f32.to_bits());
    e.mem.set_u32(form + 0x4c, 7);
    e.register_double(0x0f00_1000, move |_, a| {
        assert_eq!(a, [form, 2]);
        Ret::default()
    });
    let seen = e.mem.alloc(4);
    e.register_double(0x0061_6950, move |e, _| {
        let n = e.mem.u32(seen);
        e.mem.set_u32(seen, n + 1);
        (if mode == 0 { 0 } else { n }).into_ret()
    });
    let setting = e.mem.alloc(4);
    e.register_double(0x0040_3e20, move |e, a| {
        let magnitude = match a[0] {
            0x011c_bc88 => 1.,
            0x011c_bcc8 => 2.,
            0x011c_ba70 => 3.,
            0x011c_bc54 => 4.,
            0x011c_bb70 => 5f32,
            _ => unreachable!(),
        };
        e.mem.set_u32(setting, magnitude.to_bits());
        setting.into_ret()
    });
    e.register_double(0x0040_3df0, |_, a| (a[0] + 1).into_ret());
    e.register_double(0x0040_8da0, |_, _| 0x7100u32.into_ret());
    e.register_double(0x0095_3c50, move |_, _| (mode == 1).into_ret());
    e.register_double(0x0070_50d0, move |_, _| (mode == 2).into_ret());
    for address in [0x0040_6d00, 0x0070_52f0, 0x0061_55f0, 0x0061_59e0] {
        e.register_double(address, |_, _| Ret::default());
    }
    for (at, size) in [(0x0101_2060, 8), (0x0101_62c0, 4), (0x011d_ea3c, 4)] {
        e.map(at, size);
    }
    e.set_global::<f64>(0x0101_2060, 0.0);
    e.mem.set_u32(0x0101_62c0, 0x7f80_1234);
    e.mem.set_u32(0x011d_ea3c, 0x4400);
    if hook != 0 {
        e.on_site_for_test(hook, |_, args| Some(args[1] ^ 0x5500));
    }
    form
}

#[test]
fn reputation_limits_notices_and_icon_sites() {
    use engine_typed::forms::reputation;
    const POINTS: &[u32] = &[1f32.to_bits(), 20f32.to_bits(), 0x7f80_4321, 0x8000_0000];
    const LEVELS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, u32::MAX];
    let setup = |sites: [u32; 2]| {
        move |e: &mut Engine, c: &engine_core::typed::diff::Case| {
            let which = c.word(0);
            let mode = c.word(2);
            let site = if mode == 0 {
                0
            } else {
                sites[usize::from(which == 1)]
            };
            vec![reputation_case(e, mode, site), which, c.word(1)]
        }
    };
    Diff::new(entry!(0x0061_5730, reputation::raise_points(Ptr, i32, f32)))
        .goes_by_address(&[
            0x0061_6950,
            0x0040_3e20,
            0x0040_3df0,
            0x0040_8da0,
            0x0095_3c50,
            0x0070_50d0,
            0x0061_59e0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, u32::MAX]),
            Input::Of(POINTS),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(setup([0x0061_594c, 0x0061_5855]))
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_5a00, reputation::lower_points(Ptr, i32, f32)))
        .goes_by_address(&[
            0x0061_6950,
            0x0040_3e20,
            0x0040_3df0,
            0x0040_8da0,
            0x0095_3c50,
            0x0070_50d0,
            0x0061_59e0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, u32::MAX]),
            Input::Of(POINTS),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(setup([0x0061_5c04, 0x0061_5b19]))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_5c90,
        reputation::raise_by_level(Ptr, i32, i32)
    ))
    .goes_by_address(&[
        0x0061_6950,
        0x0040_3e20,
        0x0040_3df0,
        0x0040_8da0,
        0x0095_3c50,
        0x0070_50d0,
        0x0061_59e0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, u32::MAX]),
        Input::Of(LEVELS),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(setup([0x0061_5f0b, 0x0061_5e06]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_5fa0,
        reputation::lower_by_level(Ptr, i32, i32)
    ))
    .goes_by_address(&[
        0x0061_6950,
        0x0040_3e20,
        0x0040_3df0,
        0x0040_8da0,
        0x0095_3c50,
        0x0070_50d0,
        0x0061_59e0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, u32::MAX]),
        Input::Of(LEVELS),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(setup([0x0061_6203, 0x0061_610a]))
    .run()
    .assert_same();
}

fn ranks(e: &mut Engine, fame: u32, infamy: u32) -> u32 {
    let form = e.mem.alloc(0x50);
    e.register_double(0x0061_6950, move |_, a| {
        assert_eq!(a[0], form);
        if a[1] == 1 { fame } else { infamy }.into_ret()
    });
    e.register_double(0x0040_3df0, |_, a| (a[0] + 4).into_ret());
    form
}

#[test]
fn reputation_text_and_title_tables() {
    use engine_typed::forms::reputation;
    const RANK: Input = Input::Of(&[0, 1, 2, 3]);
    Diff::new(entry!(0x0061_67d0,reputation::picture(Ptr)->u32))
        .goes_by_address(&[0x0061_6950, 0x0040_3df0])
        .inputs(&[RANK, RANK])
        .setup(|e, c| vec![ranks(e, c.word(0), c.word(1))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6890,reputation::title(Ptr)->u32))
        .goes_by_address(&[0x0061_6950, 0x0040_3df0])
        .inputs(&[RANK, RANK])
        .setup(|e, c| vec![ranks(e, c.word(0), c.word(1))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6a90,reputation::title_index(Ptr,i8)->u8))
        .goes_by_address(&[0x0061_6950])
        .inputs(&[RANK, RANK, Input::Of(&[0, 1, 2, 3, 255])])
        .setup(|e, c| vec![ranks(e, c.word(0), c.word(1)), c.word(2)])
        .run()
        .assert_same();
}

fn skill_pair(e: &mut Engine, case: u32) -> Vec<u32> {
    let skill = e.mem.alloc(0x60);
    let source = e.mem.alloc(0x64);
    let other = source + 4;
    e.register_double(0x00ec_43fb, move |_, a| {
        assert_eq!(a, [source, 0, 0x0118_3028, 0x0118_6518, 0]);
        if case == 0 { 0 } else { other }.into_ret()
    });
    e.register_double(0x0048_51b0, move |_, a| {
        assert_eq!(a, [skill, source]);
        Ret::default()
    });
    e.register_double(0x0048_5270, move |_, a| {
        assert_eq!(a, [skill, other]);
        (case == 1).into_ret()
    });
    e.register_double(0x005d_8a70, move |_, a| {
        assert_eq!(a, [other]);
        (other + 0x2c).into_ret()
    });
    e.register_double(0x0040_1460, move |e, a| {
        assert_eq!(a, [skill + 0x2c, other + 0x2c, 0x14]);
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register_double(0x00ec_4835, move |_, a| {
        assert_eq!(a, [skill + 0x2c, other + 0x2c, 0x14]);
        (case == 2).into_ret()
    });
    e.mem.set_u32(other + 0x3c, 0x1234_5678);
    e.put_vtable(0x0f00_0000, &[0, 0, 0x0f00_1010, 0x0f00_1020]);
    for offset in [0x40, 0x48, 0x50, 0x58] {
        e.mem.set_u32(skill + offset, 0x0f00_0000);
    }
    e.register_double(0x0f00_1010, move |e, a| {
        assert_eq!(a[1] - other, a[0] - skill);
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(0x0f00_1020, move |_, a| {
        assert_eq!(a[1] - other, a[0] - skill);
        (a[0] - skill == case).into_ret()
    });
    vec![skill, source]
}

#[test]
fn skill_copy_and_comparison_use_adjusted_components() {
    Diff::new(entry!(0x0061_8390, skill_topic::copy_skill(Ptr, Ptr)))
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_51b0,
            0x0048_5270,
            0x0040_1460,
            0x00ec_4835,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x40, 0x48, 0x50, 0x58])])
        .setup(|e, c| skill_pair(e, c.word(0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8430,skill_topic::skills_differ(Ptr,Ptr)->bool))
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_51b0,
            0x0048_5270,
            0x0040_1460,
            0x00ec_4835,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x40, 0x48, 0x50, 0x58])])
        .setup(|e, c| skill_pair(e, c.word(0)))
        .goes_by_address(&[0x005d_8a70])
        .run()
        .assert_same();
}

#[test]
fn topic_cleanup_drains_entries_and_skips_empty_info_slots() {
    Diff::new(entry!(0x0061_86d0, skill_topic::destroy_topic(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0061_8890,
            0x0063_f7b0,
            0x0048_3710,
            0x0040_37d0,
            0x0046_ffb0,
            0x0059_1300,
            0x0048_3630,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let topic = e.mem.alloc(0x60);
            let head = topic + 0x2c;
            let mode = c.word(0);
            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            let info = e.mem.alloc(8);
            e.put_vtable(0x0f00_0000, &[0, 0, 0, 0, 0x0f00_1000]);
            e.mem.set_u32(info, 0x0f00_0000);
            if mode >= 2 {
                e.mem.set_u32(head, first);
            }
            e.mem.set_u32(first + 16, 3);
            e.register_double(0x005d_8a70, move |_, _| {
                if mode == 0 { 0 } else { head }.into_ret()
            });
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0061_9f20, move |_, a| {
                if a[1] == 1 { info } else { 0 }.into_ret()
            });
            e.register_double(0x0061_bd20, move |e, a| {
                assert_eq!(a[1], 1);
                e.mem.set_u32(a[2], info);
                Ret::default()
            });
            e.register_double(0x0063_f7b0, move |e, a| {
                assert_eq!(a, [head]);
                let next = if mode == 3 && e.mem.u32(head) == first {
                    second
                } else {
                    0
                };
                e.mem.set_u32(head, next);
                Ret::default()
            });
            for address in [
                0x0f00_1000,
                0x0061_f340,
                0x0061_8890,
                0x0048_3710,
                0x0040_37d0,
                0x0046_ffb0,
                0x0059_1300,
                0x0048_3630,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            vec![topic]
        })
        .goes_by_address(&[0x005d_8a70, 0x0061_bd20, 0x0061_f340, 0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn topic_load_tracks_quest_entries_merges_info_and_restores_defaults() {
    Diff::new(entry!(0x0061_8aa0,skill_topic::load_topic(Ptr,Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0061_95d0,
            0x0047_2660,
            0x0048_5110,
            0x0084_54f0,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0048_7050,
            0x0047_27f0,
            0x0048_4e60,
            0x0048_5d50,
            0x006c_f4c0,
            0x006a_7af0,
            0x0061_bf70,
            0x0061_9010,
            0x0047_26f0,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let topic = e.mem.alloc(0x60);
            let file = e.mem.alloc(8);
            let entry = e.mem.alloc(0x40);
            let records = e.mem.alloc(48);
            e.map(0x011c_beb0, 4);
            e.map(0x0119_a41c, 64);
            e.mem
                .set_u32(topic + 12, if mode == 4 { 0x7ff } else { 0x800 });
            e.mem.set_u32(topic + 0x2c, entry);
            let row = e.mem.alloc(12);
            e.mem.set_u32(row, topic);
            e.mem.set_u32(row + 8, 0xabc0);
            e.mem.set_u32(0x0119_a41c + 12, 1);
            e.mem.set_u32(0x0119_a43c + 12, row);
            let mut slots = [0u32; 78];
            slots[0x134 / 4] = 0x0f00_1000;
            slots[0xe0 / 4] = 0x0f00_1010;
            e.put_vtable(0x0f00_0000, &slots);
            e.mem.set_u32(topic, 0x0f00_0000);
            e.register_double(0x0047_2660, move |_, _| {
                if mode == 0 { 0u32 } else { 0x145 }.into_ret()
            });
            e.register_double(0x005d_8a70, move |_, _| (topic + 0x2c).into_ret());
            e.register_double(0x0047_26b0, move |e, _| {
                const TAGS: [&[u8; 4]; 15] = [
                    b"EDID",
                    b"OBND",
                    b"FULL",
                    b"DATA",
                    b"PNAM",
                    b"TDUM",
                    b"XIDX",
                    b"INFC",
                    b"QSTI",
                    b"INFX",
                    b"INFC",
                    b"INFC",
                    b"INFX",
                    b"XXXX",
                    b"\0\0\0\0",
                ];
                if mode == 1 {
                    0
                } else {
                    u32::from_le_bytes(*TAGS[e.mem.u32(file) as usize])
                }
                .into_ret()
            });
            e.register_double(0x0047_26f0, move |e, _| {
                let n = e.mem.u32(file) + 1;
                e.mem.set_u32(file, n);
                (n < 14 || mode == 4).into_ret()
            });
            e.register_double(0x0040_1660, |_, _| 16u32.into_ret());
            e.register_double(0x0047_2890, |e, a| {
                e.mem.set_u8(a[1], 65);
                true.into_ret()
            });
            e.register_double(0x0047_27f0, move |e, a| {
                let n = e.mem.u32(file);
                e.mem
                    .set_u32(a[1], if n == 11 && mode == 4 { 10 } else { n });
                true.into_ret()
            });
            e.register_double(0x0048_4e60, |_, _| 0x77u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], id | 0x0100_0000);
                Ret::default()
            });
            e.register_double(0x0061_95d0, move |_, _| {
                if mode == 2 { 0 } else { entry }.into_ret()
            });
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x006c_f4c0, move |e, a| {
                let n = e.mem.u32(a[0] + 8);
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(a[1] + offset);
                    e.mem.set_u32(records + 12 * n + offset, word);
                }
                e.mem.set_u32(a[0] + 8, n + 1);
                n.into_ret()
            });
            e.register_double(0x006a_7af0, move |_, a| (records + 12 * a[1]).into_ret());
            e.register_double(0x0061_bf70, |e, a| {
                assert_eq!(&a[1..], &[1, 1]);
                e.mem.set_u32(a[0] + 8, 1);
                Ret::default()
            });
            for address in [
                0x0048_5110,
                0x0084_54f0,
                0x0048_7050,
                0x0061_9010,
                0x0048_4ab0,
                0x0086_4280,
                0x0060_0ab0,
                0x0f00_1000,
                0x0f00_1010,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            vec![topic, file]
        })
        .goes_by_address(&[0x005d_8a70, 0x0060_0ab0, 0x0071_7e50, 0x0086_4280])
        .run()
        .assert_same();
}
#[test]
fn reset_quest_clears_stages_targets_and_existing_locals() {
    Diff::new(entry!(0x0060_d720, quest_log::reset_quest(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x005d_43c0,
            0x0067_fdb0,
            0x0040_7800,
            0x007b_3fa0,
            0x005d_43e0,
            0x005e_c5d0,
            0x005a_bf60,
            0x0060_d8d0,
            0x0060_c9c0,
            0x0060_ca30,
            0x0060_caf0,
            0x005e_c700,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let quest = e.mem.alloc(0x70);
            let stage = e.mem.alloc(16);
            let entry = e.mem.alloc(0x70);
            let mode = c.word(0);
            e.mem.set_u8(quest + 0x60, 55);
            e.mem.set_u32(quest + 0x1c, 0x5000);
            if mode != 0 {
                e.mem.set_u32(quest + 0x44, stage);
                e.mem.set_u32(quest + 0x4c, entry);
                e.mem.set_u32(stage + 4, entry);
            }
            if mode > 1 {
                e.mem.set_u32(entry + 0x68, 0x4500);
            }
            if mode == 3 {
                e.mem.set_u32(quest + 0x5c, 0x5500);
            }
            e.register_double(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
            e.register_double(0x005d_43e0, |_, a| (a[0] + 0x4c).into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0040_7800, |e, a| {
                e.mem.set_u32(a[0] + 0x68, a[1]);
                Ret::default()
            });
            e.register_double(0x005a_bf60, |_, a| {
                assert_eq!(a, [0x5000]);
                0x5600u32.into_ret()
            });
            e.register_double(0x0060_d8d0, move |_, _| (mode == 3).into_ret());
            for addr in [
                0x0067_fdb0,
                0x007b_3fa0,
                0x005e_c5d0,
                0x0041_af70,
                0x0061_9b60,
                0x0060_c9c0,
                0x0060_ca30,
                0x0060_caf0,
                0x005e_c700,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![quest]
        })
        .goes_by_address(&[0x0061_9b60, 0x0071_7e50])
        .run()
        .assert_same();
}

fn target_list(e: &mut Engine, mode: u32) -> Vec<u32> {
    let quest = e.mem.alloc(0x70);
    let list = e.mem.alloc(16);
    let objective = e.mem.alloc(0x40);
    let target = e.mem.alloc(16);
    e.mem.set_u32(quest + 0x4c, objective);
    e.mem.set_u32(objective + 0x20, u32::from(mode != 1));
    e.mem.set_u32(objective + 0x14, target);
    if mode != 2 {
        e.mem
            .set_u32(list, if mode == 3 { objective } else { target });
    }
    if mode == 4 {
        e.mem.set_u32(list + 4, list + 8);
        e.mem.set_u32(list + 8, target);
    }
    e.register_double(0x005d_43e0, |_, a| (a[0] + 0x4c).into_ret());
    e.register_double(0x005f_65d0, move |_, a| {
        assert_eq!(a[1], quest + 0x4c);
        (mode != 5).into_ret()
    });
    e.register_double(0x007d_6bb0, |_, a| (a[0] + 0x14).into_ret());
    e.register_double(0x0061_01b0, |_, _| 0x88u32.into_ret());
    e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0068_0c30, move |_, a| {
        assert_eq!(a, [target + 4, 0x88, 0]);
        (mode != 6).into_ret()
    });
    e.register_double(0x0047_0470, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register_double(0x0059_e400, move |_, _| (mode == 1).into_ret());
    e.register_double(0x005e_c500, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    vec![quest, if mode == 0 { 0 } else { list }, 0x7700]
}

#[test]
fn targets_match_checks_missing_extra_and_filtered_entries() {
    Diff::new(entry!(0x0060_efd0,quest_log::targets_match(Ptr,u32,u32)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x005d_43e0,
            0x005f_65d0,
            0x007d_6bb0,
            0x0061_01b0,
            0x0068_0c30,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| target_list(e, c.word(0)))
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn set_targets_checks_jip_minimap_after_early_exits() {
    Diff::new(entry!(
        0x0060_f110,
        quest_log::set_quest_targets(Ptr, u32, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x0047_0470,
        0x0059_e400,
        0x005d_43e0,
        0x005f_65d0,
        0x005e_c500,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 5, 7]),
        Input::Of(&[0, engine_core::extend::jip_patches::INSTALLED]),
    ])
    .setup(|e, c| {
        e.set_jip_patches(c.word(1));
        e.map(0x011d_ea3c, 4);
        e.on_site_for_test(0x0060_f13a, |e, a| {
            assert!(a.is_empty());
            e.mem.set_u32(0x011d_ea3c, 1);
            None
        });
        target_list(e, c.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn quest_log_filters_seen_quests_and_inserts_at_either_end() {
    Diff::new(entry!(
        0x0060_d8f0,
        quest_log::fill_quest_log(Ptr, u32, u8, u8, u8)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x0047_0470,
        0x0096_a2d0,
        0x0060_da90,
        0x005e_3fa0,
        0x0059_e400,
        0x005f_65d0,
        0x0060_fdb0,
        0x0090_5820,
        0x0046_ffb0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let list = e.mem.alloc(8);
        let nodes = e.mem.alloc(32);
        let objectives = e.mem.alloc(4 * 0x70);
        for i in 0..4 {
            e.mem.set_u32(nodes + i * 8, objectives + i * 0x70);
            if i < 3 {
                e.mem.set_u32(nodes + i * 8 + 4, nodes + i * 8 + 8);
            }
            if i != 0 {
                e.mem.set_u32(objectives + i * 0x70 + 0x68, 0x3333);
            }
        }
        e.map(0x011d_ea3c, 4);
        e.mem.set_u32(0x011d_ea3c, 0x4000);
        e.register_double(0x0060_da90, move |_, _| nodes.into_ret());
        e.register_double(0x005e_3fa0, move |_, a| {
            match (a[0] - objectives) / 0x70 {
                0 => 0u32,
                1 | 2 => 0x5000,
                _ => 0x6000,
            }
            .into_ret()
        });
        e.register_double(0x0059_e400, |_, a| (a[0] == 0x5000).into_ret());
        e.register_double(0x005f_65d0, |e, a| {
            (e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
        });
        e.register_double(0x0060_fdb0, move |_, _| u32::from(mode != 5).into_ret());
        for addr in [0x005a_e3d0, 0x0090_5820] {
            e.register_double(addr, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], v);
                Ret::default()
            });
        }
        for addr in [0x0047_0470, 0x0096_a2d0, 0x0046_ffb0] {
            e.register_double(addr, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
        }
        vec![
            if mode == 0 { 0 } else { list },
            if mode == 2 { 0x5000 } else { 0 },
            c.word(1),
            c.word(2),
            u32::from(mode == 4),
        ]
    })
    .goes_by_address(&[0x005a_e3d0])
    .run()
    .assert_same();
}

#[test]
fn quest_save_size_wraps_and_reports_with_or_without_a_record() {
    Diff::new(entry!(0x0060_dba0,quest_log::quest_save_size(Ptr,u32)->u16))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0048_4bf0,
            0x0086_2110,
            0x005d_43c0,
            0x005a_94f0,
            0x0040_8d60,
            0x004f_d3e0,
            0x0048_39c0,
        ])
        .inputs(&[
            Input::Of(&[0, 2, 0x8000_0000, 0x4000_0000, 0xc000_0002]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let quest = e.mem.alloc(0x70);
            let stage = e.mem.alloc(16);
            let record = e.mem.alloc(12);
            let form = e.mem.alloc(8);
            let enabled = e.mem.alloc(4);
            let mode = c.word(1);
            e.map(0x011d_e45c, 4);
            e.mem.set_u32(0x011d_e45c, 0x9900);
            e.mem.set_u32(quest + 0x44, stage);
            e.mem.set_u32(quest + 0x5c, 0x3400);
            e.mem.set_u8(enabled, u8::from(mode != 0));
            e.mem.set_u32(record, 0x1101);
            e.mem.set_u32(record + 5, 0xabcd);
            let mut slots = [0u32; 77];
            slots[76] = 0x0f00_1000;
            e.put_vtable(0x0f00_0000, &slots);
            e.mem.set_u32(form, 0x0f00_0000);
            e.register_double(0x0f00_1000, |_, _| 0x5050u32.into_ret());
            e.register_double(0x0048_4bf0, move |_, _| {
                if mode == 3 { 0xfffeu32 } else { 10 }.into_ret()
            });
            e.register_double(0x0086_2110, move |_, _| (mode >= 2).into_ret());
            e.register_double(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x005a_e380, move |_, _| {
                if mode == 3 { u32::MAX } else { 3 }.into_ret()
            });
            e.register_double(0x005a_94f0, |_, _| 8u32.into_ret());
            e.register_double(0x0040_8d60, move |_, _| enabled.into_ret());
            e.register_double(0x004f_d3e0, move |_, _| {
                if mode == 1 { 0 } else { record }.into_ret()
            });
            e.register_double(0x0048_39c0, move |_, _| form.into_ret());
            vec![quest, c.word(0)]
        })
        .goes_by_address(&[0x005a_e380, 0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn revert_quest_deletes_before_unlinking_and_tests_each_flag() {
    Diff::new(entry!(0x0060_ee40, quest_log::revert_quest(Ptr, Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0045_34f0,
            0x0042_ce30,
            0x0042_80f0,
            0x0067_fdb0,
            0x007b_3fa0,
            0x0040_7800,
            0x005a_a090,
            0x0050_f9c0,
        ])
        .inputs(&[
            Input::Of(&[0, 0x8000_0000, 0x4000_0000, 0x2000_0000, 0xe000_0000]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let quest = e.mem.alloc(0x70);
            let buffer = e.mem.alloc(4);
            let stage = e.mem.alloc(16);
            let entry = e.mem.alloc(0x70);
            e.mem.set_u32(buffer, c.word(0));
            e.mem.set_u32(quest + 0x44, stage);
            e.mem.set_u32(quest + 0x4c, entry);
            e.mem.set_u8(quest + 0x60, 11);
            e.mem.set_u32(stage + 4, entry);
            if c.word(1) != 0 {
                e.mem.set_u32(entry + 0x68, 0x9988);
                e.mem.set_u32(quest + 0x5c, 0x1234);
            }
            e.register_double(0x0042_ce30, |e, a| {
                let flags = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], flags);
                a[1].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| (e.mem.u32(a[0]) & a[1] != 0).into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x007b_3fa0, move |e, a| {
                assert_eq!(e.mem.u32(entry + 0x68), a[0]);
                0u32.into_ret()
            });
            e.register_double(0x0040_7800, |e, a| {
                e.mem.set_u32(a[0] + 0x68, a[1]);
                Ret::default()
            });
            for addr in [0x0045_34f0, 0x0067_fdb0, 0x005a_a090, 0x0050_f9c0] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![quest, buffer]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn save_quest_writes_nested_counts_optional_objects_and_active_objectives() {
    Diff::new(entry!(0x0060_e810, quest_log::save_quest(Ptr, Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0048_4d60,
            0x0042_8110,
            0x0042_80f0,
            0x0086_5e50,
            0x0086_5f20,
            0x0086_5ff0,
            0x0093_73f0,
            0x005d_c960,
            0x005d_c980,
            0x005a_9db0,
        ])
        .inputs(&[
            Input::Of(&[0, 6, 0x8000_0000, 0x4000_0000, 0x2000_0000, 0xe000_0006]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let quest = e.mem.alloc(0x70);
            let stage = e.mem.alloc(24);
            let entry = e.mem.alloc(0x70);
            let buffer = e.mem.alloc(0x100);
            let object = e.mem.alloc(4);
            e.mem.set_u32(buffer, c.word(0));
            e.mem.set_u32(buffer + 4, 8);
            e.mem.set_u8(quest + 0x3c, 0x45);
            e.mem.set_u32(quest + 0x40, 0x1234);
            if c.word(1) != 0 {
                e.mem.set_u32(quest + 0x44, stage);
                e.mem.set_u32(quest + 0x4c, entry);
                e.mem.set_u32(stage + 4, entry);
                e.mem.set_u32(entry + 4, 0x5555);
            }
            if c.word(1) == 2 {
                e.mem.set_u32(entry + 0x68, object);
                e.mem.set_u32(object, 0x3456);
                e.mem.set_u32(entry + 0x20, 3);
            }
            e.register_double(0x0042_8110, |e, a| {
                let v = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], v);
                a[1].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| (e.mem.u32(a[0]) & a[1] != 0).into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0086_5f20, |e, a| {
                let offset = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, offset + 4);
                offset.into_ret()
            });
            e.register_double(0x0086_5ff0, |e, a| {
                e.mem.set_u32(a[0] + a[2], a[1]);
                Ret::default()
            });
            e.register_double(0x0086_5e50, |e, a| {
                let offset = e.mem.u32(a[0] + 4);
                for i in 0..a[2] {
                    let b = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + offset + i, b);
                }
                e.mem.set_u32(a[0] + 4, offset + a[2]);
                Ret::default()
            });
            for (addr, v) in [
                (0x0048_4d60, 0u32),
                (0x0093_73f0, 8),
                (0x005d_c960, 9),
                (0x005d_c980, 10),
                (0x005a_9db0, 0),
            ] {
                e.register_double(addr, move |_, _| v.into_ret());
            }
            vec![quest, buffer]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}

fn quest_stream(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let quest = e.mem.alloc(0x80);
    let stream = e.mem.alloc(0x200);
    let stage = e.mem.alloc(0x20);
    let entry = e.mem.alloc(0x70);
    let object = e.mem.alloc(4);
    let locals = e.mem.alloc(0x20);
    let record = e.mem.alloc(12);
    let data = stream + 0x40;
    e.map(0x011d_e45c, 4);
    e.mem.set_u32(0x011d_e45c, stream);
    e.mem.set_u32(stream + 4, data);
    e.mem.set_u8(stream + 8, u8::from(mode >= 2));
    e.mem.set_u32(quest + 0x44, stage);
    e.mem.set_u32(stage + 4, entry);
    e.mem.set_u8(quest + 0x3c, 0x55);
    e.mem.set_u32(record, 0x9911);
    e.mem.set_u32(record + 5, 0xaabb);
    e.mem.set_u8(record + 9, 0x4d);
    if mode == 1 || mode == 3 {
        e.mem.set_u32(entry + 0x68, object);
        e.mem.set_u32(quest + 0x5c, locals);
    }
    e.mem.set_u32(object, 0x1234);
    let mut slots = [0u32; 79];
    slots[76] = 0x0f00_1000;
    slots[78] = 0x0f00_1010;
    e.put_vtable(0x0f00_0000, &slots);
    e.mem.set_u32(quest, 0x0f00_0000);
    for addr in [0x0f00_1000, 0x0f00_1010] {
        e.register_double(addr, |_, _| 0x7700u32.into_ret());
    }
    e.register_double(0x0086_2110, move |_, _| (mode >= 2).into_ret());
    e.register_double(0x0082_5c00, move |e, _| e.mem.u32(stream + 4).into_ret());
    e.register_double(0x0040_8d60, move |_, _| (stream + 8).into_ret());
    for addr in [0x004f_d3e0, 0x004f_d3c0] {
        e.register_double(addr, move |_, _| {
            if mode == 3 { record } else { 0 }.into_ret()
        });
    }
    e.register_double(0x0048_39c0, move |_, _| quest.into_ret());
    e.register_double(0x008d_f040, |_, _| 5u32.into_ret());
    e.register_double(0x005a_8080, move |_, _| (quest + 0x3c).into_ret());
    e.register_double(0x005d_43c0, move |_, _| (quest + 0x44).into_ret());
    e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0060_db40, move |_, _| {
        if mode == 2 { 0 } else { stage }.into_ret()
    });
    e.register_double(0x0060_f2c0, move |_, _| {
        if mode == 4 { 0 } else { entry }.into_ret()
    });
    e.register_double(0x0060_c8e0, move |_, _| entry.into_ret());
    e.register_double(0x0040_1000, move |e, a| {
        if mode == 5 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
    });
    e.register_double(0x004b_0fa0, |e, a| {
        e.mem.set_u32(a[0], 0);
        a[0].into_ret()
    });
    e.register_double(0x004b_1000, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], v);
        a[0].into_ret()
    });
    e.register_double(0x004b_1030, |e, a| e.mem.u16(a[0]).into_ret());
    e.register_double(0x004b_1050, |e, a| e.mem.u16(a[0] + 2).into_ret());
    e.register_double(0x0040_7800, |e, a| {
        e.mem.set_u32(a[0] + 0x68, a[1]);
        Ret::default()
    });
    e.register_double(0x005a_8b80, |_, a| a[0].into_ret());
    e.register_double(0x0067_fdb0, |e, a| {
        e.mem.set_u8(a[0] + 1, a[1] as u8);
        Ret::default()
    });
    e.register_double(0x0050_f9c0, |e, a| {
        e.mem.set_u32(a[0] + 0x20, a[1]);
        Ret::default()
    });
    for addr in [
        0x0048_4c20,
        0x0048_4c50,
        0x0048_4da0,
        0x0048_3710,
        0x005a_9670,
        0x005a_9950,
        0x005a_9f20,
        0x005a_8bc0,
        0x0041_af70,
        0x0060_e680,
        0x0060_d670,
        0x007b_3fa0,
        0x005b_5e40,
        0x0084_5cc0,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    for addr in [
        0x0048_4ce0,
        0x0085_79b0,
        0x0048_4d00,
        0x0085_79e0,
        0x0086_4980,
    ] {
        e.register_double(addr, move |e, a| {
            let pos = e.mem.u32(stream + 4);
            let (src, dst) = if matches!(addr, 0x0048_4ce0 | 0x0085_79b0) {
                (a[1], pos)
            } else {
                (pos, a[1])
            };
            for i in 0..a[2] {
                let b = e.mem.u8(src + i);
                e.mem.set_u8(dst + i, b);
            }
            e.mem.set_u32(stream + 4, pos + a[2]);
            Ret::default()
        });
    }
    (quest, stream, data)
}

const QUEST_IO: &[u32] = &[
    0x0048_4c20,
    0x0048_4c50,
    0x0048_4da0,
    0x0048_3710,
    0x005a_9670,
    0x005a_9950,
    0x005a_9f20,
    0x005a_8bc0,
    0x0060_e680,
    0x0060_d670,
    0x007b_3fa0,
    0x0048_4ce0,
    0x0085_79b0,
    0x0048_4d00,
    0x0085_79e0,
    0x0086_4980,
    0x0086_2110,
    0x0082_5c00,
    0x0040_8d60,
    0x004f_d3e0,
    0x004f_d3c0,
    0x0048_39c0,
    0x008d_f040,
    0x005a_8080,
    0x005d_43c0,
    0x0060_db40,
    0x0060_f2c0,
    0x0060_c8e0,
    0x0040_1000,
    0x004b_0fa0,
    0x004b_1000,
    0x004b_1030,
    0x004b_1050,
    0x0040_7800,
    0x005a_8b80,
    0x0067_fdb0,
    0x0050_f9c0,
];

#[test]
fn legacy_quest_save_patches_sizes_counts_and_missing_values() {
    Diff::new(entry!(0x0060_dd50, quest_log::save_legacy_quest(Ptr, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(QUEST_IO)
        .goes_by_address(&[0x0093_73f0, 0x005d_c960, 0x005d_c980])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 0xc000_0002])])
        .setup(|e, c| {
            let (quest, _, _) = quest_stream(e, c.word(0));
            for (addr, v) in [(0x0093_73f0, 4u32), (0x005d_c960, 2), (0x005d_c980, 9)] {
                e.register_double(addr, move |_, _| v.into_ret());
            }
            vec![quest, c.word(1)]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn legacy_quest_load_handles_block_mismatches_and_item_replacement() {
    Diff::new(entry!(
        0x0060_e0d0,
        quest_log::load_legacy_quest(Ptr, u32, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(QUEST_IO)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (quest, _, mut data) = quest_stream(e, mode);
        if mode >= 2 {
            e.mem.set_u32(data, if mode == 4 { 0x424c_4f4b } else { 0 });
            e.mem.set_u16(data + 4, if mode == 3 { 4 } else { 20 });
            data += 6;
        }
        for (i, b) in (0u32..).zip([0x77, 1, 4, 2, 1, 9]) {
            e.mem.set_u8(data + i, b);
        }
        e.mem
            .set_u32(data + 6, if c.word(1) == 0 { 0 } else { 0x1234_0000 });
        vec![quest, 0xc000_0002, 17]
    })
    .run()
    .assert_same();
}

#[test]
fn quest_buffer_load_consumes_missing_stages_and_temporary_locals() {
    Diff::new(entry!(0x0060_eaf0, quest_log::load_quest(Ptr, Ptr)))
        .goes_by_address(QUEST_IO)
        .goes_by_address(&[0x0042_8110, 0x0042_80f0, 0x0086_4a60])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (quest, buffer, data) = quest_stream(e, c.word(0));
            let present = c.word(1);
            e.mem.set_u32(buffer, 0xe000_0006);
            e.mem.set_u8(data, 0x55);
            e.mem.set_u32(data + 1, 0x1234);
            e.mem.set_u8(data + 5, 4);
            e.mem.set_u8(data + 6, 2);
            e.mem.set_u8(data + 7, 9);
            e.mem.set_u8(data + 8, present as u8);
            if present != 0 {
                e.mem.set_u32(data + 9, 0x3344);
            }
            let pair = data + 9 + 4 * present;
            e.mem.set_u32(pair, 0x334455);
            e.mem.set_u32(pair + 4, 3);
            e.register_double(0x0042_8110, |e, a| {
                let v = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], v);
                a[1].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| (e.mem.u32(a[0]) & a[1] != 0).into_ret());
            e.register_double(0x0086_4a60, |_, _| 1u32.into_ret());
            vec![quest, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn topic_initialization_resolves_links_quests_and_live_infos_once() {
    Diff::new(entry!(0x0061_9030, skill_topic::initialize_topic(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0040_13e0,
            0x006a_7af0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0061_bf70,
            0x0048_4e60,
            0x0048_5d50,
            0x0067_3400,
            0x0061_9410,
            0x0095_2830,
            0x0048_4ab0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
        .setup(|e, c| {
            let mode = c.word(0);
            let player = c.word(1) != 0;
            let topic = e.mem.alloc(0x40);
            let entry = e.mem.alloc(0x34);
            let node = e.mem.alloc(8);
            let info = e.mem.alloc(0x20);
            let items = e.mem.alloc(8);
            let link = e.mem.alloc(12);
            let vtable = e.mem.alloc(0x134);
            e.mem.set_u32(topic, vtable);
            e.mem.set_u32(info, vtable);
            e.mem.set_u32(vtable + 0x88, 0x00ff_a100);
            e.mem.set_u32(vtable + 0x130, 0x00ff_a110);
            e.mem.set_u32(node, entry);
            e.mem.set_u32(entry + 8, items);
            e.mem.set_u32(items, info);
            e.mem
                .set_u32(entry + 16, if mode == 3 || mode == 4 { 1 } else { 2 });
            e.mem.set_u32(entry + 0x24, 1);
            e.mem.set_u32(link, 0x1234);
            match mode {
                2 => e.mem.set_u32(entry + 0x2c, 23),
                3 => e.mem.set_u32(info + 8, 0x20),
                4 => (),
                5 => e.mem.set_u8(entry + 0x30, 1),
                _ => e.mem.set_u32(entry, 42),
            }
            e.map(0x011d_ea3c, 4);
            e.mem.set_u32(0x011d_ea3c, 0x1234_5678);
            e.register_double(0x0040_13e0, move |_, _| (mode == 0).into_ret());
            e.register_double(0x005d_8a70, move |_, _| node.into_ret());
            e.register_double(0x006a_7af0, move |_, a| {
                assert_eq!(a[1], 0);
                link.into_ret()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                match (a[0], mode) {
                    (0x1234, 6) => 0,
                    (0x1234, 7) => info + 16,
                    (0x1234, _) => info,
                    _ => a[0] + 0x1000,
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0061_bf70, |e, a| {
                e.mem.set_u32(a[0] + 8, 0);
                Ret::default()
            });
            e.register_double(0x0048_4e60, |_, _| 0x123u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) | 0x0200_0000);
                Ret::default()
            });
            for addr in [
                0x00ff_a110,
                0x005b_5e40,
                0x0061_bdc0,
                0x0086_4280,
                0x00ff_a100,
                0x0095_2830,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0067_3400, |e, a| {
                e.mem.set_u32(a[0] + 12, a[1]);
                Ret::default()
            });
            e.register_double(0x0061_f340, |e, a| {
                e.mem.set_u32(a[0] + 16, a[1]);
                Ret::default()
            });
            e.register_double(0x0061_9410, move |_, _| player.into_ret());
            e.register_double(0x0048_4ab0, |e, a| {
                e.mem.set_u32(a[0] + 8, a[1] << 3);
                Ret::default()
            });
            vec![topic]
        })
        .goes_by_address(&[
            0x005d_8a70,
            0x0061_bdc0,
            0x0061_f340,
            0x0071_7e50,
            0x0086_4280,
        ])
        .run()
        .assert_same();
}

#[test]
fn topic_entry_searches_raw_and_resolved_quest_ids_before_allocating() {
    Diff::new(entry!(0x0061_95d0, skill_topic::quest_entry(Ptr, u32, u32) -> u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0040_1000, 0x0061_9740, 0x0090_5820])
        .inputs(&[Input::Of(&[0, 11, 12, 21, 22, 33]), Input::Flag])
        .setup(|e, c| {
            let topic = e.mem.alloc(0x40);
            let head = e.mem.alloc(16);
            let raw = e.mem.alloc(0x34);
            let resolved = e.mem.alloc(0x34);
            e.mem.set_u32(head, raw);
            e.mem.set_u32(head + 4, head + 8);
            e.mem.set_u32(head + 8, resolved);
            e.mem.set_u32(raw, 11);
            e.mem.set_u32(raw + 0x2c, 12);
            e.mem.set_u8(resolved + 0x30, 1);
            for (offset, id) in [(0, 21), (0x2c, 22)] {
                let form = e.mem.alloc(16);
                e.mem.set_u32(form + 12, id);
                e.mem.set_u32(resolved + offset, form);
            }
            e.register_double(0x005d_8a70, move |_, a| {
                assert_eq!(a[0], topic);
                head.into_ret()
            });
            let fail = c.word(1) != 0;
            if fail {
                e.map(0, 4);
            }
            e.register_double(0x0040_1000, move |e, a| {
                assert_eq!(a[0], 0x34);
                if fail { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register_double(0x0061_9740, |_, a| a[0].into_ret());
            e.register_double(0x0090_5820, move |e, a| {
                assert_eq!(a[0], head);
                let entry = e.mem.u32(a[1]);
                assert_eq!(e.mem.u32(entry), 33);
                let tail = e.mem.alloc(8);
                e.mem.set_u32(tail, entry);
                e.mem.set_u32(head + 12, tail);
                Ret::default()
            });
            vec![topic, c.word(0), c.word(1)]
        })
        .goes_by_address(&[0x005d_8a70])
        .run()
        .assert_same();
}
