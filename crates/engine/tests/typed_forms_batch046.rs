use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::image_modifier as modifier;

const MODES: Input = Input::Of(&[0, 1, 2, 3, 4, 5]);
const CLEAR: &[u32] = &[0x007f_c2b0, 0x0052_d3b0, 0x0048_3710];
fn reset_world(e: &mut Engine) -> Vec<u32> {
    let base = e.mem.alloc(0x730);
    e.mem.set_u32(base + 0x18, 0x1234);
    e.mem.set_u32(base + 0x1c, 0x5678);
    for &at in CLEAR {
        e.register_double(at, |e, a| {
            e.mem.set_u32(a[0] + 4, 0x8833);
            Ret::default()
        });
    }
    vec![base]
}
#[test]
fn modifier_clear_pairs_colors_and_sounds() {
    Diff::new(entry!(0x0052_d260, modifier::clear_keys(Ptr)))
        .goes_by_address(CLEAR)
        .setup(|e, _| reset_world(e))
        .run()
        .assert_same();
}
#[test]
fn modifier_reverse_member_teardown() {
    const DTORS: &[u32] = &[0x0052_bb10, 0x0052_bb70, 0x00ec_5fce, 0x0048_3630];
    Diff::new(entry!(0x0052_bbd0, modifier::destroy_modifier(Ptr)))
        .goes_by_address(&[0x0052_d260])
        .goes_by_address(CLEAR)
        .goes_by_address(DTORS)
        .setup(|e, _| {
            for &at in DTORS {
                e.register_double(at, |e, a| {
                    e.mem.set_u32(a[0], 0);
                    Ret::default()
                });
            }
            reset_world(e)
        })
        .run()
        .assert_same();
}
fn swap_words(e: &mut Engine) {
    e.register_double(0x0040_1080, |e, a| {
        let v = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], v.swap_bytes());
        Ret::default()
    });
}
#[test]
fn modifier_endian_keeps_byte_fields() {
    Diff::new(entry!(0x0053_1490, modifier::endian(Ptr)))
        .goes_by_address(&[0x0040_1080])
        .setup(|e, _| {
            let at = e.mem.alloc(0xf4);
            for i in 0..0xf4 {
                e.mem.set_u8(at + i, i as u8);
            }
            swap_words(e);
            vec![at]
        })
        .run()
        .assert_same();
}

