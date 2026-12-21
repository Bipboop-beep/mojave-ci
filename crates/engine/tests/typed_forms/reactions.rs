use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::reactions;
fn component(e: &mut Engine, kind: u32) -> (u32, u32) {
    let owner = e.mem.alloc(32);
    let forms = e.mem.alloc(48);
    let items = e.mem.alloc(24);
    for i in 0..2 {
        let node = owner + 4 + i * 8;
        let item = items + i * 12;
        let form = forms + i * 16;
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, if i == 0 { node + 8 } else { 0 });
        e.mem.set_u32(item, form);
        e.mem.set_u32(item + 4, 7 + i);
        e.mem.set_u32(item + 8, kind);
        e.mem.set_u32(form + 12, 0xff000003 + i);
    }
    e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0040_1000, |e, a| {
        let data = e.mem.alloc(a[0]);
        e.mem.set_u32(data + 8, 0xdeadbeef);
        data.into_ret()
    });
    e.register_double(0x0090_5330, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[1], item + 4);
        Ret::default()
    });
    e.register_double(0x0090_5820, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register_double(0x0040_1030, |e, a| {
        e.mem.set_u32(a[0], 0xdddddddd);
        Ret::default()
    });
    (owner, forms)
}
#[test]
fn reaction_lookup_stops_at_missing_items_and_matches_second_form() {
    Diff::new(entry!(0x0048_bf50,reactions::modifier(Ptr,u32)->u32))
        .family(&LEAVES)
        .goes_by_address(&[0x0071_7e50])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (owner, forms) = component(e, 0);
            if c.word(1) != 0 {
                e.mem.set_u32(owner + 4, 0)
            }
            vec![
                owner,
                [0, forms, forms + 16, forms + 32][c.word(0) as usize],
            ]
        })
        .run()
        .assert_same();
}
fn edit_case(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let (owner, forms) = component(e, c.word(2));
    vec![
        owner,
        [0, forms, forms + 16, forms + 32][c.word(0) as usize],
        c.word(1),
    ]
}
#[test]
fn reaction_edits_distinguish_zero_sum_from_zero_modifier_with_kind() {
    const TARGETS: &[u32] = &[
        0x0071_7e50,
        0x0040_1000,
        0x0040_1030,
        0x0090_5820,
        0x0090_5330,
    ];
    const CASES: &[Input] = &[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, (-8i32) as u32, u32::MAX]),
        Input::Of(&[0, 5]),
    ];
    Diff::new(entry!(0x0048_bfc0, reactions::set_modifier(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(TARGETS)
        .inputs(CASES)
        .setup(edit_case)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_c0b0, reactions::adjust(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(TARGETS)
        .inputs(CASES)
        .setup(edit_case)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_c220, reactions::set_kind(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(TARGETS)
        .inputs(CASES)
        .setup(edit_case)
        .run()
        .assert_same();
}
#[test]
fn reaction_chunks_filter_deleted_forms_and_swap_each_word() {
    Diff::new(entry!(0x0048_bb70, reactions::save_records(Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[0x0071_7e50, 0x0040_1500, 0x005a_6b10, 0x0048_5990])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 32])])
        .setup(|e, c| {
            let (owner, forms) = component(e, 13);
            e.mem.set_u32(forms + 8, c.word(1));
            let swap = c.word(0);
            let output = e.mem.alloc(28);
            e.register_double(0x0040_1500, move |_, _| (0x100 | swap).into_ret());
            e.register_double(0x005a_6b10, |e, a| {
                for i in [0, 4, 8] {
                    e.mem.set_u32(a[0] + i, e.mem.u32(a[0] + i).swap_bytes())
                }
                Ret::default()
            });
            e.register_double(0x0048_5990, move |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                let pos = e.mem.u32(output);
                e.mem.write(output + 4 + pos, &bytes);
                e.mem.set_u32(output, pos + a[2]);
                Ret::default()
            });
            vec![owner]
        })
        .run()
        .assert_same();
}
#[test]
fn resolution_removes_missing_forms_and_retries_the_same_node() {
    Diff::new(entry!(0x0048_bc30, reactions::resolve(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0071_7e50,
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x005b_5e40,
            0x0063_f7b0,
            0x0040_1030,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let (component, forms) = component(e, 1);
            let owner = e.mem.alloc(16);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 0x130, 0xee000130);
            e.mem.set_u32(owner + 12, 0x400);
            let mode = c.word(0);
            e.register_double(0x0048_4e60, |_, _| 17u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) + a[1]);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                let id = a[0] - if mode == 0 { 0 } else { 17 };
                if mode == 1 || mode == 2 && id == forms || mode == 3 && id != forms {
                    0
                } else {
                    id
                }
                .into_ret()
            });
            e.register_double(0xee000130, |_, _| 0x9000u32.into_ret());
            e.register_double(0x005b_5e40, |_, _| Ret::default());
            e.register_double(0x0063_f7b0, |e, a| {
                let next = e.mem.u32(a[0] + 4);
                let item = if next == 0 { 0 } else { e.mem.u32(next) };
                e.mem.set_u32(a[0], item);
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            vec![component, if mode == 0 { 0 } else { owner }]
        })
        .run()
        .assert_same();
}

use engine_typed::forms::reaction_io;

