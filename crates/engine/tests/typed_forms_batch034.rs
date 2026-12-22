use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{challenge, shared_queries};

fn challenge_pair(e: &mut Engine, case: u32) -> Vec<u32> {
    let this = e.mem.alloc(0x80);
    let source = e.mem.alloc(0x84);
    let other = source + 4;
    for offset in (0x54..=0x78).step_by(4) {
        e.mem.set_u32(this + offset, offset + 100);
        e.mem
            .set_u32(other + offset, offset + 100 + u32::from(case == offset));
    }
    e.register_double(0x00ec_43fb, move |_, a| {
        assert_eq!(a, &[source, 0, 0x0118_3028, 0x0118_64c8, 0]);
        if case == 0 { 0u32 } else { other }.into_ret()
    });
    e.register_double(0x0048_51b0, move |_, a| {
        assert_eq!(a[1], source);
        Ret::default()
    });
    e.register_double(0x0048_5270, move |_, a| {
        assert_eq!(a[1], other);
        (case == 1).into_ret()
    });
    vec![this, source]
}

#[test]
fn challenge_copy_uses_adjusted_payload_and_original_component_source() {
    Diff::new(entry!(0x005f_5630, challenge::copy_challenge(Ptr, u32)))
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(&[
            0x00ec_43fb,
            0x0040_1460,
            0x004f_d3a0,
            0x004f_ebb0,
            0x0048_51b0,
        ])
        .inputs(&[Input::Of(&[0, 1, 0x54, 0x68, 0x74, 0x78])])
        .setup(|e, c| challenge_pair(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn challenge_comparison_payload_values_and_components() {
    Diff::new(entry!(0x005f_56b0,challenge::challenge_differs(Ptr,u32)->bool))
        .family(&engine_typed::magic::MAGIC)
        .goes_by_address(&[
            0x00ec_43fb,
            0x005f_5760,
            0x00ec_4835,
            0x004f_d3a0,
            0x0048_5270,
        ])
        .inputs(&[Input::Of(&[
            0, 1, 2, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x74, 0x78,
        ])])
        .setup(|e, c| challenge_pair(e, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn eye_comparison_masks_the_three_flags() {
    Diff::new(entry!(0x005f_c420,shared_queries::eyes_differ(Ptr,u32)->bool))
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_5270,
            0x005f_c4d0,
            0x005f_c530,
            0x005f_c590,
        ])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 4, 8, 0xff])])
        .max_cases(18)
        .setup(|e, c| {
            let a = e.mem.alloc(0x34);
            let b = e.mem.alloc(0x34);
            e.mem.set_u8(b + 0x30, c.word(1) as u8);
            let case = c.word(0);
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0048_5270, move |_, _| (case == 1).into_ret());
            vec![a, if case == 0 { 0 } else { b }]
        })
        .run()
        .assert_same();
}

