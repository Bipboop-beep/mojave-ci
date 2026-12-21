use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr,
};
use engine_typed::interface::pipboy;

#[test]
fn knob_motion_clamps_both_directions_before_updating_the_scene() {
    Diff::new(entry!(0x007f_8320, pipboy::update_knobs(Ptr, f32)))
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0x4000_0000, 0x4100_0000, 0x7f80_0011]),
            Input::Of(&[0, 1, 7]),
            Input::Of(&[0, 0x3f80_0000, 0x7f80_1234]),
        ])
        .goes_by_address(&[0x0064_04b0, 0x00a5_9c60])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .setup(|e, c| {
            e.map(0x011d_b000, 0x1000);
            e.set_global(0x011d_b370, 1.0f32);

            let manager = e.mem.alloc(0x170);
            for i in 0..3 {
                let at = manager + 4 * i;
                e.mem.set_u32(
                    at + 0x100,
                    if c.word(1) & (1 << i) == 0 {
                        0
                    } else {
                        0xabc0 + i
                    },
                );
                e.mem
                    .set_u32(at + 0x10c, [0, 3.0f32.to_bits(), c.word(2)][i as usize]);
                e.mem.set_u32(
                    at + 0x118,
                    [2.0f32.to_bits(), 0, 1.0f32.to_bits()][i as usize],
                );
                e.mem.set_u32(at + 0x124, 1.0f32.to_bits());
            }
            e.register_double(0x0064_04b0, move |e, a| {
                let slot = manager + 0x100 + (a[0] - 0xabc0) * 4;
                e.mem.set_u32(slot, 0xbbbb);
                Default::default()
            });
            e.register_double(0x00a5_9c60, |_, _| Default::default());
            vec![manager, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn move_knob_uses_low_sound_byte_and_quiets_rate() {
    Diff::new(entry!(
        0x007f_8610,
        pipboy::move_knob(Ptr, u32, f32, f32, u8)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, u32::MAX]),
        Input::Of(&[0, 1, 256]),
        Input::Of(&[0xbf00_0000, 0x7f80_0123]),
    ])
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family(&engine_typed::dispatch::DISPATCH)
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        let manager = e.mem.alloc(0x170);
        e.mem.set_u32(manager + 0x118, 1.0f32.to_bits());
        sound_fixture(e);
        vec![manager, c.word(0), c.word(2), c.word(2), c.word(1)]
    })
    .goes_by_address(&[0x00ad_8830])
    .run()
    .assert_same();
}

fn sound_fixture(e: &mut engine_core::Engine) {
    e.register_double(0x00ad_7550, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        engine_core::Ret {
            eax: a[1],
            ..Default::default()
        }
    });
    e.register_double(0x00ad_8830, |_, _| Default::default());
}

#[test]
fn tab_changes_observe_signed_zero_unordered_targets_and_open_state() {
    Diff::new(entry!(
        0x007f_a0f0,
        pipboy::set_tab_knob_position(Ptr, u32, u8)
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 256]),
        Input::Of(&[0x8000_0000, 0x3f80_0000, 0x7f80_1234]),
        Input::Of(&[0, 0x7fc0_0012]),
    ])
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family(&engine_typed::dispatch::DISPATCH)
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        e.map(0x011d_b000, 0x1000);
        e.mem.set_u8(0x011d_b378, c.word(0) as u8);
        e.mem.set_u32(0x011d_b28c, 0x7f80_0123);
        let manager = e.mem.alloc(0x170);
        e.mem.set_u32(manager + 0x138, c.word(2));
        e.mem.set_u32(manager + 0x120, c.word(3));
        sound_fixture(e);
        vec![manager, 2, c.word(1)]
    })
    .goes_by_address(&[0x00ad_8830])
    .run()
    .assert_same();
}

