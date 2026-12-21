use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::rendered::{self, RenderedMenu};

#[test]
fn idle_observes_last_open_frame_and_callbacks_before_distortion() {
    Diff::new(entry!(
        0x007f_af10,
        rendered::on_idle(Ptr<RenderedMenu>) -> bool
    ))
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .goes_by_address(&[0x0070_79f0])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0x102]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x42c8_0000, 0x7f80_1234]),
    ])
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        e.map(0x011d_8000, 0x1000);
        e.mem.set_u32(0x011f_63a8, 100);
        let menu = e.mem.alloc(0xd8);
        let table = e.mem.alloc(0x50);
        e.mem.set_u32(menu, table);
        e.mem.set_u8(menu + 0xb8, c.word(0) as u8);
        e.mem.set_u32(menu + 0xa4, c.word(3));
        let open = c.word(1);
        let mode = c.word(2);
        e.register_double(0x0070_79f0, move |_, _| Ret {
            eax: open,
            ..Default::default()
        });
        for slot in [0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c] {
            let address = 0x4567_0000 + slot;
            e.mem.set_u32(table + slot, address);
            e.register_double(address, move |e, _| {
                match slot {
                    0x48 if mode != 0 => e.mem.set_u8(menu + 0x4d, 1),
                    0x38 => e.mem.set_u8(menu + 0x60, 1),
                    0x3c => e.mem.set_u8(menu + 0x74, 1),
                    0x44 if mode == 2 => e.mem.set_u8(menu + 0x95, 1),
                    _ => {}
                }
                Default::default()
            });
        }
        vec![menu]
    })
    .run()
    .assert_same();
}