#[test]
fn sound_paths_read_both_lengths_and_preserve_missing_strings() {
    Diff::new(entry!(0x005f_7050, shared_queries::load_sound_paths(Ptr)))
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x0085_79e0, 0x0048_9100])
        .inputs(&[Input::Of(&[0, 1, 255]), Input::Of(&[0, 2, 255])])
        .max_cases(9)
        .setup(|e, c| {
            let form = e.mem.alloc(0x60);
            let buffer = e.mem.alloc(0x240);
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(0x011d_e45c, buffer);
            let mut cursor = buffer + 4;
            for n in 0..28 {
                e.mem.set_u8(cursor + n, n as u8 + 1);
            }
            cursor += 28;
            for count in [c.word(0), c.word(1)] {
                e.mem.set_u8(cursor, count as u8);
                cursor += 1;
                for i in 0..count {
                    e.mem.set_u8(cursor + i, b'a' + (i % 26) as u8);
                }
                cursor += count;
            }
            e.register(0x0085_79e0, |e, a| {
                let pos = e.mem.u32(a[0]);
                let bytes = e.mem.bytes(a[0] + 4 + pos, a[2]);
                e.mem.write(a[1], &bytes);
                e.mem.set_u32(a[0], pos + a[2]);
                Ret::default()
            });
            e.register(0x0048_9100, |e, a| {
                let mut len = 0;
                while len < 0x104 && e.mem.u8(a[1] + len) != 0 {
                    len += 1;
                }
                assert!(len <= 255);
                e.mem.set_u32(a[0], len);
                Ret::default()
            });
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn eyes_load_type_gate_components_and_flag_byte() {
    const TAGS: [&[u8; 4]; 6] = [b"EDID", b"OBND", b"FULL", b"ICON", b"DATA", b"XXXX"];
    Diff::new(entry!(0x005f_c220,shared_queries::load_eyes(Ptr,Ptr)->bool))
        .goes_by_address(&[
            0x0047_2660,
            0x0048_5110,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0048_7050,
            0x0047_26f0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let eyes = e.mem.alloc(0x34);
            let vt = e.mem.alloc(0x138);
            e.mem.set_u32(eyes, vt);
            e.mem.set_u32(vt + 0x134, 0x0650_0100);
            e.mem.set_u32(vt + 0xe0, 0x0650_0104);
            for address in [
                0x0048_5110,
                0x0048_7050,
                0x0048_e3d0,
                0x0650_0100,
                0x0650_0104,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let file = e.mem.alloc(8);
            let case = c.word(0);
            e.register_double(0x0047_2660, move |_, _| {
                if case == 0 { 0u32 } else { 11u32 }.into_ret()
            });
            e.register_double(0x0047_26b0, move |e, a| {
                if case == 1 {
                    return 0u32.into_ret();
                }
                u32::from_le_bytes(*TAGS[e.mem.u32(a[0]) as usize]).into_ret()
            });
            e.register(0x0047_26f0, |e, a| {
                let i = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], i);
                (i < TAGS.len() as u32).into_ret()
            });
            e.register(0x0040_1660, |_, _| 8u32.into_ret());
            e.register(0x0047_2890, |e, a| {
                if a[2] == 1 {
                    e.mem.set_u8(a[1], 0x87);
                } else {
                    e.mem.set_u32(a[1], 0x0063_6261);
                }
                true.into_ret()
            });
            vec![eyes, file]
        })
        .goes_by_address(&[0x0048_e3d0])
        .run()
        .assert_same();
}

#[test]
fn idle_copy_remaps_links_and_visits_each_child() {
    use engine_typed::forms::idle;
    Diff::new(entry!(0x005f_e600,idle::copy_for_reference(Ptr,u8,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x0048_67a0, 0x00ec_43fb, 0x0085_3130, 0x005f_e770])
        .local_at(0x0085_3130, 2, 4)
        .local_at(0x0061_bd20, 2, 4)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0xfe]),
        ])
        .max_cases(24)
        .setup(|e, c| {
            let source = e.mem.alloc(0x58);
            let copy = e.mem.alloc(0x58);
            let reference = e.mem.alloc(4);
            let dest = e.mem.alloc(16);
            let mode = c.word(0);
            e.mem.set_u32(source + 0x44, 17);
            e.mem.set_u32(source + 0x48, 23);
            e.register_double(0x0048_67a0, move |_, _| copy.into_ret());
            e.register(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x0085_3130, move |e, a| {
                e.mem.set_u32(a[2], if mode == 1 { 0 } else { a[1] + 100 });
                (mode == 2 || (mode == 3 && a[1] == 17)).into_ret()
            });
            e.register_double(0x005f_e770, move |_, _| dest.into_ret());
            e.register(0x0061_bdc0, |_, _| Ret::default());
            e.register(0x0086_4280, |e, a| {
                e.mem.set_u32(a[0] + 12, a[1]);
                Ret::default()
            });
            e.register(0x0061_bd20, |e, a| {
                e.mem.set_u32(a[0] + 4 * a[1], e.mem.u32(a[2]));
                Ret::default()
            });
            if c.word(1) != 0 {
                let array = e.mem.alloc(16);
                let data = e.mem.alloc(8);
                let vt = e.mem.alloc(0x44);
                e.mem.set_u32(vt + 0x40, 0x0650_0400);
                e.register(0x0650_0400, |_, a| a[0].wrapping_add(a[1]).into_ret());
                e.mem.set_u32(source + 0x40, array);
                e.mem.set_u32(array + 4, data);
                if c.word(1) == 2 {
                    e.mem.set_u32(array + 12, 2);
                }
                for i in [0, 4] {
                    let child = e.mem.alloc(4);
                    e.mem.set_u32(child, vt);
                    e.mem.set_u32(data + i, child);
                }
            }
            vec![source, c.word(2), reference]
        })
        .goes_by_address(&[0x0061_bd20, 0x0061_bdc0, 0x0086_4280])
        .run()
        .assert_same();
}