#[test]
fn screen_pick_scales_uv_and_matches_released_buttons() {
    use engine_core::{typed::leaf, Ret};
    use engine_typed::{
        ai, ai_queries, cell_refs, crt, dispatch, game_update, interface, multibound, scene,
        scripts,
    };
    Diff::new(entry!(0x007f_8720,pipboy::pick_screen(Ptr,u8,u8,u32,u32,u32)->u8))
        .family(&leaf::LEAVES)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family(&ai_queries::AI_QUERIES)
        .family(&cell_refs::CELL_REFS)
        .family(&ai::AI)
        .family(&multibound::MULTIBOUND)
        .family(&scripts::SCRIPTS)
        .family(&scene::SCENE)
        .family(&dispatch::DISPATCH)
        .family(&crt::CRT)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[
            0x0045_c670,
            0x0070_6e20,
            0x00e9_8f20,
            0x00e9_8fa0,
            0x00a7_1080,
            0x00e9_8e20,
            0x0070_5fc0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, u32::MAX]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            for page in [
                0x011d_8000,
                0x011d_e000,
                0x011a_0000,
                0x0118_9000,
                0x0107_8000,
            ] {
                e.map(page, 0x1000);
            }
            let manager = e.mem.alloc(0x170);
            let owner = e.mem.alloc(0xb0);
            let interface = e.mem.alloc(0x48);
            let result = e.mem.alloc(0x28);
            let outputs = e.mem.alloc(12);
            let list = e.mem.alloc(4);
            e.mem.set_u32(list, result);
            e.mem.set_u32(0x011d_8a80, interface);
            e.mem.set_u32(0x011d_eb7c, owner);
            e.register_double(0x0045_c670, |e, _| Ret {
                eax: e.mem.u32(0x011d_eb7c),
                ..Default::default()
            });
            e.mem.set_u32(owner + 0xac, 0x9876);
            e.mem.set_u32(0x011a_0ba0, c.word(2));
            // The camera owner and renderer height have separate differential tests.
            // Their native getters inline reads which the translations dispatch.
            e.mem.set_i32(0x0118_9480, 720);
            e.register_double(0x0070_6e20, |e, _| Ret {
                st0: f64::from(e.mem.i32(0x0118_9480)),
                ..Default::default()
            });
            e.set_global(0x0107_8128, 1.3333333333333333f64);
            e.mem.set_f32(interface + 0x40, 14.75);
            e.mem.set_f32(interface + 0x38, 41.25);
            e.mem
                .set_u32(manager + 4, if mode == 0 { 0 } else { 0x1234 });
            e.mem.set_u32(manager + 0xd8, if mode == 1 { 0 } else { 1 });
            for i in 0..3 {
                e.mem.set_u32(manager + 0xe8 + 4 * i, 0x2000 + i);
            }
            e.mem
                .set_u32(result, if mode == 4 { 0x4321 } else { 0x1234 });
            e.mem.set_f32(result + 0x20, 0.625);
            e.mem.set_f32(result + 0x24, 0.125);
            e.register_double(0x0071_78a0, move |_, _| Ret {
                eax: if mode == 2 { 256 } else { 1 },
                ..Default::default()
            });
            e.register_double(0x0071_7920, |_, _| Ret {
                eax: 1,
                ..Default::default()
            });
            e.register_double(0x0070_5fc0, |e, a| {
                e.mem.set_u32(a[0] + 0x14, a[1]);
                Ret {
                    eax: a[1],
                    ..Default::default()
                }
            });
            e.register_double(0x00e9_8f20, move |e, a| {
                e.mem.set_u32(a[0] + 0x1c, list);
                Ret {
                    eax: a[0],
                    ..Default::default()
                }
            });
            e.register_double(0x00e9_8fa0, |_, _| Default::default());
            e.register_double(0x00a7_1080, |_, _| Default::default());
            e.register_double(0x00e9_8e20, move |e, a| {
                let object = e.mem.u32(a[0] + 0x14);
                let hit = match object {
                    0x1234 => mode != 3,
                    0x2001 => mode != 6,
                    _ => mode == 5,
                };
                Ret {
                    eax: u32::from(hit),
                    ..Default::default()
                }
            });
            vec![
                manager,
                c.word(1) & 1,
                c.word(1) >> 1,
                outputs,
                outputs + 4,
                outputs + 8,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn light_fade_handles_missing_lights_and_clamps_elapsed_time() {
    Diff::new(entry!(0x007f_a810, pipboy::fade_light(Ptr, f32)))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x4000_0000, 0x4100_0000, 0x7f80_1234]),
            Input::Of(&[0, 0x4080_0000]),
            Input::Flag,
        ])
        .family(&engine_typed::draw_f::DRAW_F)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0057_2750])
        .setup(|e, c| {
            for page in [0x011d_b000, 0x011d_e000, 0x0101_2000] {
                e.map(page, 0x1000);
            }
            let manager = e.mem.alloc(0x170);
            let object = e.mem.alloc(0x200);
            let light = e.mem.alloc(4);
            e.mem.set_u32(0x011d_ea3c, 0x1234);
            e.mem.set_u32(0x011d_b30c, c.word(2));
            e.mem.set_f32(manager + 0x164, 1.0);
            e.mem.set_u32(
                manager + 0x168,
                if c.word(3) == 0 {
                    0x8000_0000
                } else {
                    1.0f32.to_bits()
                },
            );
            let mode = c.word(0);
            e.mem.set_u32(light, if mode == 2 { object } else { 0 });
            e.register_double(0x0057_2750, move |_, _| engine_core::Ret {
                eax: if mode == 0 { 0 } else { light },
                ..Default::default()
            });
            vec![manager, c.word(1)]
        })
        .run()
        .assert_same();
}