#[test]
fn distortion_reschedules_only_above_the_limit() {
    Diff::new(entry!(
        0x007f_b310,
        rendered::update_distortion(Ptr<RenderedMenu>, f32)
    ))
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::multibound::MULTIBOUND)
    .goes_by_address(&[0x00ec_adb8])
    .inputs(&[
        Input::Of(&[0, 0x3f80_0000, 0x4080_0000, 0x40a0_0000, 0x7f80_0001]),
        Input::Of(&[0, 0x4000_0000]),
        Input::Of(&[23, u32::MAX]),
    ])
    .setup(|e, c| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x011d_b000, 0x1000);
        e.set_global(0x0101_2070, 1.0f64);
        e.mem.set_f32(0x011d_b524, 0.5);
        e.mem.set_u32(0x011d_b4fc, 7);
        let menu = e.mem.alloc(0xd8);
        e.mem.set_u8(menu + 0x95, 1);
        e.mem.set_f32(menu + 0x98, 1.0);
        e.mem.set_u32(menu + 0xa0, c.word(1));
        let random = c.word(2);
        e.register_double(0x00ec_adb8, move |_, _| Ret {
            eax: random,
            ..Default::default()
        });
        vec![menu, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_addition_reads_both_sources_before_writing() {
    Diff::new(entry!(0x007f_b730,rendered::add_color(Ptr,Ptr,Ptr)->Ptr))
        .inputs(&[
            Input::Of(&[0, 4, 16, 20, 32]),
            Input::Of(&[1, 0x3f80_0001, 0x7f80_0000, 0x7f80_1234]),
        ])
        .setup(|e, c| {
            let base = e.mem.alloc(44);
            e.mem.set_u32(base, c.word(1));
            e.mem.set_f32(base + 4, 1.0);
            e.mem.set_f32(base + 8, -2.5);
            e.mem.set_f32(base + 16, 0.5);
            e.mem.set_u32(base + 20, 0x3380_0000);
            e.mem.set_f32(base + 24, 2.5);
            vec![base, base + c.word(0), base + 16]
        })
        .run()
        .assert_same();
}

#[test]
fn player_scale_uses_world_bound_radius_and_menu_parent() {
    Diff::new(entry!(0x007f_d660, rendered::scale_player(Ptr, f32)))
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0xbf00_0000]),
            Input::Of(&[0x4020_0000, 0x7f80_1234, 0x3f80_0001]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .goes_by_address(&[0x00b5_ca70])
        .setup(|e, c| {
            e.map(0x0102_1000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global(0x0102_1928, 1.00000006f64);
            e.mem.set_u32(0x011f_91d4, 0x3456);
            let menu = e.mem.alloc(0x104);
            let player = e.mem.alloc(0x24);
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(menu + 0xfc, player);
            e.mem.set_u32(menu + 0x100, 0x7890);
            e.mem.set_u32(player + 0x20, bound);
            e.mem.set_u32(bound + 0xc, c.word(1));
            e.register_double(0x00b5_ca70, |_, _| Default::default());
            vec![menu, c.word(0)]
        })
        .run()
        .assert_same();
}

fn overlay_setup(e: &mut engine_core::Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let owner = e.mem.alloc(0xd8);
    let mut menus = [0; 3];
    for (i, offset) in [0xd2, 0xd0, 0xd1].into_iter().enumerate() {
        if c.word(0) & (1 << i) != 0 {
            let menu = e.mem.alloc(0x30);
            let node = e.mem.alloc(0x34);
            e.mem.set_u32(menu + 0x2c, node);
            let culled = (c.word(1) >> i) & 1;
            e.mem.set_u32(node + 0x30, 0x4050 | culled);
            e.mem.set_u8(owner + offset, culled as u8);
            menus[i] = menu;
        }
    }
    e.register_double(0x00a0_9030, move |_, a| Ret {
        eax: match a[0] {
            0x3e9 => menus[0],
            0x3f8 => menus[1],
            0x423 => menus[2],
            _ => unreachable!(),
        },
        ..Default::default()
    });
    vec![owner]
}
#[test]
fn overlay_visibility_preserves_already_hidden_and_absent_menus() {
    Diff::new(entry!(0x007f_c790, rendered::hide_overlays(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 4, 7]), Input::Of(&[0, 1, 3, 5, 7])])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x00a0_9030])
        .setup(overlay_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_c8d0, rendered::restore_overlays(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 4, 7]), Input::Of(&[0, 1, 3, 5, 7])])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x00a0_9030])
        .setup(overlay_setup)
        .run()
        .assert_same();
}
#[test]
fn terminal_flag_tests_only_bit_fourteen() {
    Diff::new(entry!(0x007f_f8e0,rendered::has_flag_4000(Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x4000, 0xffff_bfff, u32::MAX])])
        .setup(|e, c| {
            let object = e.mem.alloc(0x34);
            e.mem.set_u32(object + 0x30, c.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn shutdown_plays_the_returned_sound_and_releases_the_local_handle() {
    Diff::new(entry!(0x007f_fe40, rendered::play_shutdown_sound()))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::audio::AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011c_1000, 0x1000);
            e.mem.set_u32(0x011c_16bc, 0x1428_37ae);
            let local = c.word(0) != 0;
            e.map(0x011f_7000, 0x1000);
            e.mem.set_u32(0x011f_7078, 1);
            e.register_double(0x00ae_5680, move |e, a| {
                e.mem.set_u32(a[1], 0x4545);
                Ret {
                    eax: if local { a[1] } else { 0x3456 },
                    ..Default::default()
                }
            });
            e.register_double(0x00ad_8830, |_, _| Default::default());
            vec![]
        })
        .goes_by_address(&[0x00ad_8830])
        .run()
        .assert_same();
}

