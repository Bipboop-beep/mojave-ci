use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::weather_lists;

fn weather(e: &mut Engine, id: u32, weight: u32, global: u32) -> u32 {
    let entry = e.mem.alloc(12);
    let form = e.mem.alloc(16);
    e.mem.set_u32(form + 12, id);
    e.mem.set_u32(entry, form);
    e.mem.set_u32(entry + 4, weight);
    e.mem.set_u32(entry + 8, global);
    entry
}
fn chain(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for &entry in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, entry);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}
#[test]
fn choose_skips_holes_and_rechecks_chances_after_random() {
    Diff::new(entry!(0x0058_27d0,weather_lists::choose_weather(Ptr)->u32))
        .family(&LEAVES)
        .goes_by_address(&[0x0048_7f50])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 4, 6, u32::MAX]),
        ])
        .setup(|e, c| {
            let global = e.mem.alloc(16);
            let mode = c.word(0);
            let first = weather(e, 1, if mode == 0 { 0 } else { 2 }, 0);
            let second = weather(e, 2, 7, global);
            let list = chain(e, &[first, 0, second, 0]);
            let pick = c.word(1);
            e.register_double(0x0048_7f50, move |e, _| {
                if mode == 4 {
                    e.mem.set_u32(first + 4, 0);
                    e.mem.set_u32(second + 8, 0);
                    e.mem.set_u32(second + 4, 0);
                }
                pick.into_ret()
            });
            e.register_double(0x0052_6ac0, move |_, _| Ret {
                st0: match mode {
                    0 => 0.0,
                    1 => 3.875,
                    2 => -1.0,
                    3 => f64::NAN,
                    4 => 5.0,
                    _ => f64::INFINITY,
                },
                ..Ret::default()
            });
            vec![list]
        })
        .goes_by_address(&[0x0052_6ac0])
        .run()
        .assert_same();
}
#[test]
fn comparison_scans_each_candidate_without_consuming_matches() {
    Diff::new(entry!(0x0058_2690,weather_lists::differs(Ptr,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(&[0x00ec_4835])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let mode = c.word(0);
            let a = weather(e, 1, 7, 0);
            let b = weather(e, 2, 9, 0);
            let left = if mode == 1 {
                chain(e, &[0])
            } else {
                chain(e, &[a, if mode == 4 { a } else { b }])
            };
            let right = match mode {
                0 => 0,
                1 => chain(e, &[0]),
                2 => chain(e, &[a]),
                3 => chain(e, &[a, a]),
                _ => chain(e, &[b, a]),
            };
            e.register_double(0x005a_e380, |e, a| {
                if e.mem.u32(a[0] + 4) == 0 { 1u32 } else { 2 }.into_ret()
            });
            e.register_double(0x00ec_4835, |e, a| {
                assert_eq!(a[2], 12);
                u32::from(e.mem.bytes(a[0], 12) != e.mem.bytes(a[1], 12)).into_ret()
            });
            vec![left, right]
        })
        .goes_by_address(&[0x005a_e380])
        .run()
        .assert_same();
}

fn allocation(e: &mut Engine, fail: bool) {
    e.register_double(0x0040_1000, move |e, a| {
        if fail { 0 } else { e.mem.alloc(a[0]) }.into_ret()
    });
    e.register_double(0x0082_4340, |_, a| a[0].into_ret());
    e.register_double(0x0058_2780, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
}
#[test]
fn copy_handles_replace_append_empty_items_and_failed_allocation() {
    Diff::new(entry!(0x0058_25a0, weather_lists::copy_list(Ptr, u32, u8)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0058_2780,
            0x0040_1000,
            0x0082_4340,
            0x0040_1460,
            0x0090_5820,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 255])])
        .setup(|e, c| {
            let mode = c.word(0);
            allocation(e, mode == 3);
            let a = weather(e, 7, 9, 0);
            let list = chain(e, &[a]);
            let other = match mode {
                0 => 0,
                1 => chain(e, &[0]),
                _ => chain(e, &[a, 0, a]),
            };
            e.register_double(0x0040_1460, |e, a| {
                if a[0] != 0 && a[1] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                a[0].into_ret()
            });
            e.register_double(0x0090_5820, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            vec![list, other, c.word(1)]
        })
        .run()
        .assert_same();
}
fn array_calls(e: &mut Engine) {
    allocation(e, false);
    e.register_double(0x0040_1050, |e, a| {
        assert_eq!(a[1], 12);
        assert_eq!(a[3], 0x0058_2570);
        for i in 0..a[2] * 12 {
            e.mem.set_u8(a[0] + i, 0);
        }
        Ret::default()
    });
    e.register_double(0x0040_1030, |_, _| Ret::default());
    e.register_double(0x005a_6b10, |e, a| {
        for offset in [0, 4, 8] {
            let at = a[0] + offset;
            e.mem.set_u32(at, e.mem.u32(at).swap_bytes());
        }
        Ret::default()
    });
}
#[test]
fn save_reads_swap_mode_on_both_sides_of_the_chunk() {
    Diff::new(entry!(0x0058_2380, weather_lists::save_list(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_1000,
            0x0040_1050,
            0x0040_1030,
            0x0040_1500,
            0x005a_6b10,
            0x0048_5990,
        ])
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            array_calls(e);
            let global = e.mem.alloc(16);
            e.mem.set_u32(global + 12, 0x1af00);
            let first = weather(e, 25, 11, 0);
            let second = weather(e, 26, 19, global);
            let list = chain(e, &[first, second]);
            let count = c.word(0);
            let mut mode = c.word(1);
            e.register_double(0x005a_e380, move |_, _| count.into_ret());
            e.register_double(0x0040_1500, move |_, _| {
                let swap = mode & 1;
                mode >>= 1;
                swap.into_ret()
            });
            e.register_double(0x0048_5990, |e, a| {
                assert_eq!(a[2], 24);
                let out = e.mem.alloc(24);
                let data = e.mem.bytes(a[1], 24);
                e.mem.write(out, &data);
                Ret::default()
            });
            vec![list, u32::from_le_bytes(*b"WLST")]
        })
        .goes_by_address(&[0x005a_e380])
        .run()
        .assert_same();
}
#[test]
fn load_truncates_partial_records_and_reports_failed_reads_and_unresolved_weather() {
    Diff::new(entry!(0x0058_2940, weather_lists::load_list(Ptr, Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_1660,
            0x0058_2780,
            0x0040_1000,
            0x0040_1050,
            0x0040_1030,
            0x0047_2890,
            0x0040_1680,
            0x005a_6b10,
            0x0048_5d50,
            0x0082_4340,
            0x0048_39c0,
            0x00ec_43fb,
        ])
        .inputs(&[Input::Of(&[0, 11, 12, 25]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            array_calls(e);
            let mode = c.word(1);
            let size = c.word(0);
            let list = e.mem.alloc(8);
            let file = e.mem.alloc(4);
            let owner = e.mem.alloc(16);
            e.mem.set_u32(owner + 12, 0x2345);
            e.register_double(0x0040_1660, move |_, _| size.into_ret());
            e.register_double(0x0047_2890, move |e, a| {
                assert_eq!(a[2], size / 12 * 12);
                for i in 0..a[2] / 4 {
                    e.mem.set_u32(a[1] + 4 * i, i + 1);
                }
                (mode != 1).into_ret()
            });
            e.register_double(0x0040_1680, move |_, _| (mode == 2).into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) | 0x1000);
                Ret::default()
            });
            e.register_double(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| a[0].into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 1 && a[3] == 0x0118_629c {
                    0
                } else {
                    a[0]
                }
                .into_ret()
            });
            e.register_double(0x005b_5e40, |_, _| Ret::default());
            e.register_double(0x0083_fd60, |_, a| {
                assert_eq!(a[1], 0x0058_2be0);
                Ret::default()
            });
            vec![
                if mode == 3 { 0 } else { list },
                if mode == 4 { 0 } else { file },
                if mode == 5 { 0 } else { owner },
            ]
        })
        .goes_by_address(&[0x005a_e3d0, 0x0083_fd60])
        .run()
        .assert_same();
}
