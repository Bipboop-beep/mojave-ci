use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_history;

#[test]
fn most_recent_save_replaces_the_old_heap_name_and_strips_the_extension() {
    Diff::new(entry!(0x0086_2150, save_history::remember(Ptr, Ptr)))
        .goes_by_address(&[
            0x0040_1030,
            0x0089_05f0,
            0x0048_12f0,
            0x0040_6d30,
            0x0044_a670,
            0x0040_1000,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = e.mem.alloc(0x1c8);
            let file = e.mem.alloc(64);
            let table = e.mem.alloc(32);
            let name = e.mem.alloc(128);
            let old = e.mem.alloc(32);
            e.mem
                .set_u32(game + 0x1c4, if c.word(1) == 0 { 0 } else { old });
            e.mem.set_u32(file, table);
            e.mem.set_u32(table + 24, 0xee000018);
            e.mem.set_cstr(
                name,
                match mode {
                    2 => br"dir\slot\Save 7.ess",
                    3 => b"name.ess",
                    4 => b"xyz",
                    _ => b".ess",
                },
            );
            e.register_double(0xee000018, move |_, _| name.into_ret());
            e.register_double(0x0040_1030, |e, a| {
                e.mem.free(a[0]);
                Ret::default()
            });
            e.register_double(0x0089_05f0, move |_, _| (mode != 1).into_ret());
            e.register_double(0x0048_12f0, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .position(|&b| b == 92)
                    .map_or(0, |i| a[0] + i as u32)
                    .into_ret()
            });
            e.register_double(0x0040_6d30, |e, a| {
                let text = e.mem.cstr(a[2]);
                assert!(text.len() < a[1] as usize);
                e.mem.set_cstr(a[0], &text);
                0u32.into_ret()
            });
            e.register_double(0x0044_a670, |e, a| {
                (e.mem.cstr(a[0]).len() as u32).into_ret()
            });
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            vec![game, if mode == 0 { 0 } else { file }]
        })
        .run()
        .assert_same();
}
#[test]
fn next_save_number_refreshes_only_absent_lists_and_wraps_the_maximum() {
    Diff::new(entry!(0x0086_22a0,save_history::reset_number(Ptr)->u32))
        .family(&LEAVES)
        .goes_by_address(&[
            0x004f_d380,
            0x0085_f900,
            0x0085_fed0,
            0x0085_fbd0,
            0x0086_20f0,
            0x0085_6850,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = e.mem.alloc(160);
            let list = e.mem.alloc(32);
            if mode >= 2 {
                for (i, number) in [7, if mode == 3 { u32::MAX } else { 52 }, 31]
                    .into_iter()
                    .enumerate()
                {
                    let at = list + i as u32 * 8;
                    e.mem.set_u32(at, number);
                    e.mem.set_u32(at + 4, at + 8);
                }
            }
            if c.word(1) != 0 {
                e.mem.set_u32(game, list);
            }
            e.register_double(0x004f_d380, |e, a| e.mem.u32(a[0]).into_ret());
            e.register_double(0x0085_f900, move |e, a| {
                if mode != 0 {
                    e.mem.set_u32(a[0], list);
                }
                Ret::default()
            });
            e.register_double(0x0085_fed0, |e, a| {
                assert_eq!(e.mem.u32(a[2]), 0);
                e.mem.set_u32(a[2], a[1]);
                Ret::default()
            });
            e.register_double(0x0085_fbd0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            for addr in [0x0086_20f0, 0x0085_6850] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![game]
        })
        .run()
        .assert_same();
}