#[test]
fn rendered_menu_initialization_releases_screen_texture_after_scanlines() {
    use engine_typed::{animation, game_update};
    Diff::new(entry!(0x007f_c150, rendered::initialize(Ptr)))
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x4080_0000, 0x7f80_1234]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&animation::ANIMATION)
        .family(&game_update::GAME_UPDATE)
        .goes_by_address(&[
            0x00aa_13e0,
            0x00b6_60d0,
            0x0066_b0d0,
            0x004a_1040,
            0x00b5_5840,
            0x005b_5e40,
            0x007f_c2b0,
            0x0045_cec0,
        ])
        .setup(|e, c| {
            let menu = e.mem.alloc(0xd8);
            let block = if c.word(0) == 0 {
                0
            } else {
                e.mem.alloc(0x280)
            };
            e.map(0x011d_b000, 0x1000);
            e.mem.set_u32(0x011d_b450, c.word(2));
            e.mem.set_f32(0x011d_b474, 0.875);
            e.mem.set_u32(0x011d_b3dc, 0x5678);
            e.register_double(0x00aa_13e0, move |_, _| Ret {
                eax: block,
                ..Default::default()
            });
            e.register_double(0x00b6_60d0, |_, a| Ret {
                eax: a[0],
                ..Default::default()
            });
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Default::default()
                }
            });
            e.register_double(0x004a_1040, |e, a| {
                if a[0] != 0 {
                    e.mem.set_u32(a[0] + 0x19c, a[1]);
                }
                Default::default()
            });
            let screen = c.word(1) != 0;
            e.register_double(0x00b5_5840, move |e, a| {
                let texture = if a[0] == 0x5678 {
                    0x6789
                } else if screen {
                    0x3456
                } else {
                    0
                };
                e.mem.set_u32(a[2], texture);
                Default::default()
            });
            for address in [0x005b_5e40, 0x007f_c2b0, 0x0045_cec0] {
                e.register_double(address, |_, _| Default::default());
            }
            vec![menu]
        })
        .run()
        .assert_same();
}

