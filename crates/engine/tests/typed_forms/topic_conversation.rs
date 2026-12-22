use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::topic_conversation;

#[test]
fn conversation_clears_old_items_runs_results_and_follows_unused_topics() {
    Diff::new(entry!(0x0061_b440,topic_conversation::create_conversation(u32,u32,u32,u32)->u32))
        .family(&LEAVES)
        .goes_by_address(&[
            0x005c_90d0,
            0x0063_f7b0,
            0x0040_1170,
            0x0046_1690,
            0x00ec_ada6,
            0x0061_b320,
            0x0061_b9f0,
            0x0057_9200,
            0x0061_f150,
            0x0090_5820,
            0x0040_3d30,
            0x009e_32d0,
            0x0041_3f40,
            0x00ec_adb8,
            0x0083_c7b0,
            0x0096_11e0,
            0x0083_c820,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let speaker = e.mem.alloc(0x40);
            let target = e.mem.alloc(0x40);
            let form = e.mem.alloc(0x40);
            let table = e.mem.alloc(0x134);
            e.mem.set_u32(table + 0x68, 0x00ff_a000);
            e.mem.set_u32(table + 0x130, 0x00ff_a010);
            e.mem.set_u32(speaker, table);
            e.mem.set_u32(speaker + 0x20, form);
            e.mem.set_u32(form + 0x30, table);
            let list = e.mem.alloc(8);
            let topic = e.mem.alloc(0x40);
            let first = e.mem.alloc(0x1c);
            let last = e.mem.alloc(0x1c);
            let info = e.mem.alloc(0x50);
            let choices = e.mem.alloc(16);
            let response = e.mem.alloc(4);
            e.mem.set_u32(response, 0x7010);
            e.mem.set_u32(choices, topic + 4);
            e.mem.set_u32(choices + 4, choices + 8);
            e.mem.set_u32(choices + 8, topic + 8);
            if mode != 6 {
                e.mem.set_u32(first + 12, info);
            }
            if mode == 1 {
                e.mem.set_u32(list, last);
            }
            e.map(0x011c_3f2c, 4);
            e.mem.set_u32(0x011c_3f2c, 0x1234);
            e.map(0x011c_beac, 4);
            e.mem.set_u8(0x011c_beac, u8::from(c.word(1) != 0));
            e.register_double(0x0063_f7b0, |e, a| {
                e.mem.set_u64(a[0], 0);
                Ret::default()
            });
            e.register_double(0x0040_1170, move |_, _| {
                if mode == 2 { 0x2bu32 } else { 0x102b }.into_ret()
            });
            e.register_double(0x00ff_a000, |_, _| 0u32.into_ret());
            e.register_double(0x00ff_a010, |_, _| 0x7014u32.into_ret());
            e.register_double(0x0046_1690, move |_, a| {
                if a[1] == 0xd2 { topic } else { topic + 12 }.into_ret()
            });
            e.register_double(0x0061_b9d0, |_, _| 17u32.into_ret());
            e.register_double(0x005a_e380, move |e, a| {
                if a[0] == choices {
                    2u32
                } else if mode == 3 {
                    100
                } else if e.mem.u32(a[0]) == 0 {
                    0
                } else if e.mem.u32(a[0] + 4) == 0 {
                    1
                } else {
                    2
                }
                .into_ret()
            });
            e.register_double(0x0061_b320, move |_, a| {
                match a[0] {
                    t if t == topic && mode != 4 && mode != 5 => first,
                    t if t == topic + 12 && mode == 4 => first,
                    t if t == topic + 4 && mode != 10 => last,
                    t if t == topic + 8 => last,
                    _ => 0,
                }
                .into_ret()
            });
            e.register_double(0x0061_b9f0, move |_, _| (mode % 3).into_ret());
            e.register_double(0x0057_9200, move |_, _| (mode != 7).into_ret());
            e.register_double(0x0090_5820, |e, a| {
                let item = e.mem.u32(a[1]);
                if e.mem.u32(a[0]) == 0 {
                    e.mem.set_u32(a[0], item);
                } else {
                    let tail = e.mem.alloc(8);
                    e.mem.set_u32(tail, item);
                    e.mem.set_u32(a[0] + 4, tail);
                }
                Ret::default()
            });
            e.register_double(0x0040_3d30, |e, a| {
                assert_eq!(a[2], 2000);
                e.mem.write(a[0], &[0; 2000]);
                a[0].into_ret()
            });
            e.register_double(0x009e_32d0, move |_, _| {
                if mode >= 8 { choices } else { 0 }.into_ret()
            });
            e.register_double(0x0041_3f40, |_, a| a[0].into_ret());
            let mut draws = 0u32;
            e.register_double(0x00ec_adb8, move |_, _| {
                let draw = draws % 2;
                draws += 1;
                draw.into_ret()
            });
            e.register_double(0x0083_c7b0, move |_, a| (a[0] == first).into_ret());
            e.register_double(0x0096_11e0, move |_, _| speaker.into_ret());
            e.register_double(0x0083_c820, move |_, _| response.into_ret());
            for address in [
                0x005c_90d0,
                0x00ec_ada6,
                0x0061_f170,
                0x0061_f150,
                0x0070_3c00,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            vec![
                if mode == 1 { 0 } else { speaker },
                target,
                if mode == 0 { 0 } else { list },
                if mode == 4 { 0 } else { topic },
            ]
        })
        .goes_by_address(&[0x005a_e380, 0x0061_b9d0, 0x0061_f170])
        .run()
        .assert_same();
}