pub(super) fn stream(e: &mut Engine, blocks: bool, report: u32) -> u32 {
    let save = e.mem.alloc(160);
    let buffer = e.mem.alloc(64);
    let record = e.mem.alloc(16);
    let form = e.mem.alloc(16);
    let table = e.mem.alloc(0x134);
    e.mem.set_u32(form, table);
    e.mem.set_u32(table + 0x130, 0xee000130);
    e.mem.set_u32(record, 91);
    e.mem.set_u32(record + 5, 0xa0ff0001);
    e.mem.set_u8(record + 9, 7);
    e.mem.set_u32(save + 20, buffer);
    e.map(0x011d_e000, 4096);
    e.set_global(0x011d_e45c, save);
    e.mem.set_u8(0x011d_e4e8, report as u8);
    e.register_double(0x0086_2110, move |_, _| blocks.into_ret());
    e.register_double(0x0040_8d60, |_, a| a[0].into_ret());
    e.register_double(0x0082_5c00, |e, a| e.mem.u32(a[0] + 20).into_ret());
    for target in [0x004f_d3c0, 0x004f_d3e0] {
        e.register_double(target, move |_, _| {
            if report == 2 { record } else { 0 }.into_ret()
        });
    }
    e.register_double(0x0048_39c0, move |_, _| form.into_ret());
    e.register_double(0xee000130, |_, _| 0xabcdu32.into_ret());
    e.register_double(0x008d_f040, |_, _| 0x15bu32.into_ret());
    e.register_double(0x005b_5e40, |_, _| Ret::default());
    for target in [0x0085_79b0, 0x0085_7a10] {
        e.register_double(target, |e, a| {
            let at = a[0] + 20;
            let cursor = e.mem.u32(at);
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(cursor, &bytes);
            e.mem.set_u32(at, cursor + a[2]);
            Ret::default()
        });
    }
    for target in [0x0085_79e0, 0x0085_7aa0] {
        e.register_double(target, |e, a| {
            let at = a[0] + 20;
            let cursor = e.mem.u32(at);
            let bytes = e.mem.bytes(cursor, a[2]);
            e.mem.write(a[1], &bytes);
            e.mem.set_u32(at, cursor + a[2]);
            true.into_ret()
        });
    }
    buffer
}

fn output_case(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let (owner, _) = component(e, 4);
    stream(e, c.word(1) != 0, c.word(2));
    let count = c.word(3);
    if count == 0 {
        e.mem.set_u32(owner + 12, 0)
    }
    if count < 2 {
        e.mem.set_u32(owner + 4, 0)
    }
    e.register_double(0x005a_e380, move |_, _| count.into_ret());
    vec![owner, c.word(0)]
}
#[test]
fn reaction_size_and_output_include_optional_block_and_patch_counts() {
    const TARGETS: &[u32] = &[
        0x0086_2110,
        0x0040_8d60,
        0x0082_5c00,
        0x004f_d3e0,
        0x0048_39c0,
        0x0085_79b0,
        0x0085_7a10,
        0x0071_7e50,
        0x005a_e380,
    ];
    const CASES: &[Input] = &[
        Input::Of(&[0, 4]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 8192]),
    ];
    Diff::new(entry!(0x0048_c2e0,reaction_io::save_size(Ptr,u32)->u16))
        .family(&LEAVES)
        .goes_by_address(TARGETS)
        .inputs(CASES)
        .setup(output_case)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_c400, reaction_io::save_game(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(TARGETS)
        .inputs(CASES)
        .setup(output_case)
        .run()
        .assert_same();
}
#[test]
fn load_reactions_handles_bad_marker_under_and_overruns_with_or_without_form() {
    Diff::new(entry!(0x0048_c640, reaction_io::load_game(Ptr, u32, u32)))
        .family(&LEAVES)
        .goes_by_address(&[0x0048_bfc0])
        .goes_by_address(&[
            0x0086_2110,
            0x0082_5c00,
            0x004f_d3c0,
            0x0048_39c0,
            0x0085_79e0,
            0x0085_7aa0,
            0x0071_7e50,
            0x008d_f040,
            0x005b_5e40,
            0x0048_bb10,
            0x0040_1000,
            0x0090_5820,
            0x0090_5330,
            0x0040_1030,
        ])
        .inputs(&[
            Input::Of(&[0, 4]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2]),
            Input::Of(&[12, 20, 24]),
        ])
        .setup(|e, c| {
            let (owner, forms) = component(e, 0);
            let mode = c.word(1);
            let mut at = stream(e, mode != 0, c.word(2));
            if mode != 0 {
                e.mem.set_u32(at, if mode == 1 { 0x424c_4f4b } else { 3 });
                e.mem.set_u16(at + 4, c.word(3) as u16);
                at += 6
            }
            e.mem.set_u16(at, 2);
            e.mem.set_u32(at + 2, forms);
            e.mem.set_u32(at + 6, 3);
            e.mem.set_u32(at + 10, forms + 32);
            e.mem.set_u32(at + 14, 11);
            e.register_double(0x0048_bb10, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            vec![owner, c.word(0), 0x81000000]
        })
        .run()
        .assert_same();
}
#[test]
fn loaded_reactions_skip_empty_nodes_and_retry_missing_ids() {
    Diff::new(entry!(
        0x0048_c930,
        reaction_io::resolve_loaded(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0071_7e50, 0x0048_39c0, 0x0063_f7b0, 0x0040_1030])
    .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (owner, forms) = component(e, 1);
        let mode = c.word(1);
        if mode == 0 {
            e.mem.set_u32(owner + 4, 0)
        }
        e.register_double(0x0048_39c0, move |_, a| {
            if a[0] == forms || mode == 2 {
                0
            } else {
                a[0] + 4
            }
            .into_ret()
        });
        e.register_double(0x0063_f7b0, |e, a| {
            let next = e.mem.u32(a[0] + 4);
            let item = if next == 0 { 0 } else { e.mem.u32(next) };
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        vec![owner, c.word(0), u32::MAX]
    })
    .run()
    .assert_same();
}
