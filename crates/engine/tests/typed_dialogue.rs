use engine as _;
use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::dialogue;

#[test]
fn start_line() {
    Diff::new(entry!(0x0098_39b0,dialogue::start_line(Ptr,u32,u32,u32,u32,u8,u32)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .inputs(&[
            Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23,
            ]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            let case = c.word(0);
            let flag = c.word(1);
            let said = c.word(2) != 0;
            for page in [
                0x011f_1000,
                0x011d_e000,
                0x0119_a000,
                0x0108_d000,
                0x0101_a000,
                0x011c_4000,
                0x011c_e000,
                0x011c_f000,
            ] {
                e.map(page, 0x1000);
            }
            let manager = e.mem.alloc(16);
            let actor = e.mem.alloc(0x700);
            let process = e.mem.alloc(0x80);
            let table = e.mem.alloc(0x500);
            let controller = e.mem.alloc(0x200);
            let group = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x200);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem
                .set_f32(0x011f_1bf0, if case == 14 { 0.0 } else { 3.5 });
            e.mem.set_f64(0x0101_a6b8, 4294967296.);
            e.mem.set_u32(0x011c_4b4c, 1);
            e.register_double(0x00aa_5230, |_, _| 0x4000_0000u32.into_ret());
            e.register_double(0x0062_4700, move |_, _| (group + 0xb0).into_ret());
            let (kind, sub, low, high) = match case {
                13 => (2, u32::MAX, 0, 0),
                14 | 15 => (2, 0, 0x011c_e4c8, 0x011c_fb20),
                16 => (2, 3, 0x011c_e248, 0x011c_eba4),
                17 => (2, 4, 0x011c_fcbc, 0x011c_ed40),
                18 => (2, 5, 0x011c_f898, 0x011c_f858),
                19 => (4, 0, 0x011c_e35c, 0x011c_f24c),
                20 => (4, 2, 0x011c_fa4c, 0x011c_f0b0),
                _ => (2, 2, 0, 0),
            };
            if low != 0 {
                e.mem.set_f32(low + 4, 2.0);
                e.mem.set_f32(high + 4, 6.0);
            }
            let topics = e.mem.alloc(0x80);
            let cell = e.mem.alloc(0x200);
            e.mem.set_u32(actor, table);
            e.mem.set_u32(process, table);
            e.mem.set_u32(actor + 0x68, process);
            e.mem.set_u32(actor + 0x40, cell);
            e.mem.set_u32(controller + 0x80, group);
            e.mem.set_f32(0x0108_d24c, 1e9);
            e.mem.set_u8(0x011f_1768, u8::from(case == 0));
            e.mem
                .set_u32(0x011f_170c, if case == 3 { u32::MAX - 999 } else { 0 });
            e.mem.set_u32(actor + 0x108, if case == 4 { 3 } else { 0 });
            e.mem.set_u32(process + 0x28, u32::from(case == 5));
            e.mem.set_u32(0x0119_a424, if case == 8 { 0 } else { 3 });
            e.mem.set_u32(0x0119_a444, topics);
            e.mem.set_u32(topics + 24, 0x1234);
            if case == 9 {
                e.mem.set_u32(0x011d_ea3c, actor);
                e.mem.set_u8(actor + 0x608, 1);
                e.mem.set_u32(topics + 24, 0);
            }
            for slot in [
                0x100, 0x428, 0x30c, 0x20c, 0x22c, 0x214, 0x280, 0x2a4, 0x1f4,
            ] {
                e.mem.set_u32(table + slot, 0x1000 + slot);
            }
            e.register_double(0x1100, move |_, _| (case != 1).into_ret());
            e.register_double(0x00fd_f060, move |_, _| {
                match case {
                    2 => 1499u32,
                    3 => 500,
                    _ => 1500,
                }
                .into_ret()
            });
            e.register_double(0x1428, move |_, _| {
                if case == 12 { controller } else { 0 }.into_ret()
            });
            e.register_double(0x130c, move |_, _| (case == 6).into_ret());
            e.register_double(0x120c, move |_, _| {
                if case == 7 && flag == 0 { 1u32 } else { 0 }.into_ret()
            });
            e.register_double(0x122c, |_, _| 0u32.into_ret());
            e.register_double(0x1214, move |_, _| u32::from(case == 10).into_ret());
            // JIP G101 can select an ally, decline the line, or stay disabled.
            if (21..=23).contains(&case) {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0098_4156), |e, words| {
                    assert_eq!(&words[1..4], &[0, 2, 2]);
                    e.mem.set_u32(words[0] + 0x600, 1);
                    Some(e.mem.u32(words[0] + 0x604))
                });
                if case != 23 {
                    e.set_jip_patches(jip_patches::FIXES);
                }
                e.mem
                    .set_u32(actor + 0x604, if case == 22 { 0 } else { 0x4567 });
            }
            e.register_double(0x1280, move |e, a| {
                if (21..=23).contains(&case) {
                    assert_eq!(e.mem.u32(actor + 0x600), u32::from(case != 23));
                    assert_eq!(a[1], if case == 21 { 0x4567 } else { actor });
                    assert_eq!([a[5], a[6], a[8]], [u32::from(case != 21); 3]);
                }
                said.into_ret()
            });
            e.register_double(0x12a4, |_, _| ().into_ret());
            e.register_double(0x11f4, |_, a| (a[0] + 0x30).into_ret());
            vec![
                manager,
                actor,
                0,
                kind,
                sub,
                flag,
                if case == 11 || (14..=20).contains(&case) {
                    controller
                } else {
                    0
                },
            ]
        })
        .goes_by_address(&[0x00aa_5230])
        .goes_by_address(&[0x0062_4700])
        .run()
        .assert_same();
}