fn named_nodes(e: &mut engine_core::Engine, mode: u32) -> u32 {
    use engine_core::Ret;
    e.map(0x011d_e000, 0x1000);
    let manager = e.mem.alloc(0x170);
    let root = e.mem.alloc(0x60);
    let table = e.mem.alloc(0xa0);
    let parent = e.mem.alloc(0x60);
    e.mem.set_u32(root, table);
    e.mem.set_u32(root + 0x18, parent);
    e.mem.set_u32(table + 0x9c, 0x4444_1000);
    e.mem.set_u32(table + 0xc, 0x4444_1004);
    for index in 0..9 {
        e.mem.set_f32(root + 0x34 + 4 * index, (index + 1) as f32);
        e.mem.set_f32(
            parent + 0x34 + 4 * index,
            if index % 4 == 0 { 2.0 } else { 0.0 },
        );
    }
    e.register_double(0x0095_0bb0, move |_, _| Ret {
        eax: root,
        ..Default::default()
    });
    e.register_double(0x0043_8170, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret {
            eax: a[0],
            ..Default::default()
        }
    });
    e.register_double(0x0043_81b0, |_, _| Default::default());
    e.register_double(0x4444_1000, move |e, a| {
        let name = e.mem.u32(a[1]);
        let fallback = matches!(
            name,
            0x0107_81e0
                | 0x0107_81bc
                | 0x0107_8198
                | 0x0107_8180
                | 0x0107_8168
                | 0x0107_8150
                | 0x0107_8244
                | 0x0107_822c
                | 0x0107_8218
        );
        let found = mode == 1 || (mode == 2 && fallback) || (mode == 3 && name >= 0x0107_8198);
        Ret {
            eax: if found { root } else { 0 },
            ..Default::default()
        }
    });
    e.register_double(0x4444_1004, move |_, _| Ret {
        eax: root,
        ..Default::default()
    });
    e.register_double(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret {
            eax: a[0],
            ..Default::default()
        }
    });
    manager
}

const NODE_CALLS: &[u32] = &[0x0095_0bb0, 0x0043_8170, 0x0043_81b0, 0x0066_b0d0];