#[test]
fn idle_destruction_unlinks_root_or_parent_and_frees_children() {
    use engine_typed::forms::idle;
    Diff::new(entry!(0x005f_e180, idle::destroy(Ptr)))
        .goes_by_address(&[
            0x005f_e400,
            0x0042_26e0,
            0x0080_41a0,
            0x005f_f5d0,
            0x004d_6170,
            0x0067_33e0,
            0x0067_3400,
            0x0048_6b80,
            0x005f_f4a0,
            0x005f_f4d0,
            0x008d_8040,
            0x0040_37d0,
            0x0068_08b0,
            0x0051_b950,
            0x0048_3630,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2])])
        .max_cases(15)
        .setup(|e, c| {
            let mode = c.word(0);
            let idle = e.mem.alloc(0x58);
            e.map(0x011c_3000, 0x1000);
            e.map(0x011c_b000, 0x1000);
            e.mem.set_u32(0x011c_3f2c, 123);
            e.mem.set_u32(0x011c_b6a0, 321);
            if mode == 1 {
                e.mem.set_u32(idle + 0x44, 99);
            }
            e.mem.set_u32(idle + 0x48, 101);
            e.register_double(0x0042_26e0, move |_, _| (mode == 0).into_ret());
            for addr in [
                0x005f_e400,
                0x005f_f5d0,
                0x0048_6b80,
                0x0061_bdc0,
                0x0040_37d0,
                0x0068_08b0,
                0x0051_b950,
                0x0048_3630,
                0x0650_0110,
                0x0650_0114,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            let next = e.mem.alloc(0x58);
            for addr in [0x0060_05c0, 0x0060_0690] {
                e.register_double(addr, move |_, _| {
                    if mode == 2 { 0u32 } else { 77u32 }.into_ret()
                });
            }
            e.register_double(0x004d_6100, move |_, _| {
                if mode == 3 { u32::MAX } else { 1u32 }.into_ret()
            });
            e.register_double(0x004d_6170, move |_, _| next.into_ret());
            let count = c.word(1);
            if count != 0 {
                let array = e.mem.alloc(16);
                let vt = e.mem.alloc(0x14);
                let child = e.mem.alloc(0x58);
                e.mem.set_u32(vt, 0x0650_0110);
                e.mem.set_u32(vt + 0x10, 0x0650_0114);
                e.mem.set_u32(array, vt);
                e.mem.set_u32(child, vt);
                e.mem.set_u32(child + 0x44, idle);
                e.mem.set_u32(idle + 0x40, array);
                e.register_double(0x005f_f4a0, move |_, _| (count - 1).into_ret());
                e.register_double(0x005f_f4d0, move |_, _| child.into_ret());
            }
            vec![idle]
        })
        .goes_by_address(&[0x004d_6100, 0x0060_05c0, 0x0060_0690, 0x0061_bdc0])
        .run()
        .assert_same();
}

