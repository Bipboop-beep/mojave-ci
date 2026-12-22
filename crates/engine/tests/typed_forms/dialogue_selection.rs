use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::dialogue_selection;

trait SelectionCases {
    fn selection_cases(self, linked: bool) -> Diff;
}
impl SelectionCases for Diff {
    fn selection_cases(self, linked: bool) -> Diff {
        self.family(&LEAVES)
            .goes_by_address(&[
                0x0096_a2d0,
                0x0046_ffb0,
                0x0047_0470,
                0x0048_7f50,
                0x009e_32d0,
                0x0046_0140,
                0x0067_33e0,
                0x0045_5620,
                0x005f_5760,
                0x0068_0c30,
                0x0061_aef0,
                0x0093_5a40,
                0x0061_aed0,
                0x0061_9410,
                0x0061_97c0,
                0x0086_3d90,
                0x006a_7af0,
                0x0061_8920,
                0x0061_b9f0,
                0x0061_af10,
                0x0082_5c00,
                0x0044_edb0,
                0x0061_a2d0,
            ])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
                Input::Flag,
            ])
            .setup(move |e, c| {
                let mode = c.word(0);
                let topic = e.mem.alloc(0x60);
                let speaker = e.mem.alloc(0x20);
                let vt = e.mem.alloc(0x100);
                e.mem.set_u32(speaker, vt);
                e.mem.set_u32(vt + 0xfc, 0x00ff_a000);
                e.register_double(0x00ff_a000, |_, _| true.into_ret());
                let target = e.mem.alloc(16);
                let said = e.mem.alloc(4);
                e.mem.set_u8(said, 0xff);
                if mode == 1 {
                    e.mem.set_u32(topic + 8, 0x20);
                }
                let entry = e.mem.alloc(0x34);
                let quest = e.mem.alloc(0x60);
                let first = e.mem.alloc(0x50);
                let second = e.mem.alloc(0x50);
                let head = e.mem.alloc(16);
                e.mem.set_u32(head, if linked { first } else { entry });
                if linked {
                    e.mem.set_u32(head + 4, head + 8);
                    e.mem.set_u32(head + 8, second);
                }
                let source = e.mem.alloc(8);
                e.mem.set_u32(source, first);
                e.mem.set_u32(source + 4, second);
                e.mem.set_u32(entry, quest);
                e.mem.set_u32(entry + 8, source);
                e.mem.set_u32(entry + 16, 2);
                let record = e.mem.alloc(12);
                if mode == 12 {
                    e.mem.set_u32(entry + 0x24, 1);
                    e.mem.set_u32(record + 4, second);
                    e.mem.set_u32(record + 8, u32::MAX);
                }
                let excluded = e.mem.alloc(8);
                let previous = e.mem.alloc(0x18);
                e.mem.set_u32(excluded, previous);
                e.mem
                    .set_u32(previous + 12, if mode == 7 { first } else { 0 });
                e.mem.set_u32(previous + 16, topic);
                e.mem.set_u32(previous + 20, quest);
                let links = e.mem.alloc(8);
                e.mem.set_u32(links, topic);
                e.map(0x011d_ea3c, 4);
                e.mem
                    .set_u32(0x011d_ea3c, if mode == 10 { target } else { 0 });
                e.register_double(0x0061_9df0, move |_, _| (mode == 13).into_ret());
                e.register_double(0x0061_a2d0, move |_, _| topic.into_ret());
                e.register_double(0x0096_a2d0, |e, a| {
                    e.mem.set_u64(a[0], 0);
                    a[0].into_ret()
                });
                e.register_double(0x009e_32d0, move |_, a| {
                    if a[0] == topic || matches!(mode, 9..=11) {
                        links
                    } else {
                        0
                    }
                    .into_ret()
                });
                for address in [0x0046_0140, 0x005d_8a70] {
                    e.register_double(address, move |_, _| head.into_ret());
                }
                e.register_double(0x0067_33e0, move |_, _| quest.into_ret());
                e.register_double(0x0045_5620, move |_, _| (mode != 2).into_ret());
                e.register_double(0x005f_5760, |_, a| (a[0] + 0x54).into_ret());
                e.register_double(0x0068_0c30, move |_, _| (mode != 3).into_ret());
                e.register_double(0x0061_aef0, move |_, _| (mode == 4).into_ret());
                e.register_double(0x0093_5a40, move |_, a| (a[1] == first).into_ret());
                e.register_double(0x0061_e600, move |e, a| {
                    e.mem.set_u8(a[1], 1);
                    (mode != 5).into_ret()
                });
                e.register_double(0x0061_aed0, move |_, _| (mode == 6).into_ret());
                e.register_double(0x0061_9410, move |_, a| {
                    (matches!(mode, 6 | 8 | 12) || mode == 15 && a[0] == first).into_ret()
                });
                e.register_double(0x0061_b9f0, |_, _| 0i32.into_ret());
                e.register_double(0x0061_af10, |_, _| false.into_ret());
                e.register_double(0x0082_5c00, |e, a| e.mem.u32(a[0] + 20).into_ret());
                e.register_double(0x0044_edb0, |e, a| e.mem.u32(a[0] + 16).into_ret());
                e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
                e.register_double(0x0061_97c0, |e, a| {
                    let array = e.mem.alloc(16);
                    e.mem.set_u32(a[0] + 4, array);
                    e.mem.set_u32(a[0] + 12, 0);
                    a[0].into_ret()
                });
                e.register_double(0x0086_3d90, |e, a| {
                    let count = e.mem.u32(a[0] + 12);
                    let at = e.mem.u32(a[0] + 4) + count * 4;
                    e.mem.set_u32(at, e.mem.u32(a[1]));
                    e.mem.set_u32(a[0] + 12, count + 1);
                    count.into_ret()
                });
                e.register_double(0x006a_7af0, move |_, _| record.into_ret());
                e.register_double(0x0061_bc10, |e, a| {
                    assert_eq!(a[1], 2);
                    let at = e.mem.u32(a[0] + 4) + a[1] * 4;
                    e.mem.set_u32(at, a[2]);
                    e.mem.set_u32(a[0] + 12, 3);
                    Ret::default()
                });
                e.register_double(0x005a_e3d0, |e, a| {
                    let mut node = a[0];
                    while e.mem.u32(node + 4) != 0 {
                        node = e.mem.u32(node + 4);
                    }
                    if e.mem.u32(node) != 0 {
                        let next = e.mem.alloc(8);
                        e.mem.set_u32(node + 4, next);
                        node = next;
                    }
                    e.mem.set_u32(node, e.mem.u32(a[1]));
                    Ret::default()
                });
                e.register_double(0x0048_7f50, |_, _| 1u32.into_ret());
                for address in [0x0046_ffb0, 0x0047_0470, 0x0061_8920] {
                    e.register_double(address, |_, _| Ret::default());
                }
                let mut args = vec![
                    if mode == 0 { 0 } else { topic },
                    said,
                    speaker,
                    target,
                    c.word(1),
                ];
                if !linked {
                    args.push(if matches!(mode, 7 | 11 | 14) {
                        topic
                    } else {
                        0
                    });
                }
                args.push(if matches!(mode, 7 | 14) { excluded } else { 0 });
                args
            })
    }
}
#[test]
fn topic_selection_orders_links_filters_candidates_and_uses_said_fallback() {
    Diff::new(
        entry!(0x0061_a7d0,dialogue_selection::pick_topic_info(Ptr,Ptr,u32,u32,u8,u32,u32)->u32),
    )
    .selection_cases(false)
    .goes_by_address(&[
        0x005a_e3d0,
        0x005d_8a70,
        0x0061_9df0,
        0x0061_bc10,
        0x0071_7e50,
    ])
    .run()
    .assert_same();
}
#[test]
fn linked_selection_tests_quest_exclusion_group_end_and_random_choice() {
    Diff::new(
        entry!(0x0061_af30,dialogue_selection::pick_linked_info(Ptr,Ptr,u32,u32,u8,u32)->u32),
    )
    .selection_cases(true)
    .goes_by_address(&[0x005a_e3d0])
    .run()
    .assert_same();
}
