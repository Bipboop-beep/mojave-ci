use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::spell_lists;
fn lists(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(192);
    let owner = base + 0x7c;
    e.map(0x011d_e000, 4096);
    e.map(0x011c_3000, 4096);
    e.set_global(0x011d_ea3c, base);
    e.set_global(0x011c_3f2c, base);
    e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0048_d150, |_, a| (a[0] + 12).into_ret());
    e.register_double(0x0041_81e0, |_, a| a[0].into_ret());
    e.register_double(0x0094_c6c0, |e, a| {
        e.mem.set_u32(a[0] + 16, a[1]);
        Ret::default()
    });
    e.register_double(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let (item, tail) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + 4))
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, tail);
        Ret::default()
    });
    owner
}
#[test]
fn clearing_drains_both_heads_in_place() {
    Diff::new(entry!(0x0048_d0f0, spell_lists::clear(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0071_7e50, 0x0048_d150, 0x0063_f7b0])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let owner = lists(e);
            for (mask, offset) in [(1, 4), (2, 12)] {
                if c.word(0) & mask != 0 {
                    let tail = e.mem.alloc(8);
                    e.mem.set_u32(owner + offset, 3);
                    e.mem.set_u32(owner + offset + 4, tail);
                    e.mem.set_u32(tail, 4);
                }
            }
            vec![owner]
        })
        .run()
        .assert_same();
}
#[test]
fn spell_add_notifies_player_only_for_new_entries_outside_loading() {
    Diff::new(entry!(0x0048_d170,spell_lists::add(Ptr,u32)->bool))
        .goes_by_address(&[
            0x0071_7e50,
            0x005f_65d0,
            0x005a_e3d0,
            0x0041_81e0,
            0x0045_16b0,
            0x0094_c6c0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let owner = lists(e);
            let mode = c.word(0);
            e.register_double(0x005f_65d0, move |_, _| (mode == 1).into_ret());
            e.register_double(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                e.mem.set_u32(a[1], 0x1234);
                Ret::default()
            });
            e.register_double(0x0045_16b0, move |_, _| {
                (0x100 | u32::from(mode == 2)).into_ret()
            });
            if mode == 3 {
                e.set_global(0x011d_ea3c, 0u32);
            }
            vec![if mode == 4 { owner + 24 } else { owner }, c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn initialization_moves_leveled_spells_and_unlinks_unknown_tail_after_valid_head() {
    Diff::new(entry!(0x0048_d400, spell_lists::resolve(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0071_7e50,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x00ec_43fb,
            0x0072_6c60,
            0x0041_81e0,
            0x0094_c6c0,
            0x0048_d210,
            0x0063_f7b0,
            0x0090_5330,
            0x0047_4cb0,
            0x005b_5e40,
        ])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let list = lists(e);
            let base = list - 0x7c;
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(base, table);
            e.mem.set_u32(table + 0x130, 0xee000130);
            let mode = c.word(1);
            let owner = c.word(0);
            let tail = e.mem.alloc(8);
            e.mem.set_u32(list + 4, 1);
            e.mem.set_u32(list + 8, tail);
            e.mem.set_u32(tail, 2);
            e.register_double(0x0048_4e60, |_, _| 0x100u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], a[1] + e.mem.u32(a[0]));
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                if mode == 0 || mode == 1 && a[0] & 1 == 0 {
                    0
                } else {
                    a[0]
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                match a[3] {
                    0x0118_3060 if a[0] & 1 != 0 => a[0] + 100,
                    0x0118_7818 if mode == 2 => a[0] + 200,
                    0x0118_46e8 => base,
                    _ => 0,
                }
                .into_ret()
            });
            e.register_double(0x0072_6c60, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                e.mem.set_u32(a[1], 53);
                Ret::default()
            });
            e.register_double(0x0090_5330, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register_double(0x0048_d210, |e, a| {
                e.mem.set_u32(a[0] + 12, a[1]);
                true.into_ret()
            });
            e.register_double(0x0047_4cb0, move |_, _| (owner == 1).into_ret());
            e.register_double(0xee000130, |_, _| 0xdeadbeefu32.into_ret());
            e.register_double(0x005b_5e40, |_, _| Ret::default());
            vec![list, if owner == 0 { 0 } else { base }]
        })
        .run()
        .assert_same();
}
fn populated(e: &mut Engine) -> u32 {
    let list = e.mem.alloc(20);
    for (offset, id) in [(4, 31), (12, 57)] {
        let form = e.mem.alloc(16);
        e.mem.set_u32(form + 12, id);
        e.mem.set_u32(list + offset, form);
    }
    let hole = e.mem.alloc(8);
    let last = e.mem.alloc(8);
    e.mem.set_u32(list + 8, hole);
    e.mem.set_u32(hole + 4, last);
    e.mem.set_u32(last, e.mem.u32(list + 12));
    list
}
#[test]
fn old_size_includes_both_lists_and_wraps_at_sixteen_bits() {
    Diff::new(entry!(0x0048_d8f0,spell_lists::old_size(Ptr,u32)->u16))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0086_2110,
            0x0040_8d60,
            0x005a_e380,
            0x004f_d3e0,
            0x0048_39c0,
            0x005b_5e40,
        ])
        .inputs(&[
            Input::Of(&[0, 16]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2, 16383]),
        ])
        .setup(|e, c| {
            let list = populated(e);
            super::reactions::stream(e, c.word(1) != 0, c.word(2));
            let count = c.word(3);
            e.register_double(0x005a_e380, move |_, a| {
                if a[0] == list + 4 { count } else { 1 }.into_ret()
            });
            vec![list, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn legacy_save_skips_holes_and_backfills_combined_count() {
    Diff::new(entry!(0x0048_da20, spell_lists::save_old(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0086_2110,
            0x0040_8d60,
            0x0082_5c00,
            0x004f_d3e0,
            0x0048_39c0,
            0x0085_79b0,
            0x0085_7a10,
            0x0071_7e50,
            0x0048_d150,
            0x005b_5e40,
        ])
        .inputs(&[
            Input::Of(&[0, 16]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let list = populated(e);
            super::reactions::stream(e, c.word(1) != 0, c.word(2));
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0048_d150, |_, a| (a[0] + 12).into_ret());
            vec![list, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn buffer_save_counts_normal_and_leveled_spells_separately() {
    Diff::new(entry!(0x0048_e040, spell_lists::save_buffer(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0042_8110,
            0x0042_80f0,
            0x0086_5f20,
            0x0086_5df0,
            0x0086_5ff0,
        ])
        .inputs(&[Input::Of(&[0, 16]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let list = if c.word(1) == 0 {
                e.mem.alloc(20)
            } else {
                populated(e)
            };
            let buffer = e.mem.alloc(32);
            let flags = c.word(0);
            e.register_double(0x0042_8110, move |e, a| {
                e.mem.set_u32(a[1], flags);
                a[1].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| (e.mem.u32(a[0]) & a[1] != 0).into_ret());
            e.register_double(0x0086_5f20, |e, a| {
                let at = e.mem.u32(a[0]) + 1;
                e.mem.set_u32(a[0], at);
                at.into_ret()
            });
            e.register_double(0x0086_5df0, |_, _| Ret::default());
            e.register_double(0x0086_5ff0, |e, a| {
                e.mem.set_u32(a[0] + 4 * a[2], a[1]);
                Ret::default()
            });
            vec![list, buffer]
        })
        .run()
        .assert_same();
}
#[test]
fn legacy_load_checks_block_lengths_missing_ids_and_versioned_duplicates() {
    Diff::new(entry!(0x0048_dca0, spell_lists::load_old(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0086_2110,
            0x0082_5c00,
            0x004f_d3c0,
            0x0048_39c0,
            0x0085_79e0,
            0x0085_7aa0,
            0x008d_f040,
            0x005b_5e40,
            0x0047_0470,
            0x00ec_43fb,
            0x005f_65d0,
        ])
        .inputs(&[
            Input::Of(&[0, 16]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x46, 0x47]),
            Input::Of(&[14, 18, 22]),
        ])
        .setup(|e, c| {
            let list = populated(e);
            let mode = c.word(1);
            let version = c.word(2);
            let mut at = super::reactions::stream(e, mode != 0, 0);
            if mode != 0 {
                e.mem.set_u32(at, if mode == 1 { 0x424c_4f4b } else { 3 });
                e.mem.set_u16(at + 4, c.word(3) as u16);
                at += 6;
            }
            e.mem.set_u16(at, 4);
            for (offset, id) in [(2, 31), (6, 57), (10, 57), (14, 99)] {
                e.mem.set_u32(at + offset, id);
            }
            e.register_double(0x008d_f040, move |_, _| (0x100 | version).into_ret());
            e.register_double(0x0047_0470, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register_double(0x0048_39c0, |_, a| {
                if a[0] == 99 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x00ec_43fb, |_, a| {
                match (a[0], a[3]) {
                    (31, 0x0118_3060) | (57, 0x0118_7818) => a[0] + 100,
                    _ => 0,
                }
                .into_ret()
            });
            e.register_double(0x005f_65d0, |e, a| {
                (e.mem.u32(a[0]) == e.mem.u32(a[1])).into_ret()
            });
            e.register_double(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            vec![list, c.word(0), 0x81000000]
        })
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}
