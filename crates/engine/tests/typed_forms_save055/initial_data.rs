use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::initial_data;

fn initial_fixture(e: &mut Engine) -> (u32, u32) {
    let game = e.mem.alloc(128);
    let reference = e.mem.alloc(128);
    let table = e.mem.alloc(0x230);
    e.mem.set_u32(reference, table);
    e.mem.set_u32(reference + 12, 0xff000123);
    for offset in [0x228, 0x1cc] {
        let address = 0xf0000000 + offset;
        e.mem.set_u32(table + offset, address);
        e.register_double(address, |_, _| Ret::default());
    }
    e.map(0x011d_e000, 4096);
    e.map(0x011c_3000, 4096);
    e.mem.set_u32(0x011d_e45c, game);
    e.mem.set_u32(0x011c_3b3c, 0x4321);
    e.register_double(0x0085_72f0, |e, a| {
        e.mem.set_u32(a[0], 0);
        a[0].into_ret()
    });
    e.register_double(0x005b_5e40, |_, _| Ret::default());
    (game, reference)
}

#[test]
fn save_location_selects_world_or_cell_and_reports_unplaced_actors() {
    Diff::new(entry!(
        0x0085_a520,
        initial_data::save_initial(Ptr, Ptr, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(&[
        0x00ec_43fb,
        0x0085_72f0,
        0x008d_6f30,
        0x0054_ddd0,
        0x0086_1b70,
        0x0056_53d0,
        0x005d_43c0,
        0x0041_d460,
        0x0043_6aa0,
        0x0043_0830,
        0x0085_79b0,
        0x005b_5e40,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Of(&[1, 2, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (game, r) = initial_fixture(e);
        let cell = e.mem.alloc(32);
        let world = e.mem.alloc(32);
        let process = e.mem.alloc(48);
        e.mem.set_u32(cell + 12, 321);
        e.mem.set_u32(world + 12, 123);
        e.mem.set_u32(r + 0x68, process);
        e.mem.set_u32(process + 0x28, mode.wrapping_sub(3));
        for i in 0..6 {
            e.mem.set_u32(r + 16 + 4 * i, 0x7fc00000 + i);
        }
        e.register_double(0x00ec_43fb, move |_, a| {
            if mode == 0 && a[3] == 0x0118_41cc {
                0u32
            } else {
                r
            }
            .into_ret()
        });
        e.register_double(0x008d_6f30, move |_, _| {
            if mode <= 2 { cell } else { 0 }.into_ret()
        });
        e.register_double(0x0054_ddd0, move |_, _| {
            if mode == 2 { world } else { 0 }.into_ret()
        });
        e.register_double(0x0086_1b70, |_, a| (a[1] + 1).into_ret());
        e.register_double(0x0056_53d0, move |_, _| (mode >= 4).into_ret());
        e.register_double(0x005d_43c0, move |_, _| (r + 0x44).into_ret());
        e.register_double(0x0041_d460, move |_, _| (mode == 5).into_ret());
        e.register_double(0x0043_6aa0, move |_, _| (r + 16).into_ret());
        e.register_double(0x0043_0830, move |_, _| (r + 28).into_ret());
        e.register_double(0x0085_79b0, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        vec![game, r, c.word(1)]
    })
    .run()
    .assert_same();
}
#[test]
fn load_initial_handles_legacy_cells_player_exteriors_and_detachment() {
    Diff::new(entry!(
        0x0085_ac30,
        initial_data::load_initial(Ptr, Ptr, u32)
    ))
    .goes_by_address(&[
        0x00ec_43fb,
        0x0085_72f0,
        0x008d_f040,
        0x0085_7bd0,
        0x0085_79e0,
        0x0086_1c00,
        0x0057_5700,
        0x0057_5830,
        0x0086_24e0,
        0x0048_39c0,
        0x008d_6f30,
        0x0040_6d90,
        0x0058_75a0,
        0x0042_5fd0,
        0x0056_53d0,
        0x0054_ca90,
        0x0044_5570,
        0x0057_3800,
        0x005b_5e40,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        Input::Of(&[0, 2, 4]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let (game, r) = initial_fixture(e);
        let place = e.mem.alloc(32);
        let other = e.mem.alloc(32);
        if mode == 3 {
            e.mem.set_u32(0x011d_ea3c, r);
        }
        e.register_double(0x00ec_43fb, move |_, a| {
            let result = match (a[0], a[3]) {
                (p, 0x0118_41cc) if p == r && mode >= 3 => r,
                (p, 0x0118_3fb4) if p == r && mode < 2 => r,
                (p, 0x0118_3fb4) if p == place && matches!(mode, 4 | 5) => place,
                (p, 0x0118_3fd0) if p == place && (6..=9).contains(&mode) => place,
                _ => 0,
            };
            result.into_ret()
        });
        e.register_double(0x008d_f040, move |_, _| (0x15a + mode).into_ret());
        e.register_double(0x0085_79e0, |e, a| {
            for (i, value) in [
                17,
                (-4096.75f32).to_bits(),
                8191.75f32.to_bits(),
                42,
                0x80000000,
                0x7fc00001,
                7,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_u32(a[1] + 4 * i as u32, value);
            }
            Ret::default()
        });
        e.register_double(0x0086_1c00, |_, a| (a[1] + 100).into_ret());
        e.register_double(0x0048_39c0, move |_, _| place.into_ret());
        e.register_double(0x008d_6f30, move |_, _| {
            match mode {
                4 | 6 | 7 => place,
                8 | 12 => 0,
                _ => other,
            }
            .into_ret()
        });
        e.register_double(0x0040_6d90, |_, a| {
            (f32::from_bits(a[0]).round_ties_even() as i32).into_ret()
        });
        e.register_double(0x0058_75a0, move |_, _| {
            if mode == 8 { 0 } else { place }.into_ret()
        });
        e.register_double(0x0042_5fd0, move |_, _| (mode == 7).into_ret());
        e.register_double(0x0056_53d0, move |_, _| (mode >= 11).into_ret());
        for address in [
            0x0085_7bd0,
            0x0057_5700,
            0x0057_5830,
            0x0086_24e0,
            0x0054_ca90,
            0x0044_5570,
            0x0057_3800,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        vec![game, r, c.word(1)]
    })
    .run()
    .assert_same();
}
#[test]
fn change_flags_follow_seen_data_container_package_and_editor_location() {
    Diff::new(entry!(0x0085_91b0,initial_data::check_flags(Ptr,Ptr,u32)->u32))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0085_9120,
            0x00ec_43fb,
            0x0055_5bc0,
            0x0042_5fd0,
            0x0054_4c30,
            0x0054_4c60,
            0x005d_43c0,
            0x0041_8520,
            0x0093_3790,
            0x008a_ad40,
            0x0056_53d0,
            0x0057_5d70,
            0x008d_6f30,
            0x0040_6d90,
            0x0058_75a0,
            0x005b_5e40,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
            Input::Of(&[0, 4, 0x80000026]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let (game, r) = initial_fixture(e);
            let table = e.mem.alloc(0x2a0);
            let process = e.mem.alloc(0x70);
            let process_table = e.mem.alloc(0x230);
            e.mem.set_u32(r, table);
            if mode >= 6 {
                e.mem.set_u32(r + 0x68, process);
            }
            e.mem.set_u32(process, process_table);
            for (vtable, slot, answer) in [
                (table, 0x100, u32::from(mode >= 5)),
                (table, 0x298, u32::from(mode == 6)),
                (table, 0x294, if mode == 7 || mode == 8 { 8 } else { 0 }),
                (table, 0x22c, u32::from(mode == 7)),
                (process_table, 0x20c, 0),
                (process_table, 0x22c, u32::from(mode >= 7)),
            ] {
                let target = if vtable == table {
                    0xe0010000 + slot
                } else {
                    0xe0020000 + slot
                };
                e.mem.set_u32(vtable + slot, target);
                e.register_double(target, move |_, _| answer.into_ret());
            }
            e.mem.set_u32(table + 0x170, 0xe0000170);
            e.register_double(0xe0000170, |e, a| {
                e.mem.set_f32(a[1], -8192.25);
                e.mem.set_f32(a[1] + 4, 4096.75);
                a[1].into_ret()
            });
            if mode == 12 {
                e.mem.set_u32(0x011d_ea3c, r);
            }
            e.register_double(0x0085_9120, |_, a| a[2].into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                let hit = match a[3] {
                    0x0118_3fb4 => mode < 2,
                    0x0118_41cc => mode >= 3,
                    0x0118_46d4 => mode >= 5,
                    _ => false,
                };
                (if hit { r } else { 0 }).into_ret()
            });
            for (addr, value) in [
                (0x0055_5bc0, mode),
                (0x0042_5fd0, u32::from(mode == 1)),
                (0x0054_4c30, 3),
                (0x0054_4c60, 4),
                (0x005d_43c0, u32::from(mode != 3)),
                (0x0041_8520, u32::from(mode != 4)),
                (0x0093_3790, 0x100),
                (0x008a_ad40, u32::from(mode == 6)),
                (0x0056_53d0, u32::from(mode == 11)),
                (0x0057_5d70, if mode == 8 { 7 } else { 8 }),
                (0x008d_6f30, u32::from(mode != 10)),
                (0x0058_75a0, 9),
            ] {
                e.register_double(addr, move |_, _| value.into_ret());
            }
            e.register_double(0x0040_6d90, |_, a| {
                (f32::from_bits(a[0]).round_ties_even() as i32).into_ret()
            });
            vec![game, r, c.word(1)]
        })
        .run()
        .assert_same();
}