fn allocators(e: &mut Engine) {
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register_double(0x00ec_782f, |_, _| Ret::default());
    e.register_double(0x0040_1460, |e, a| {
        for offset in 0..a[2] {
            let byte = e.mem.u8(a[1] + offset);
            e.mem.set_u8(a[0] + offset, byte);
        }
        a[0].into_ret()
    });
    for addr in [0x0052_ce40, 0x0052_cff0] {
        e.register_double(addr, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            e.mem.set_u32(a[0] + 8, a[2]);
            Ret::default()
        });
    }
}
fn interpolators(e: &mut Engine, mode: u32) -> u32 {
    let base = e.mem.alloc(0x730);
    let table = e.mem.alloc(0xf0);
    e.mem.set_u32(base, table);
    for (offset, slot) in [
        (0x18, 0x00ab_1000),
        (0xe0, 0x00ab_1010),
        (0xec, 0x00ab_1020),
    ] {
        e.mem.set_u32(table + offset, slot);
    }
    let keys = e.mem.alloc(40);
    e.mem.set_u32(keys, 0x7f80_1234);
    for i in 0..55 {
        let offset = match i {
            0..=43 => 0x114 + i * 24,
            44 => 0x534,
            45 => 0x558,
            _ => 0x57c + (i - 46) * 24,
        };
        let part = base + offset;
        e.mem.set_u32(part, table);
        e.mem.set_u32(part + 4, keys);
        e.mem.set_u32(part + 8, (i + mode) % 3);
    }
    if mode != 0 {
        let intro = e.mem.alloc(16);
        e.mem.set_u32(intro + 12, 0x5566);
        e.mem.set_u32(base + 0x1c, intro);
        if mode > 1 {
            e.mem.set_u32(base + 0x18, intro);
        }
    }
    base
}
fn track_slots(e: &mut Engine) {
    e.register_double(0x00ab_1000, |_, _| Ret::default());
    e.register_double(0x00ab_1010, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(0x00ab_1020, |e, a| e.mem.u32(a[0] + 4).into_ret());
}
#[test]
fn modifier_flush_all_interpolators() {
    Diff::new(entry!(0x0052_ed90, modifier::flush(Ptr)))
        .inputs(&[MODES])
        .max_calls(512)
        .setup(|e, c| {
            track_slots(e);
            vec![interpolators(e, c.word(0))]
        })
        .run()
        .assert_same();
}
#[test]
fn modifier_save_swaps_copies_and_optional_sounds() {
    Diff::new(entry!(0x0052_f250, modifier::save_modifier(Ptr)))
        .inputs(&[MODES])
        .max_calls(2048)
        .family(&LEAVES)
        .goes_by_address(&[0x0052_ed90, 0x0053_1490])
        .goes_by_address(&[
            0x0048_55a0,
            0x0040_1500,
            0x0040_1080,
            0x0048_5990,
            0x0040_1000,
            0x0040_1460,
            0x0040_1030,
            0x0048_5910,
            0x0048_5680,
        ])
        .setup(|e, c| {
            track_slots(e);
            allocators(e);
            swap_words(e);
            let mode = c.word(0);
            e.register_double(0x0040_1500, move |_, _| (0x100 | (mode & 1)).into_ret());
            for at in [0x0048_55a0, 0x0048_5990, 0x0048_5910, 0x0048_5680] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0040_1030, |e, a| {
                e.mem.free(a[0]);
                Ret::default()
            });
            vec![interpolators(e, mode)]
        })
        .run()
        .assert_same();
}
fn two_modifiers(e: &mut Engine, mode: u32) -> Vec<u32> {
    track_slots(e);
    let first = interpolators(e, 0);
    let second = interpolators(e, u32::from(mode == 1));
    e.register_double(0x00ec_43fb, move |_, _| {
        if mode == 0 { 0 } else { second }.into_ret()
    });
    vec![first, second + 4]
}
#[test]
fn modifier_compare_cast_sounds_components_data_and_keys() {
    Diff::new(entry!(0x0053_10b0,modifier::differs(Ptr,Ptr)->bool))
        .inputs(&[MODES])
        .max_calls(512)
        .goes_by_address(&[0x0052_ed90])
        .goes_by_address(&[0x00ec_43fb, 0x0048_5270, 0x00ec_4835])
        .setup(|e, c| {
            let mode = c.word(0);
            let args = two_modifiers(e, mode);
            e.register_double(0x0048_5270, move |_, _| {
                (0x100 | u32::from(mode == 2)).into_ret()
            });
            e.register_double(0x00ec_4835, move |_, a| {
                u32::from((mode == 3 && a[2] == 0xf4) || (mode == 4 && a[2] == 20)).into_ret()
            });
            args
        })
        .run()
        .assert_same();
}
#[test]
fn modifier_copy_allocates_independent_tracks() {
    Diff::new(entry!(0x0053_0160, modifier::copy_modifier(Ptr, Ptr)))
        .inputs(&[MODES])
        .max_calls(1024)
        .goes_by_address(&[0x0052_ed90])
        .goes_by_address(&[
            0x00ec_43fb,
            0x0048_51b0,
            0x0040_1460,
            0x0040_1000,
            0x0052_ce40,
            0x0052_cff0,
        ])
        .setup(|e, c| {
            allocators(e);
            e.register_double(0x0048_51b0, |_, _| Ret::default());
            two_modifiers(e, c.word(0))
        })
        .run()
        .assert_same();
}
#[test]
fn modifier_construct_members_and_temporary_singleton() {
    const CALLS: &[u32] = &[
        0x0048_3370,
        0x0052_bad0,
        0x00a3_c340,
        0x00a3_bd10,
        0x0052_bd40,
        0x0048_4490,
    ];
    Diff::new(entry!(0x0052_b8f0,modifier::construct(Ptr)->Ptr))
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(CALLS)
        .setup(|e, c| {
            for &at in CALLS {
                e.register_double(at, |_, a| a[0].into_ret());
            }
            e.register_double(0x00ec_782f, |_, a| {
                assert_eq!(a[2], 42);
                Ret::default()
            });
            e.register_double(0x004f_15a0, |_, a| {
                assert_eq!(a[1], 0x54);
                Ret::default()
            });
            e.map(0x011c_9750, 0x730);
            vec![if c.word(0) == 0 {
                e.mem.alloc(0x730)
            } else {
                0x011c_9750
            }]
        })
        .run()
        .assert_same();
}
#[test]
fn modifier_initial_keys_keep_point_alive_and_quiet_nan() {
    Diff::new(entry!(0x0052_bd40, modifier::initialize(Ptr)))
        .inputs(&[Input::Of(&[0x3f00_0000, 0x7f80_1234, 0x8000_0000])])
        .max_calls(2048)
        .goes_by_address(&[
            0x0040_3d30,
            0x0045_2dc0,
            0x0040_1000,
            0x0052_ce20,
            0x004f_5d90,
            0x0052_ce40,
            0x0041_4430,
            0x0052_cfc0,
            0x0052_cff0,
        ])
        .setup(|e, c| {
            allocators(e);
            e.map(0x0101_6248, 4);
            e.map(0x0118_aba0, 16);
            e.mem.set_u32(0x0101_6248, c.word(0));
            for (i, v) in [
                (0, c.word(0)),
                (4, 1f32.to_bits()),
                (8, 0x7f80_1234),
                (12, 0x8000_0000),
            ] {
                e.mem.set_u32(0x0118_aba0 + i, v);
            }
            e.register_double(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, 0);
                }
                a[0].into_ret()
            });
            e.register_double(0x0045_2dc0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 4, a[2] ^ 1);
                a[0].into_ret()
            });
            e.register_double(0x0052_ce20, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register_double(0x004f_5d90, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register_double(0x0041_4430, |e, a| {
                for (i, &word) in a[1..].iter().enumerate() {
                    e.mem.set_u32(a[0] + 4 * i as u32, word);
                }
                a[0].into_ret()
            });
            e.register_double(0x0052_cfc0, |e, a| {
                for i in [0, 4, 8, 12] {
                    let v = e.mem.u32(a[1] + i);
                    e.mem.set_u32(a[0] + 4 + i, v);
                }
                Ret::default()
            });
            vec![e.mem.alloc(0x730)]
        })
        .run()
        .assert_same();
}
#[test]
fn modifier_load_named_and_encoded_tracks_in_both_byte_orders() {
    const TAGS: &[&[u8; 4]] = &[
        b"EDID", b"OBND", b"DNAM", b"BNAM", b"VNAM", b"TNAM", b"NAM3", b"RNAM", b"SNAM", b"UNAM",
        b"NAM1", b"NAM2", b"WNAM", b"XNAM", b"YNAM", b"NAM4", b"\x00IAD", b"TIAD", b"RDSD",
        b"RDSI", b"XXXX",
    ];
    Diff::new(entry!(0x0052_d510,modifier::load_modifier(Ptr,Ptr)->bool))
        .inputs(&[MODES])
        .max_calls(2048)
        .goes_by_address(&[
            0x0047_2660,
            0x0048_5110,
            0x0048_4ab0,
            0x0047_26b0,
            0x0047_26f0,
            0x0040_1660,
            0x0047_2890,
            0x0040_1680,
            0x0053_1490,
            0x0047_27f0,
            0x0040_1000,
            0x0040_1080,
            0x0052_ce40,
            0x0052_cff0,
        ])
        .setup(|e, c| {
            allocators(e);
            swap_words(e);
            let form = e.mem.alloc(0x730);
            let table = e.mem.alloc(0x138);
            let file = e.mem.alloc(4);
            let mode = c.word(0);
            e.mem.set_u32(form, table);
            for slot in [0x134, 0xe0] {
                e.mem.set_u32(table + slot, 0x00ab_2000);
            }
            for addr in [0x00ab_2000, 0x0048_5110, 0x0048_4ab0, 0x0053_1490] {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0047_2660, move |_, _| {
                if mode == 0 { 0u32 } else { 0x154 }.into_ret()
            });
            e.register_double(0x0047_26b0, move |e, _| {
                TAGS.get(e.mem.u32(file) as usize)
                    .map_or(0, |tag| u32::from_le_bytes(**tag))
                    .into_ret()
            });
            e.register_double(0x0047_26f0, move |e, _| {
                let i = e.mem.u32(file) + 1;
                e.mem.set_u32(file, i);
                (mode & 1 == 0 || i < TAGS.len() as u32).into_ret()
            });
            e.register_double(0x0040_1660, |_, _| 19u32.into_ret());
            e.register_double(0x0040_1680, move |_, _| (mode & 1).into_ret());
            e.register_double(0x0047_27f0, |e, a| {
                e.mem.set_u32(a[1], 0x4567);
                true.into_ret()
            });
            e.register_double(0x0047_2890, move |e, a| {
                if a[2] == 0xf4 {
                    for offset in (8..0xf4).step_by(4) {
                        e.mem.set_u32(a[1] + offset, mode % 3);
                    }
                } else if a[2] > 0 {
                    e.mem.set_u32(a[1], 0x1234);
                }
                true.into_ret()
            });
            vec![form, file]
        })
        .run()
        .assert_same();
}
