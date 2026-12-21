use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::{
    ai, cell_refs, crt, dispatch, game_update,
    interface::{self, character_preview},
    scripts,
};
#[test]
fn click_uses_first_hit_and_preserves_fallback_byte() {
    Diff::new(entry!(0x007f_e6c0,character_preview::click(Ptr,u8,u32,u32)->u8))
        .family(&leaf::LEAVES)
        .family(&ai::AI)
        .family(&game_update::GAME_UPDATE)
        .family(&cell_refs::CELL_REFS)
        .family(&crt::CRT)
        .family(&scripts::SCRIPTS)
        .family_with_doubles(&interface::INTERFACE)
        .family_with_doubles(&dispatch::DISPATCH)
        .goes_by_address(&[
            0x00e9_8f20,
            0x00e9_8fa0,
            0x0070_5fc0,
            0x00a7_1080,
            0x00e9_8e20,
            0x007f_b790,
            0x00a0_3c90,
            0x007f_e910,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 0x82]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 3, 4, 5]),
        ])
        .setup(|e, c| {
            for page in [0x011d_8000, 0x011f_6000, 0x011d_e000] {
                e.map(page, 4096);
            }
            let menu = e.mem.alloc(0x110);
            let interface = e.mem.alloc(0x48);
            e.mem.set_u32(0x011d_8a80, interface);
            e.mem.set_f32(interface + 0x40, 14.75);
            e.mem.set_f32(interface + 0x38, -41.25);
            e.mem.set_u32(menu + 0x24, 0xabcd);
            e.mem.set_u32(menu + 0x18, 0x7788);
            e.mem.set_u32(0x011f_6d98, 0x7654);
            for i in 0..4 {
                e.mem.set_u32(menu + 0xd8 + i * 4, i + 1);
                e.mem.set_u32(menu + 0xe8 + i * 4, i + 11);
            }
            match c.word(1) {
                1 => e.mem.set_u32(menu + 0xdc, 0),
                2 => e.mem.set_u32(menu + 0xf4, 0),
                _ => {}
            }
            let first = c.word(2);
            let list = e.mem.alloc(4);
            e.mem.set_u32(list, if first == 5 { 0 } else { 0x800 });
            e.register_double(0x00e9_8f20, move |e, a| {
                e.mem.set_u32(a[0] + 0x1c, list);
                Ret {
                    eax: a[0],
                    ..Default::default()
                }
            });
            e.register_double(0x0070_5fc0, |e, a| {
                e.mem.set_u32(a[0] + 0x14, a[1]);
                Ret::default()
            });
            e.register_double(0x00e9_8e20, move |e, a| {
                let button = e.mem.u32(a[0] + 0x14);
                Ret {
                    eax: u32::from(first == 5 || (first != 0 && button >= first)),
                    ..Default::default()
                }
            });
            for address in [0x00e9_8fa0, 0x00a7_1080, 0x00ad_8830, 0x007f_e910] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x00ad_7550, |_, a| Ret {
                eax: a[1],
                ..Default::default()
            });
            e.register_double(0x00a0_3c90, |_, _| Ret {
                eax: 0x1010,
                ..Default::default()
            });
            e.register_double(0x007f_b790, |_, _| Ret {
                eax: 0x1234_5678,
                ..Default::default()
            });
            vec![menu, c.word(0), 0x111, 0x222]
        })
        .goes_by_address(&[0x00ad_8830])
        .run()
        .assert_same();
}

#[test]
fn preview_draw_passes_the_borrowed_target_to_the_menu_then_releases_it() {
    use engine_typed::{extra_data, forms, multibound};
    const CALLS: &[u32] = &[
        0x0043_c4b0,
        0x004a_0ea0,
        0x00b6_e110,
        0x0063_3c90,
        0x00b6_b260,
        0x00b6_b8d0,
        0x004a_0eb0,
        0x004a_0fd0,
        0x00b6_bee0,
        0x00b6_c0d0,
        0x0066_b0d0,
        0x00b6_b790,
        0x007f_ba00,
        0x00b6_da10,
        0x0045_cec0,
        0x004a_0f60,
    ];
    Diff::new(entry!(
        0x007f_e1f0,
        character_preview::draw_preview(Ptr, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .family(&extra_data::EXTRA_DATA)
    .family(&forms::FORMS)
    .family(&multibound::MULTIBOUND)
    .family(&game_update::GAME_UPDATE)
    .family_with_doubles(&interface::INTERFACE)
    .goes_by_address(CALLS)
    .inputs(&[
        Input::Of(&[0, 0x7654]),
        Input::Of(&[0x3e80_0000, 0x7f80_1234]),
    ])
    .setup(|e, c| {
        for page in [0x0105_5000, 0x0107_8000, 0x011d_8000, 0x011f_9000] {
            e.map(page, 4096);
        }
        let menu = e.mem.alloc(0x110);
        let interface = e.mem.alloc(0x94);
        let renderer = e.mem.alloc(4);
        let table = e.mem.alloc(0xb8);
        e.mem.set_u32(renderer, table);
        e.mem.set_u32(0x011d_8a80, interface);
        e.mem.set_u32(0x011f_91d4, 0x400);
        e.mem.set_u32(interface + 0x90, 0x501);
        e.mem.set_u32(menu + 0x104, 0x502);
        e.mem.set_u32(0x0105_559c, c.word(1));
        e.mem.set_f32(0x0107_8a60, 0.5);
        e.mem.set_f32(0x0107_8a64, 0.75);
        for slot in [0xac, 0xb4] {
            let address = 0x4567_0000 + slot;
            e.mem.set_u32(table + slot, address);
            e.register_double(address, move |e, a| {
                if slot == 0xac {
                    for i in [0, 4, 8, 12] {
                        let channel = e.mem.u32(a[1] + i);
                        e.mem.set_u32(menu + 0xa8 + i, channel);
                    }
                }
                Ret::default()
            });
        }
        for &address in CALLS.iter().chain(&[0x00c4_f270, 0x00c4_f2d0]) {
            e.register_double(address, move |e, a| {
                let eax = match address {
                    0x0043_c4b0 => renderer,
                    0x004a_0ea0 => 0x700,
                    0x00b6_e110 => 0x701,
                    0x00b6_b260 => 0x702,
                    0x0063_3c90 | 0x0066_b0d0 => {
                        e.mem.set_u32(a[0], a[1]);
                        a[0]
                    }
                    _ => 0,
                };
                Ret {
                    eax,
                    ..Default::default()
                }
            });
        }
        vec![menu, c.word(0), 0x8234, 0x4321]
    })
    .goes_by_address(&[0x00c4_f270, 0x00c4_f2d0])
    .run()
    .assert_same();
}