const CHALLENGE_CALLS: &[u32] = &[
    0x0070_6f30,
    0x006a_1b60,
    0x005f_5f60,
    0x005a_6150,
    0x005f_5930,
    0x005a_60d0,
    0x0050_0940,
    0x005f_65d0,
    0x005f_5fa0,
    0x005f_5fc0,
    0x005f_5fe0,
    0x005e_3fa0,
    0x0062_86d0,
    0x005f_5f80,
    0x0040_8da0,
    0x0040_8d60,
    0x0048_e730,
    0x005f_60e0,
    0x005a_c340,
    0x004d_5c60,
    0x005f_60c0,
    0x005f_5820,
    0x005f_6060,
    0x005f_6000,
    0x005f_5880,
    0x004f_d3a0,
    0x0040_7820,
];

fn active_challenge(e: &mut Engine, kind: u32, case: u32) -> u32 {
    e.map(0x011c_b000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_u32(0x0101_62c0, 0x7f80_1234);
    let challenge = e.mem.alloc(0x80);
    let node = e.mem.alloc(8);
    if kind < 14 {
        e.mem.set_u32(0x011c_b3e4 + 8 * kind, node);
    }
    e.mem.set_u32(node, challenge);
    e.mem.set_u32(challenge + 12, 0x1234);
    e.mem.set_u32(challenge + 0x54, kind);
    e.mem
        .set_u32(challenge + 0x58, if case < 4 { 200 } else { 10 });
    e.mem
        .set_u32(challenge + 0x60, if case == 1 { 5 } else { 0 });
    e.mem
        .set_u32(challenge + 0x6c, if case == 2 { 90 } else { 0 });
    if case == 3 {
        e.mem.set_u32(challenge + 0x70, 2);
    }
    if case == 4 {
        e.mem.set_u32(challenge + 0x5c, 2);
    }
    if case == 5 {
        e.mem.set_u32(challenge + 0x30, 0x200);
    }
    if case == 6 {
        e.mem.set_u32(challenge + 0x5c, 1);
    }
    if case == 7 {
        e.mem.set_u16(challenge + 0x64, 0x1b);
    }
    if case == 8 {
        e.mem.set_u16(challenge + 0x66, 2);
        e.mem.set_u16(challenge + 0x68, 3);
    }
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(owner + 0x18, 77);
    if case == 9 {
        e.mem.set_u32(challenge + 0x74, owner);
    }
    if case == 10 {
        e.mem.set_u32(challenge + 0x78, owner);
    }
    let vt = e.mem.alloc(0x14);
    e.mem.set_u32(challenge + 0x24, vt);
    e.mem.set_u32(vt + 0x10, 0x0650_0600);
    e.register(0x0650_0600, |_, _| 55u32.into_ret());
    e.register(0x006a_1b60, |e, a| e.mem.u32(a[0] + 0x54).into_ret());
    e.register(0x005a_60d0, |_, _| 0u32.into_ret());
    e.register(0x005f_60e0, |e, a| {
        let at = a[0] + 0x6c;
        e.mem.set_u32(at, e.mem.u32(at).wrapping_add(a[1]));
        Ret::default()
    });
    e.register(0x0040_8da0, |_, _| 33u32.into_ret());
    let switch = e.mem.alloc(4);
    e.mem.set_u8(switch, u8::from(case != 8));
    e.register_double(0x0040_8d60, move |_, _| switch.into_ret());
    e.register(0x0048_e730, |_, _| 44u32.into_ret());
    for addr in [
        0x0040_6d00,
        0x0070_52f0,
        0x0070_6f30,
        0x005a_c340,
        0x004d_5c60,
        0x005f_6060,
        0x005f_6000,
        0x005f_5880,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    challenge
}
#[test]
fn events_filter_operands_and_report_progress_or_completion() {
    Diff::new(entry!(0x005f_5950,challenge::count_event(i32,u32,u32,u32,u16,u16,u16)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(CHALLENGE_CALLS)
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 3, 8, 9, 10, 11, 12, 13, 14]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Flag,
        ])
        .max_cases(242)
        .setup(|e, c| {
            let kind = c.word(0);
            let case = c.word(1);
            active_challenge(e, kind, case);
            let value = if c.word(2) == 0 { 0 } else { 77 };
            vec![
                kind,
                10,
                value,
                value,
                if case == 7 { 0x1b } else { 0 },
                if case == 8 { 2 } else { 0 },
                3,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn form_event_checks_id_before_increment() {
    Diff::new(entry!(0x005f_6110,challenge::count_form(u32,u32)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(CHALLENGE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]), Input::Flag])
        .max_cases(18)
        .setup(|e, c| {
            active_challenge(e, 13, c.word(0));
            let form = e.mem.alloc(16);
            e.mem.set_u32(form + 12, 0x1234 + c.word(1));
            vec![form, 10]
        })
        .run()
        .assert_same();
}

#[test]
fn faction_versions_reactions_and_rank_titles() {
    const TAGS: [&[u8; 4]; 13] = [
        b"EDID", b"OBND", b"FULL", b"XNAM", b"DATA", b"MNAM", b"RNAM", b"MNAM", b"FNAM", b"INAM",
        b"WMI1", b"XXXX", b"WMI1",
    ];
    Diff::new(entry!(0x005f_cb70,shared_queries::load_faction(Ptr,Ptr)->bool))
        .goes_by_address(&[
            0x0048_5110,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0048_7050,
            0x0040_1000,
            0x0040_1680,
            0x005a_6b10,
            0x0090_5820,
            0x0040_3570,
            0x0048_61f0,
            0x005f_cf10,
            0x005a_8080,
            0x0040_37f0,
            0x0048_9100,
            0x0047_27f0,
            0x0047_26f0,
        ])
        .inputs(&[Input::Of(&[8, 9]), Input::Flag, Input::Flag])
        .max_cases(8)
        .setup(|e, c| {
            let form = e.mem.alloc(0x50);
            let file = e.mem.alloc(12);
            let vt = e.mem.alloc(0x138);
            e.mem.set_u32(form, vt);
            e.mem.set_u32(vt + 0x134, 0x0650_0700);
            e.mem.set_u32(vt + 0xe0, 0x0650_0704);
            let version = c.word(0);
            let swap = c.word(1);
            let failed = c.word(2) != 0;
            for addr in [
                0x0048_5110,
                0x0048_7050,
                0x0650_0700,
                0x0650_0704,
                0x005a_6b10,
                0x0050_3210,
                0x0040_37f0,
                0x0048_9100,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register_double(0x0040_3570, move |_, _| version.into_ret());
            e.register_double(0x0040_1680, move |_, _| swap.into_ret());
            e.register(0x0047_26b0, |e, a| {
                u32::from_le_bytes(*TAGS[e.mem.u32(a[0]) as usize]).into_ret()
            });
            e.register(0x0047_26f0, |e, a| {
                let i = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], i);
                (i < TAGS.len() as u32).into_ret()
            });
            e.register(0x0040_1660, |_, _| 16u32.into_ret());
            e.register(0x0047_2890, |e, a| {
                e.mem.set_u32(a[1], 0x0063_6261);
                true.into_ret()
            });
            e.register(0x0047_27f0, |e, a| {
                e.mem
                    .set_u32(a[1], if e.mem.u32(a[0]) == 10 { 51 } else { 0 });
                true.into_ret()
            });
            e.register_double(0x0040_1000, move |e, a| {
                if failed && a[0] == 0x1c {
                    0u32
                } else {
                    e.mem.alloc(a[0])
                }
                .into_ret()
            });
            e.register(0x005f_cf10, |_, a| a[0].into_ret());
            e.register(0x0071_7e50, |_, a| a[0].into_ret());
            e.register(0x0090_5820, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register(0x0048_61f0, |e, a| {
                if a[3] == 1 {
                    e.mem.set_u8(a[2], 0x83);
                } else {
                    e.mem.set_u32(a[2], 0x1234_5678);
                }
                Ret::default()
            });
            vec![form, file]
        })
        .goes_by_address(&[0x0050_3210, 0x0071_7e50])
        .run()
        .assert_same();
}