#[test]
fn button_meshes_and_glows_use_independent_fallbacks() {
    Diff::new(entry!(0x007f_9070, pipboy::init_buttons(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .goes_by_address(NODE_CALLS)
        .goes_by_address(&[0x0065_3270, 0x0045_bc00, 0x0097_4d90])
        .setup(|e, c| {
            let manager = named_nodes(e, c.word(0));
            e.register_double(0x0065_3270, |_, a| engine_core::Ret {
                eax: a[1],
                ..Default::default()
            });
            e.register_double(0x0045_bc00, |_, a| engine_core::Ret {
                eax: a[0] + 4,
                ..Default::default()
            });
            e.register_double(0x0097_4d90, |_, _| Default::default());
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn knob_setup_interpolates_tab_stops_and_bakes_parent_rotation() {
    Diff::new(entry!(0x007f_99d0, pipboy::init_knobs(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0x3f80_0001, 0x7f80_1234]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(NODE_CALLS)
        .goes_by_address(&[0x0043_b4a0, 0x0096_11e0, 0x0064_04b0])
        .setup(|e, c| {
            let manager = named_nodes(e, c.word(0));
            for page in [
                0x011d_b000,
                0x0101_d000,
                0x0101_f000,
                0x0106_4000,
                0x0101_3000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_f32(0x011d_b340, -0.75);
            e.mem.set_u32(0x011d_b350, c.word(2));
            e.set_global(0x0101_db80, 4.0f64);
            e.set_global(0x0101_ff40, 2.0f64);
            e.set_global(0x0106_4f50, 1.5f64);
            e.mem.set_f32(0x0101_3974, 100.0);
            if c.word(1) != 0 {
                let player = e.mem.alloc(0xa8);
                let table = e.mem.alloc(0x10);
                e.mem.set_u32(0x011d_ea3c, player);
                e.mem.set_u32(player + 0xa4, table);
                e.mem.set_u32(table + 0xc, 0x4444_1008);
                e.register_double(0x4444_1008, |_, _| engine_core::Ret {
                    st0: 23.0,
                    ..Default::default()
                });
            }
            e.register_double(0x0043_b4a0, |_, a| engine_core::Ret {
                eax: a[0],
                ..Default::default()
            });
            e.register_double(0x0096_11e0, |e, a| engine_core::Ret {
                eax: e.mem.u32(a[0] + 0x18),
                ..Default::default()
            });
            e.register_double(0x0064_04b0, |_, _| Default::default());
            vec![manager]
        })
        .run()
        .assert_same();
}

const LIGHT_CALLS: &[u32] = &[
    0x0043_8170,
    0x0043_81b0,
    0x0045_0f90,
    0x0045_3470,
    0x0043_b4a0,
    0x00a5_9d30,
    0x0068_c9f0,
    0x00ba_8ab0,
    0x00a5_a040,
    0x0057_2750,
];

fn light_fixture(e: &mut engine_core::Engine, mode: u32) -> u32 {
    use engine_core::Ret;
    let manager = e.mem.alloc(0x170);
    let node = e.mem.alloc(0x40);
    let table = e.mem.alloc(0xa0);
    e.mem.set_u32(node, table);
    if mode != 0 {
        e.mem.set_u32(manager + 0xd8, node);
        e.mem.set_u32(manager + 0xdc, node);
    }
    for (slot, address) in [(0x9c, 0x5555_1000), (0xc, 0x5555_1004), (0x18, 0x5555_1008)] {
        e.mem.set_u32(table + slot, address);
    }
    e.register_double(0x0043_8170, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret {
            eax: a[0],
            ..Default::default()
        }
    });
    e.register_double(0x0043_81b0, |_, _| Default::default());
    e.register_double(0x5555_1000, move |e, a| {
        let name = e.mem.u32(a[1]);
        let found = mode > 1 && (mode != 2 || name == 0x0107_826c);
        Ret {
            eax: if found { node } else { 0 },
            ..Default::default()
        }
    });
    for address in [0x5555_1004, 0x5555_1008, 0x0043_b4a0] {
        e.register_double(address, move |_, _| Ret {
            eax: node,
            ..Default::default()
        });
    }
    e.register_double(0x0045_3470, move |_, _| Ret {
        eax: u32::from(mode != 4),
        ..Default::default()
    });
    e.register_double(0x00a5_9d30, move |_, a| Ret {
        eax: if mode == 3 && a[1] == 2 { 0 } else { node },
        ..Default::default()
    });
    for address in [
        0x0045_0f90,
        0x0068_c9f0,
        0x00ba_8ab0,
        0x00a5_a040,
        0x0057_2750,
    ] {
        e.register_double(address, |_, _| Default::default());
    }
    manager
}

#[test]
fn light_visibility_preserves_missing_nodes_state_bytes_and_shader_fallback() {
    Diff::new(entry!(0x007f_a310, pipboy::show_light(Ptr, u8, u8, u8)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(LIGHT_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
            Input::Of(&[0, 1, 0xfe]),
            Input::Flag,
        ])
        .setup(|e, c| vec![light_fixture(e, c.word(0)), c.word(1), c.word(2), c.word(3)])
        .run()
        .assert_same();
}

#[test]
fn light_updates_stop_at_endpoint_and_hide_after_fade_out() {
    Diff::new(entry!(0x007f_a540, pipboy::update_light(Ptr, f32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(LIGHT_CALLS)
        .inputs(&[
            Input::Of(&[1, 2, 3, 4]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x4000_0000, 0x4080_0000, 0x7f80_1234]),
        ])
        .setup(|e, c| {
            for page in [0x011d_e000, 0x011d_b000, 0x0101_2000] {
                e.map(page, 0x1000);
            }
            let manager = light_fixture(e, c.word(0));
            e.mem.set_u8(manager + 0x162, c.word(1) as u8);
            e.mem
                .set_f32(manager + 0x168, if c.word(2) == 0 { 0.0 } else { 1.0 });
            e.mem.set_f32(0x011d_b2c0, 4.0);
            e.mem.set_f32(0x011d_b30c, 2.0);
            vec![manager, c.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn menu_light_tries_both_names_and_applies_system_color() {
    use engine_typed::{ai, dispatch, extra_data, forms, game_update, interface, pathing};
    Diff::new(entry!(0x007f_9840, pipboy::init_light(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0x4080_0000, 0x7f80_1234]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&extra_data::EXTRA_DATA)
        .family(&game_update::GAME_UPDATE)
        .family(&forms::FORMS)
        .family(&pathing::PATHING)
        .family(&ai::AI)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[0x0071_8b60, 0x0071_9060, 0x007f_c400])
        .setup(|e, c| {
            e.map(0x011d_b000, 0x1000);
            e.mem.set_u32(0x011d_b518, c.word(2));
            let manager = e.mem.alloc(0x170);
            let light = e.mem.alloc(0x180);
            let mode = c.word(0);
            e.register_double(0x007f_c400, move |e, a| {
                let found = mode == 1 || (mode == 2 && a[1] == 0x0107_8204);
                if found {
                    e.mem.set_u32(a[0] + 0x1c, light);
                }
                engine_core::Ret {
                    eax: u32::from(found),
                    ..Default::default()
                }
            });
            let has_color = c.word(1) != 0;
            e.register_double(0x0071_8b60, |_, _| engine_core::Ret {
                eax: 0x1234,
                ..Default::default()
            });
            e.register_double(0x0071_9060, move |e, a| {
                if has_color {
                    e.mem.set_f32(a[2], 0.25);
                    e.mem.set_f32(a[2] + 4, 0.5);
                    e.mem.set_u32(a[2] + 8, 0x7f80_0011);
                }
                engine_core::Ret {
                    eax: u32::from(has_color),
                    ..Default::default()
                }
            });
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_checks_availability_and_binds_both_player_screens() {
    use engine_core::Ret;
    use engine_typed::{
        ai, ai_queries, cell_refs, dispatch, extra_data, game_update, interface, magic, scene,
    };
    const CALLEES: &[u32] = &[
        0x0095_0bb0,
        0x0043_8170,
        0x0043_81b0,
        0x0065_3270,
        0x0070_5fc0,
        0x0045_bc00,
        0x0066_b0d0,
        0x004d_c540,
        0x007f_c2d0,
        0x007f_9010,
        0x007f_9070,
        0x007f_99d0,
        0x007f_9840,
        0x00a5_9c60,
        0x00a5_a040,
        0x0071_8b60,
        0x0071_9060,
        0x007f_a310,
    ];
    Diff::new(entry!(0x007f_8ba0, pipboy::initialize(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&game_update::GAME_UPDATE)
        .family(&ai_queries::AI_QUERIES)
        .family(&extra_data::EXTRA_DATA)
        .family(&magic::MAGIC)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&dispatch::DISPATCH)
        .family_with_doubles(&scene::SCENE)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(CALLEES)
        .goes_by_address(&[0x007f_c150])
        .setup(|e, c| {
            let mode = c.word(0);
            let manager = named_nodes(e, 1);
            e.map(0x011d_8000, 0x1000);
            e.map(0x011d_b000, 0x1000);
            e.mem.set_u32(0x011d_8a80, manager);
            e.mem.set_u8(0x011d_b2d0, u8::from(mode != 0));
            e.mem.set_u8(manager + 0x28, u8::from(mode == 1));
            e.mem
                .set_u32(0x011d_ea3c, if mode == 2 { 0 } else { 0x1234 });
            e.mem.set_u32(0x011d_b2e0, 0x7f80_1234);
            e.mem.set_f32(0x011d_b32c, 0.875);
            e.mem.set_f32(0x011d_b278, 1.375);
            let color = c.word(1) != 0;
            e.register_double(0x0065_3270, move |_, a| {
                let present = match mode {
                    3 => false,
                    4 => a[0] == 0x011f_4acc,
                    5 => a[0] == 0x011f_4428,
                    _ => true,
                };
                Ret {
                    eax: if present { a[1] } else { 0 },
                    ..Default::default()
                }
            });
            e.register_double(0x0045_bc00, move |_, a| Ret {
                eax: if mode == 6 { 0 } else { a[0] },
                ..Default::default()
            });
            for addr in [
                0x007f_c150,
                0x0070_5fc0,
                0x004d_c540,
                0x007f_c2d0,
                0x007f_9010,
                0x007f_9070,
                0x007f_99d0,
                0x007f_9840,
                0x00a5_9c60,
                0x00a5_a040,
                0x0071_8b60,
                0x007f_a310,
            ] {
                e.register_double(addr, |_, _| Default::default());
            }
            e.register_double(0x0071_9060, move |e, a| {
                if color {
                    e.mem.set_f32(a[2], 0.5);
                }
                Ret {
                    eax: u32::from(color),
                    ..Default::default()
                }
            });
            vec![manager]
        })
        .run()
        .assert_same();
}
