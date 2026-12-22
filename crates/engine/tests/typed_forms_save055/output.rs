use engine as _;
use engine_core::{
    prelude::*,
    save_picture,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_output;
const PLAYER_CALLS: &[u32] = &[
    0x0040_37b0,
    0x0055_d520,
    0x0057_8870,
    0x008d_6f30,
    0x0085_1cb0,
    0x0087_f9f0,
    0x0086_2370,
    0x0040_37d0,
];

fn setup_player(e: &mut Engine, mode: u32) -> u32 {
    let game = e.mem.alloc(192);
    let player = e.mem.alloc(128);
    let table = e.mem.alloc(0x134);
    e.mem.set_u32(player, table);
    e.mem.set_u32(table + 0x130, 0xee000130);
    e.map(0x011d_e000, 4096);
    e.mem.set_u32(0x011d_ea3c, player);
    e.mem.set_cstr(player + 16, b"Courier");
    e.mem.set_cstr(player + 32, b"Mojave");
    e.register_double(0xee000130, move |_, _| {
        if mode == 3 { 0 } else { player + 32 }.into_ret()
    });
    e.register_double(0x0040_37b0, |_, a| a[0].into_ret());
    e.register_double(0x0055_d520, move |_, _| (player + 16).into_ret());
    e.register_double(0x0057_8870, move |e, a| {
        e.mem.set_u32(a[1], if mode < 2 { player + 32 } else { 0 });
        Ret::default()
    });
    e.register_double(0x008d_6f30, move |_, _| {
        if mode == 4 { 0 } else { player }.into_ret()
    });
    e.register_double(0x0085_1cb0, |_, _| 3_723_999u32.into_ret());
    e.register_double(0x0087_f9f0, |_, _| 0x10027u32.into_ret());
    e.register_double(0x0086_2370, |_, _| 123u32.into_ret());
    e.register_double(0x0040_37d0, |_, _| Ret::default());
    game
}
#[test]
fn automatic_name_cleans_each_invalid_character_and_retries_collisions() {
    Diff::new(entry!(0x0086_0ae0, save_output::automatic_name(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(PLAYER_CALLS)
        .goes_by_address(&[
            0x0040_6d30,
            0x0040_6d00,
            0x0086_0e00,
            0x0040_3df0,
            0x0046_4f30,
            0x004d_c110,
            0x0045_6a20,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = setup_player(e, mode);
            let out = e.mem.alloc(260);
            e.register_double(0x0040_6d30, |e, a| {
                let text = if a[2] == 0x0101_1584 {
                    vec![]
                } else {
                    e.mem.cstr(a[2])
                };
                e.mem.set_cstr(a[0], &text);
                0u32.into_ret()
            });
            e.register_double(0x0040_6d00, |e, a| {
                match a[2] {
                    0x0108_1b08 => e.mem.set_cstr(a[0], b"Save 1 - A\"B:C?"),
                    0x0108_1b44 => e.mem.set_cstr(a[0], b" #2"),
                    _ => {
                        let text = e.mem.cstr(a[5]);
                        e.mem.set_cstr(a[0], &text);
                    }
                }
                Ret::default()
            });
            e.register_double(0x0086_0e00, |e, a| {
                e.mem
                    .cstr(a[0])
                    .iter()
                    .position(|b| b"\"?:".contains(b))
                    .map_or(0, |i| a[0] + i as u32)
                    .into_ret()
            });
            for addr in [0x0040_3df0, 0x0046_4f30, 0x004d_c110] {
                e.register_double(addr, |_, _| 88u32.into_ret());
            }
            e.register_double(0x0045_6a20, move |e, _| {
                let attempt = e.mem.u32(game);
                e.mem.set_u32(game, attempt + 1);
                (mode == 1 && attempt == 0).into_ret()
            });
            vec![game, if mode == 0 { 0 } else { out }]
        })
        .run()
        .assert_same();
}
#[test]
fn save_header_numbers_manual_saves_tracks_measurement_and_places_deferred_pixels() {
    Diff::new(entry!(
        0x0086_1130,
        save_output::write_header(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(PLAYER_CALLS)
    .goes_by_address(&[
        0x0086_20f0,
        0x0085_6850,
        0x0044_a670,
        0x0085_7b50,
        0x00fd_f0e0,
        0x0086_7de0,
        0x0086_7da0,
        0x00fd_f0d8,
        0x0047_c850,
        0x00c3_e340,
        0x0087_8f60,
        0x00c3_e310,
        0x0086_1610,
        0x004d_c200,
        0x004d_c1f0,
        0x00ec_62c0,
        0x0064_dac0,
        0x0047_20a0,
        0x0085_58a0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let kind = c.word(1);
        let game = setup_player(e, if mode == 4 { 2 } else { mode });
        let file = e.mem.alloc(1024);
        let pixels = e.mem.alloc(12);
        let image = e.mem.alloc(8);
        let signature = e.mem.alloc(32);
        let deferred = mode == 5;
        save_picture::on_for_tests(Some(deferred));
        e.mem.set_cstr(signature, b"FO3SAVEGAME");
        e.mem.set_u32(image, image + 4);
        e.mem.set_u32(image + 4, 0xee000010);
        e.mem.set_u32(file, 8);
        e.mem.write(pixels, &[0x33; 12]);
        e.mem.set_u32(game + 0x44, if mode == 0 { 0 } else { 123 });
        e.mem.set_u32(game + 0x8c, u32::MAX);
        e.mem.set_u32(game + 0xa8, kind);
        e.mem.set_u8(game + 0x75, 0x7d);
        for page in [0x011a_2000, 0x0103_5000, 0x0107_f000, 0x0120_2000] {
            e.map(page, 4096);
        }
        e.mem.set_cstr(0x0107_fad4, b"quicksave");
        e.mem.set_cstr(0x0107_fae0, b"autosave");
        let name = e.mem.alloc(32);
        let text: &[u8] = match kind {
            1 => b"my quicksave 7",
            2 => b"autosave 7",
            _ => b"Save 7",
        };
        e.mem.set_cstr(name, text);
        e.mem.set_u32(0x011a_2224, signature);
        e.mem.set_u32(0x0120_2d98, 42);
        e.mem.set_f64(0x0103_56d8, 24.0);
        e.register_double(0xee000010, move |e, _| {
            let picture = save_picture::take(e);
            if deferred {
                let shot = picture.unwrap();
                assert_eq!(shot.offset, e.mem.u32(file) - 12);
                assert_eq!(shot.bytes.len(), 12);
            } else {
                assert!(picture.is_none());
            }
            Ret::default()
        });
        e.register_double(0x0085_7b50, |e, a| {
            let at = e.mem.u32(a[1]);
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[1] + at, &bytes);
            e.mem.set_u32(a[1], at + a[3]);
            a[3].into_ret()
        });
        e.register_double(0x0044_a670, |e, a| {
            (e.mem.cstr(a[0]).len() as u32).into_ret()
        });
        e.register_double(0x0086_7de0, |_, _| 112u32.into_ret());
        e.register_double(0x0086_7da0, |_, _| 15.875f64.into_ret());
        e.register_double(0x0047_c850, move |_, _| (mode == 0).into_ret());
        e.register_double(0x0087_8f60, move |e, a| {
            e.mem.set_u32(a[0], 2);
            e.mem.set_u32(a[1], 2);
            if deferred {
                save_picture::allow(true);
                save_picture::deferred(8);
                save_picture::shot(2, 2);
            }
            if mode == 1 { 0 } else { image }.into_ret()
        });
        e.register_double(0x0086_1610, |_, _| 12u32.into_ret());
        e.register_double(0x004d_c200, |_, _| 1920i32.into_ret());
        e.register_double(0x004d_c1f0, |_, _| 1080i32.into_ret());
        e.register_double(0x00ec_62c0, |_, _| 2u64.into_ret());
        e.register_double(0x0064_dac0, move |_, _| pixels.into_ret());
        e.register_double(0x0047_20a0, |e, a| e.mem.u32(a[0]).into_ret());
        for addr in [
            0x0086_20f0,
            0x0085_6850,
            0x00c3_e340,
            0x00c3_e310,
            0x0085_58a0,
        ] {
            e.register_double(addr, |_, _| Ret::default());
        }
        for addr in [0x00fd_f0e0, 0x00fd_f0d8] {
            e.register_double(addr, |e, a| {
                e.mem.write(a[0], &[7; 16]);
                Ret::default()
            });
        }
        vec![game, file, if kind == 0 { 0 } else { name }]
    })
    .goes_by_address(&[0x00ec_7750])
    .run()
    .assert_same();
    save_picture::on_for_tests(None);
}