fn light_allocation_size(_: &mut engine_core::Engine, words: &[u32]) -> Option<u32> {
    assert!(words.is_empty());
    Some(0x110)
}
#[test]
fn menu_light_attaches_or_reuses_nodes_and_honors_jip_allocation_size() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    use engine_typed::{ai, cell_refs, extra_data, game_update, multibound, scene};
    const CALLS: &[u32] = &[
        0x007f_c6f0,
        0x0043_8170,
        0x0043_81b0,
        0x00aa_13e0,
        0x00a7_d670,
        0x0066_b0d0,
        0x0044_0460,
        0x00b5_c940,
        0x00a5_9c60,
        0x0045_0f90,
        0x00a5_b950,
        0x0065_3270,
        0x0043_b1b0,
        0x005b_5e40,
    ];
    Diff::new(entry!(0x007f_c400,rendered::create_menu_light(Ptr,u32,Ptr)->bool))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, jip_patches::FIXES, jip_patches::INSTALLED]),
            Input::Flag,
            Input::Flag,
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&game_update::GAME_UPDATE)
        .family(&extra_data::EXTRA_DATA)
        .family(&ai::AI)
        .family(&multibound::MULTIBOUND)
        .family_with_doubles(&scene::SCENE)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .goes_by_address(CALLS)
        .setup(|e, c| {
            let mode = c.word(0);
            let installed = c.word(1) & jip_patches::INSTALLED != 0;
            let hook = c.word(2) != 0;
            e.set_jip_patches(c.word(1));
            if hook {
                e.on_site(
                    SiteSlot::new(Owner::Jip, 0x007f_c4da),
                    light_allocation_size,
                );
            }
            e.map(0x011f_9000, 0x1000);
            e.mem.set_u32(0x011f_91c8, 0x8765);
            let menu = e.mem.alloc(0xd8);
            let node = e.mem.alloc(0x80);
            let table = e.mem.alloc(0xe0);
            let light = e.mem.alloc(0x110);
            if mode != 0 {
                e.mem.set_u32(menu + 8, node);
            }
            e.mem.set_u32(menu + 4, node);
            e.mem.set_u32(node, table);
            e.mem.set_u32(node + 0x18, node);
            e.mem.set_f32(node + 0x58, 3.5);
            e.mem.set_f32(node + 0x5c, -0.75);
            e.mem.set_f32(node + 0x60, 1.25);
            e.mem.set_u32(table + 0x9c, 0x5555_6000);
            e.mem.set_u32(table + 0xc, 0x5555_6004);
            e.mem.set_u32(table + 0xdc, 0x5555_6008);
            e.register_double(0x0043_8170, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Default::default()
                }
            });
            e.register_double(0x5555_6000, move |e, a| {
                let fallback = e.mem.u32(a[1]) == 0x0107_85c4;
                let found = mode >= 4 || (fallback && (mode == 2 || mode == 3));
                Ret {
                    eax: if found { node } else { 0 },
                    ..Default::default()
                }
            });
            e.register_double(0x5555_6004, move |_, _| Ret {
                eax: node,
                ..Default::default()
            });
            e.register_double(0x0065_3270, move |_, _| Ret {
                eax: if mode == 2 { light } else { 0 },
                ..Default::default()
            });
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], if installed && hook { 0x110 } else { 0xfc });
                Ret {
                    eax: if mode == 5 { 0 } else { light },
                    ..Default::default()
                }
            });
            e.register_double(0x00a7_d670, |_, a| Ret {
                eax: a[0],
                ..Default::default()
            });
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Default::default()
                }
            });
            for address in [
                0x007f_c6f0,
                0x0043_81b0,
                0x0044_0460,
                0x00b5_c940,
                0x5555_6008,
                0x00a5_9c60,
                0x0045_0f90,
                0x00a5_b950,
                0x0043_b1b0,
                0x005b_5e40,
            ] {
                e.register_double(address, |_, _| Default::default());
            }
            vec![menu, 0x1234, if c.word(3) == 0 { 0 } else { 0x7654 }]
        })
        .run()
        .assert_same();
}
#[test]
fn screen_light_combines_base_pulse_burst_and_hold() {
    use engine_typed::{game_update, interface, sky};
    Diff::new(entry!(
        0x007f_b5a0,
        rendered::update_screen_light(Ptr<RenderedMenu>, f32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 3, 7, 11, 15]),
        Input::Of(&[0x3f80_0001, 0x7f80_1234]),
    ])
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&interface::INTERFACE)
    .family(&game_update::GAME_UPDATE)
    .family(&sky::SKY)
    .goes_by_address(&[0x004e_44d0, 0x00a5_9c60])
    .setup(|e, c| {
        for page in [0x011f_4000, 0x011d_b000, 0x0101_1000] {
            e.map(page, 0x1000);
        }
        let menu = e.mem.alloc(0xd8);
        let light = e.mem.alloc(0x180);
        let mask = c.word(0);
        e.mem
            .set_u32(menu + 0x1c, if mask & 1 == 0 { 0 } else { light });
        for (offset, bit) in [(0x94, 2), (0x4d, 4), (0x60, 8)] {
            e.mem.set_u8(menu + offset, u8::from(mask & bit != 0));
        }
        for (offset, value) in [(0, 0.25), (4, 0.875), (8, 1.0)] {
            e.mem.set_f32(menu + 0x2c + offset, value);
            e.mem.set_f32(0x011f_4998 + offset, 1.0 - value);
        }
        e.mem.set_u32(menu + 0x38, c.word(1));
        e.mem.set_f32(menu + 0x3c, 0.875);
        e.mem.set_f32(menu + 0x5c, 0.375);
        e.mem.set_f32(menu + 0x8c, 0.625);
        e.mem.set_f32(0x011d_b434, 0.31);
        e.mem.set_f32(0x011d_b4a8, 0.77);
        e.mem.set_f32(0x011d_b3ec, 0.13);
        e.set_global(0x0101_1588, 0.5f64);
        e.register_double(0x004e_44d0, |_, _| Ret {
            st0: 0.375,
            ..Default::default()
        });
        e.register_double(0x00a5_9c60, |_, _| Default::default());
        vec![menu, 123.0f32.to_bits()]
    })
    .run()
    .assert_same();
}
