use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::voice_paths;
#[test]
fn joins_voice_parts_in_order_and_sets_the_result_after_all_appends() {
    Diff::new(entry!(0x0061_6e20,voice_paths::build_path(Ptr,Ptr,u32,u32,u32,u32,u32)->bool))
        .goes_by_address(&[0x0040_6d50, 0x0043_8390])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let result = e.mem.alloc(48);
            let fail = c.word(0);
            e.register_double(0x0040_6d50, move |e, a| {
                let i = e.mem.u8(a[0]);
                e.mem.set_u32(a[0] + 4 + u32::from(i) * 4, a[2]);
                e.mem.set_u8(a[0], i + 1);
                fail.into_ret()
            });
            e.register_double(0x0043_8390, |e, a| {
                let parts = e.mem.bytes(a[1] + 4, 36);
                e.mem.write(a[0], &parts);
                Ret::default()
            });
            vec![0, result, 0x1000, 0x2000, 0x3000, 0x4000, 0x5000]
        })
        .run()
        .assert_same();
}
#[test]
fn quest_and_topic_share_twenty_five_characters_with_ten_reserved_for_long_quests() {
    Diff::new(entry!(
        0x0061_72c0,
        voice_paths::quest_topic(u32, u32, Ptr, u32)
    ))
    .goes_by_address(&[0x0040_46f0, 0x00ec_6130, 0x0040_6d00])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 4, 10, 11, 26]),
        Input::Of(&[0, 14, 15, 16, 24, 32]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let q = e.mem.alloc(4);
        let t = e.mem.alloc(4);
        let vt = e.mem.alloc(0x13c);
        let out = e.mem.alloc(96);
        e.mem.set_u32(q, vt);
        e.mem.set_u32(t, vt);
        for (slot, len) in [(0x138, c.word(1)), (0x130, c.word(2))] {
            e.mem.set_u32(vt + slot, 0xee000000 + slot);
            e.register_double(0xee000000 + slot, move |_, _| len.into_ret());
        }
        e.register_double(0x0040_46f0, |e, a| {
            for i in 0..a[1] {
                e.mem.set_u8(a[0] + i, b'a');
            }
            e.mem.set_u8(a[0] + a[1], 0);
            Ret::default()
        });
        e.register_double(0x00ec_6130, |e, a| {
            let mut n = 0u32;
            while e.mem.u8(a[0] + n) != 0 {
                n += 1
            }
            n.into_ret()
        });
        e.register_double(0x0040_6d00, |e, a| {
            for (offset, addr) in [(0, a[3]), (40, a[4])] {
                let bytes = e.mem.bytes(addr, 36);
                e.mem.write(a[0] + offset, &bytes);
            }
            Ret::default()
        });
        vec![
            if mode == 0 { 0 } else { q },
            if mode == 1 { 0 } else { t },
            if mode == 2 { 0 } else { out },
            if mode == 3 { 0 } else { 96 },
        ]
    })
    .run()
    .assert_same();
}
#[test]
fn voice_selection_prefers_speaker_then_actor_form_or_race_and_always_destroys_strings() {
    Diff::new(entry!(0x0061_6fa0,voice_paths::full_path(Ptr,Ptr,u32,u32,u32,Ptr)->bool))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_37b0,
            0x0040_37d0,
            0x0061_7400,
            0x0048_4e60,
            0x0063_9b40,
            0x0040_1170,
            0x0091_85e0,
            0x0061_7270,
            0x0060_4780,
            0x0089_1170,
            0x0040_3df0,
            0x0061_6e20,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0x2a, 0x2b, 0x16, 1, 0x12a]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let kind = c.word(1);
            let form = e.mem.alloc(64);
            let actor = e.mem.alloc(64);
            let voice = e.mem.alloc(4);
            let table = e.mem.alloc(0x134);
            for ptr in [form + 48, actor + 48, voice] {
                e.mem.set_u32(ptr, table)
            }
            e.mem.set_u32(table + 0x68, 0xee000068);
            e.mem.set_u32(table + 0x130, 0xee000130);
            e.register_double(0xee000068, move |_, a| {
                if a[0] == actor + 48 && mode == 2 || mode == 4 {
                    0
                } else {
                    voice
                }
                .into_ret()
            });
            e.register_double(0xee000130, move |_, _| {
                if mode == 5 { 0 } else { 0xb000u32 }.into_ret()
            });
            e.register_double(0x0040_37b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
            e.register_double(0x0040_37d0, |e, a| {
                e.mem.set_u32(a[0], 0xdddddddd);
                Ret::default()
            });
            e.register_double(0x0061_7400, |e, a| {
                e.mem.set_u32(a[4], 0x7400);
                Ret::default()
            });
            e.register_double(0x0048_4e60, move |_, _| {
                if mode == 0 { 0 } else { 0x6000u32 }.into_ret()
            });
            e.register_double(0x0063_9b40, move |_, _| {
                if mode == 1 || mode == 2 { actor } else { 0 }.into_ret()
            });
            e.register_double(0x0040_1170, move |_, _| kind.into_ret());
            e.register_double(0x0061_7270, move |_, _| {
                if mode == 3 { 0 } else { form }.into_ret()
            });
            for addr in [0x0091_85e0, 0x0060_4780] {
                e.register_double(addr, move |_, _| {
                    if mode == 4 { 0 } else { voice }.into_ret()
                });
            }
            e.register_double(0x0089_1170, move |_, _| {
                if mode == 6 { 0 } else { 0xa000u32 }.into_ret()
            });
            e.register_double(0x0040_3df0, |_, _| 0xc000u32.into_ret());
            e.register_double(0x0061_6e20, |e, a| {
                e.mem.set_u32(a[1], a[5]);
                false.into_ret()
            });
            vec![
                actor,
                form,
                12,
                24,
                if mode == 7 { 0 } else { 36 },
                e.mem.alloc(8),
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn response_fields_validate_types_and_warn_for_missing_topic_sound_and_idles() {
    Diff::new(entry!(0x0061_7580, voice_paths::init_response(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0048_4e60,
            0x0048_5d50,
            0x0048_39c0,
            0x0040_1170,
            0x00ec_43fb,
            0x0061_a310,
            0x0061_9d00,
            0x0040_37b0,
            0x0040_37d0,
            0x0061_e2b0,
            0x00ec_623a,
            0x005b_5e40,
            0x0043_d4d0,
            0x006e_cd40,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let response = e.mem.alloc(48);
            let owner = e.mem.alloc(16);
            let table = e.mem.alloc(0x13c);
            let setting = e.mem.alloc(4);
            e.mem.set_u32(response, c.word(1));
            e.mem.set_u32(owner, table);
            e.mem.set_u32(owner + 12, 0xffbb);
            e.mem.set_u32(setting, 75);
            for slot in [0x130, 0x138] {
                e.mem.set_u32(table + slot, 0xee000000 + slot);
                e.register_double(0xee000000 + slot, move |_, _| slot.into_ret());
            }
            if mode != 0 {
                for offset in [8, 16, 32, 36] {
                    e.mem.set_u32(response + offset, offset);
                }
            }
            e.register_double(0x0048_4e60, |_, _| 0x100u32.into_ret());
            e.register_double(0x0048_5d50, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) + a[1]);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                if mode == 2 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x0040_1170, move |_, a| {
                if mode >= 3 {
                    0x148u32
                } else {
                    match a[0] {
                        264 => 0x45,
                        272 => 0xd,
                        _ => 0x48,
                    }
                }
                .into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, _| owner.into_ret());
            e.register_double(0x0061_a310, move |_, _| {
                if mode == 2 { 0 } else { owner }.into_ret()
            });
            e.register_double(0x0061_9d00, move |_, _| {
                if mode == 3 { 0 } else { owner }.into_ret()
            });
            e.register_double(0x0061_e2b0, |e, a| {
                e.mem.set_u32(a[1], 0x6100);
                Ret::default()
            });
            e.register_double(0x00ec_623a, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret::default()
            });
            e.register_double(0x0043_d4d0, move |_, _| setting.into_ret());
            e.register_double(0x006e_cd40, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            for addr in [0x0040_37b0, 0x0040_37d0, 0x005b_5e40] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![response, owner]
        })
        .run()
        .assert_same();
}
