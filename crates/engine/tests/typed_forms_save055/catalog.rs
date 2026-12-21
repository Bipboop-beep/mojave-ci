use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_catalog;
#[test]
fn refresh_only_inserts_nonempty_saves_and_closes_the_search() {
    const CALLS: &[u32] = &[
        0x0085_fbd0,
        0x0040_1000,
        0x0096_a2d0,
        0x004d_c110,
        0x00fd_f078,
        0x0040_3df0,
        0x0046_4f30,
        0x00fd_f074,
        0x00fd_f070,
        0x0040_6d00,
        0x0085_fb40,
        0x007a_7eb0,
        0x00fd_f068,
        0x00fd_f064,
    ];
    Diff::new(entry!(0x0085_f900, save_catalog::refresh_saves(Ptr)))
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let game = e.mem.alloc(0x74);
            let mode = c.word(0);
            e.mem
                .set_u32(game + 0x70, if mode == 0 { 0 } else { 0x5432 });
            for &addr in CALLS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0040_1000, move |e, a| {
                if mode == 3 || mode == 2 && a[0] == 0x164 {
                    0
                } else {
                    e.mem.alloc(a[0])
                }
                .into_ret()
            });
            for addr in [0x0096_a2d0, 0x0085_fb40] {
                e.register_double(addr, |_, a| a[0].into_ret());
            }
            e.register_double(0x00fd_f070, move |e, a| {
                e.mem.set_u32(a[1] + 0x1c, 0);
                e.mem.set_u32(a[1] + 0x20, 0);
                e.mem.set_u32(a[1], 0);
                if mode == 0 { u32::MAX } else { 7 }.into_ret()
            });
            e.register_double(0x00fd_f068, |e, a| {
                let index = e.mem.u32(a[1]) + 1;
                e.mem.set_u32(a[1], index);
                e.mem.set_u32(a[1] + 0x1c, u32::from(index == 1));
                e.mem.set_u32(a[1] + 0x20, u32::from(index == 2));
                (index <= 2).into_ret()
            });
            vec![game]
        })
        .run()
        .assert_same();
}
#[test]
fn clear_destroys_files_and_reloads_the_owner() {
    Diff::new(entry!(0x0085_fbd0, save_catalog::clear_saves(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0047_0470, 0x0047_02f0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let game = e.mem.alloc(0x74);
            let list = e.mem.alloc(16);
            let file = e.mem.alloc(4);
            let table = e.mem.alloc(4);
            e.mem
                .set_u32(game + 0x70, if c.word(0) == 0 { 0 } else { list });
            e.mem.set_u32(list, file);
            e.mem.set_u32(list + 4, list + 8);
            e.mem.set_u32(list + 8, 0);
            e.mem.set_u32(list + 12, 0);
            e.mem.set_u32(file, table);
            e.mem.set_u32(table, 0x00ff_a000);
            let replace = c.word(0) == 2;
            e.register_double(0x00ff_a000, move |e, _| {
                if replace {
                    e.mem.set_u32(game + 0x70, 0);
                }
                Ret::default()
            });
            for at in [0x0047_0470, 0x0047_02f0] {
                e.register_double(at, |_, _| Ret::default());
            }
            vec![game]
        })
        .run()
        .assert_same();
}
#[test]
fn sort_uses_both_unsigned_time_words_and_caches_failed_lookups() {
    Diff::new(entry!(0x0085_fc90,save_catalog::newest_first(Ptr,Ptr)->i32))
        .goes_by_address(&[
            0x0040_3d30,
            0x0085_feb0,
            0x0085_fe50,
            0x0085_fe80,
            0x00fd_f070,
            0x00fd_f064,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let table = e.mem.alloc(0x1c);
            e.mem.set_u32(table + 0x18, 0x00ff_a010);
            e.register_double(0x00ff_a010, |_, a| a[0].into_ret());
            e.register_double(0x0040_3d30, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                a[0].into_ret()
            });
            e.register_double(0x0085_feb0, |e, a| (e.mem.u32(a[0] + 4) >= 3).into_ret());
            e.register_double(0x0085_fe50, |e, a| {
                let low = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[1], low);
                e.mem.set_u32(a[1] + 4, u32::MAX);
                a[1].into_ret()
            });
            e.register_double(0x00fd_f070, |e, a| {
                let n = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[1] + 0x14, u32::MAX);
                e.mem.set_u32(a[1] + 0x18, n);
                if n == 0 { u32::MAX } else { 9 }.into_ret()
            });
            for addr in [0x00fd_f064, 0x0085_fe80] {
                e.register_double(addr, |_, _| Ret::default());
            }
            [0, 1]
                .map(|i| {
                    let file = e.mem.alloc(8);
                    e.mem.set_u32(file, table);
                    e.mem.set_u32(file + 4, c.word(i));
                    file
                })
                .to_vec()
        })
        .run()
        .assert_same();
}
