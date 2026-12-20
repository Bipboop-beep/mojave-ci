use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::distant_trees as trees;
const CASES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
const SCOPE: &[u32] = &[0x0040_4eb0, 0x0040_4ee0, 0x0063_3c90, 0x0045_cec0];
const ALLOC: &[u32] = &[0x0040_1000, 0x0040_1050, 0x0040_1460];
fn doubles(e: &mut Engine, addresses: &[u32]) {
    for &addr in addresses {
        e.register_double(addr, |_, _| Ret::default());
    }
}
fn arrays(e: &mut Engine) {
    doubles(e, ALLOC);
    e.register_double(0x0040_1000, |e, a| {
        if a[0] > 1024 {
            0
        } else {
            e.mem.alloc(a[0].max(1))
        }
        .into_ret()
    });
    e.register_double(0x0040_1460, |e, a| {
        if a[0] != 0 && a[2] < 1024 {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
        }
        a[0].into_ret()
    });
}
#[test]
fn queued_tree_copies_both_arrays_and_saturates_allocation_sizes() {
    Diff::new(entry!(0x0051_d2c0,trees::queue_record(Ptr,u32,u32,u32,u32,u32,u32,u32)->Ptr))
        .goes_by_address(ALLOC)
        .inputs(&[Input::Of(&[0, 1, 3, 0x4000_0000, u32::MAX])])
        .setup(|e, c| {
            arrays(e);
            let record = e.mem.alloc(28);
            let points = e.mem.alloc(36);
            let words = e.mem.alloc(12);
            for i in 0..9 {
                e.mem.set_u32(points + 4 * i, i + 1);
            }
            for i in 0..3 {
                e.mem.set_u32(words + 4 * i, 0x1234 + i);
            }
            vec![record, 0x111, 2, 3, 4, c.word(0), points, words]
        })
        .run()
        .assert_same();
}
#[test]
fn flags_keep_unmasked_bits_and_wrap_large_shift_counts() {
    Diff::new(entry!(
        0x0051_d020,
        trees::set_billboard_bits(Ptr, u16, u16, u16)
    ))
    .inputs(&[
        Input::Of(&[0, 3, 0xf001]),
        Input::Of(&[0, 7, 0xf0, 0xffff]),
        Input::Of(&[0, 4, 16, 31, 36, 0xffff]),
    ])
    .setup(|e, c| {
        let node = e.mem.alloc(0xb0);
        e.mem.set_u16(node + 0xac, 0xa55a);
        vec![node, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}
#[test]
fn quad_positions_normals_colors_and_uvs_follow_size_and_orientation() {
    const HELPERS: &[u32] = &[
        0x0045_2dc0,
        0x0041_4430,
        0x00aa_1070,
        0x00aa_13e0,
        0x00a7_b630,
        0x006e_5cc0,
    ];
    Diff::new(entry!(0x0051_c490, trees::billboard_data(Ptr, u8, u32)))
        .family(&LEAVES)
        .goes_by_address(SCOPE)
        .goes_by_address(ALLOC)
        .goes_by_address(HELPERS)
        .inputs(&[
            Input::Of(&[0, 1, 0x80]),
            Input::Of(&[
                0, 1, 0xbf800000, 0x41200000, 0x7f801234, 0x7fc01111, 0x7f800000,
            ]),
        ])
        .setup(|e, c| {
            doubles(e, SCOPE);
            doubles(e, HELPERS);
            arrays(e);
            for (addr, v) in [(0x0101_2054, -1.0f32), (0x0102_beec, 1400.0)] {
                e.map(addr, 4);
                e.set_global(addr, v);
            }
            for (addr, v) in [(0x0101_2060, 0.0f64), (0x0101_1590, 2.0)] {
                e.map(addr, 8);
                e.set_global(addr, v);
            }
            for addr in [0x0045_2dc0, 0x0041_4430] {
                e.register_double(addr, |e, a| {
                    for (i, &word) in a[1..].iter().enumerate() {
                        e.mem.set_u32(a[0] + 4 * i as u32, word);
                    }
                    a[0].into_ret()
                });
            }
            for addr in [0x00aa_1070, 0x00aa_13e0] {
                e.register_double(addr, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register_double(0x00a7_b630, |e, a| {
                assert_eq!(a[1], 4);
                assert_eq!(a[8], 2);
                for i in 0..6 {
                    assert_eq!(e.mem.u16(a[9] + 2 * i), [0, 2, 1, 0, 3, 2][i as usize]);
                }
                a[0].into_ret()
            });
            e.register_double(0x0063_3c90, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register_double(0x006e_5cc0, |e, a| {
                let v = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            let tree = e.mem.alloc(0x94);
            e.mem.set_u32(tree + 0x90, c.word(1));
            vec![tree, c.word(0), e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}
fn node(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x108);
    let table = e.mem.alloc(0xe8);
    e.mem.set_u32(base, table);
    for slot in [0, 0x90, 0x94, 0xdc, 0xe4] {
        let addr = 0x00ab_3000 + slot;
        e.mem.set_u32(table + slot, addr);
        e.register_double(addr, |_, _| Ret::default());
    }
    base
}
#[test]
fn build_tree_checks_dimensions_texture_and_extra_property() {
    const CALLS: &[u32] = &[
        0x0051_d250,
        0x0051_c490,
        0x00aa_13e0,
        0x00a7_4480,
        0x0051_cee0,
        0x0043_9410,
        0x00ba_8630,
        0x0051_c3b0,
        0x0051_d0d0,
        0x0082_2510,
        0x0051_cf00,
        0x0051_d000,
    ];
    Diff::new(entry!(0x0051_cba0,trees::build_distant_tree(Ptr,u8)->u32))
        .family(&LEAVES)
        .goes_by_address(SCOPE)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x00b6_6ad0])
        .inputs(&[CASES])
        .setup(|e, c| {
            let mode = c.word(0);
            doubles(e, SCOPE);
            doubles(e, CALLS);
            doubles(e, &[0x00b6_6ad0]);
            let sample = node(e);
            e.register_double(0x0051_d250, move |_, _| (mode != 0).into_ret());
            e.register_double(0x0051_c490, |e, a| {
                e.mem.set_u32(a[2], 0x1234);
                Ret::default()
            });
            e.register_double(0x00aa_13e0, move |e, a| {
                if mode == 2 && a[0] == 0xc4 {
                    0
                } else {
                    e.mem.alloc(a[0])
                }
                .into_ret()
            });
            for addr in [0x00a7_4480, 0x00ba_8630, 0x0051_d0d0, 0x0051_cf00] {
                e.register_double(addr, move |_, _| sample.into_ret());
            }
            e.register_double(0x0051_cee0, move |_, _| {
                if mode & 1 == 0 { 0u32 } else { 0x6666 }.into_ret()
            });
            e.register_double(0x0082_2510, move |_, _| {
                (0x100 | u32::from(mode == 3)).into_ret()
            });
            vec![sample, mode & 1]
        })
        .run()
        .assert_same();
}
#[test]
fn distant_tree_handles_rejection_queued_loading_and_immediate_add() {
    const CALLS: &[u32] = &[
        0x0051_d740,
        0x0051_d250,
        0x0051_c3b0,
        0x00af_4200,
        0x00a6_1b90,
        0x0040_1000,
        0x0051_d2c0,
        0x0044_7980,
        0x0051_cba0,
    ];
    Diff::new(entry!(
        0x0051_d440,
        trees::create_distant_tree(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(SCOPE)
    .goes_by_address(CALLS)
    .goes_by_address(&[0x00b5_7e70, 0x00b5_8720, 0x00b5_9ae0])
    .inputs(&[CASES])
    .setup(|e, c| {
        let mode = c.word(0);
        doubles(e, SCOPE);
        doubles(e, CALLS);
        doubles(e, &[0x00b5_7e70, 0x00b5_9ae0]);
        let tree = node(e);
        e.mem.set_u32(tree + 12, 0x7878);
        e.map(0x011c_3b3c, 4);
        e.set_global(0x011c_3b3c, 0x5500u32);
        e.register_double(0x0051_d740, move |_, _| (mode != 1).into_ret());
        e.register_double(0x0051_d250, move |_, _| (mode != 2).into_ret());
        e.register_double(0x00b5_8720, move |_, _| {
            (0x100 | u32::from(mode == 3)).into_ret()
        });
        e.register_double(0x00a6_1b90, move |e, a| {
            e.mem.set_u32(a[1], u32::from(mode >= 6));
            Ret::default()
        });
        e.register_double(0x0040_1000, move |e, a| {
            if mode == 4 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
        });
        e.register_double(0x0051_d2c0, |_, a| a[0].into_ret());
        e.register_double(0x0051_cba0, move |_, _| {
            if mode == 6 { 0 } else { tree }.into_ret()
        });
        e.register_double(0x00b5_9ae0, move |e, a| {
            assert_eq!(a[6], 3);
            if mode == 8 {
                e.mem.set_u32(a[3] + 4, 0);
            }
            Ret::default()
        });
        vec![
            tree,
            0x11,
            0,
            0x22,
            0x10003,
            0x33,
            0x44,
            if mode == 0 { 0 } else { 0x55 },
            0,
        ]
    })
    .run()
    .assert_same();
}
