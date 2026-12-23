use super::*;
use engine_typed::scripts::{streams, SCRIPTS};

#[test]
fn queries_from_005b5b90() {
    Diff::new(entry!(0x005b_5b90, streams::script_toggle_combat_stats_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0070_3c00, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_5cc0, streams::script_show_who_detects_player() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x008d_0600, &[Sample(0)]),
                Answer(0x0070_3c00, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_5cf0, streams::script_print_ai_lists() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x008d_0600, &[Sample(0)]),
                Answer(0x0070_3c00, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_5db0, streams::script_freeze_renderer_accumulation() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0070_3c00, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_5e20, streams::script_output_mem_contexts() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0070_3c00, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_5a00, streams::print_console_callback(u32)))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0046_4f30, &[Sample(1)]),
                Answer(0x0070_3c00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_005b5bb0() {
    Diff::new(entry!(0x005b_5bb0, streams::script_player_spell_book() -> bool))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_3f2c), Sample(0)),
                    Answer(0x0087_eaa0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(17)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Region(3, 0x1c),
                    Set32(Global(0x011c_3f2c), Sample(0)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(1, 4), Bits(0x3431_0000)),
                    Answer(0x0087_eaa0, &[At(1)]),
                    Answer(0x005a_e380, &[Bits(1), Zero]),
                    SlotAt(Member(3, 0x18), 128, 0x18, &[Bits(1), Zero, Zero]),
                    Answer(0x0070_3c00, &[Sample(17)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Region(3, 0x1c),
                    Region(9, 8),
                    Set32(Global(0x011c_3f2c), Sample(0)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(1, 4), At(9)),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(9, 4), Zero),
                    Answer(0x0087_eaa0, &[At(1)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(0x8000_0000)]),
                    SlotAt(Member(3, 0x18), 128, 0x18, &[Bits(1), Zero, Zero]),
                    Answer(0x0070_3c00, &[Sample(17)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Region(3, 0x1c),
                    Region(9, 8),
                    Region(11, 0x1c),
                    Region(7, 4),
                    Set32(Global(0x011c_3f2c), Sample(0)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Global(0x011d_ea3c), At(7)),
                    Set32(Member(1, 4), At(9)),
                    Set32(Member(9, 0), At(11)),
                    Set32(Member(9, 4), Zero),
                    Answer(0x0087_eaa0, &[At(1)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(0x8000_0000)]),
                    SlotAt(Member(3, 0x18), 128, 0x18, &[Bits(1), Zero, Zero]),
                    SlotAt(Member(11, 0x18), 129, 0x18, &[Zero]),
                    Slot(7, 0x3e0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(17)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Region(3, 0x1c),
                    Region(9, 8),
                    Region(11, 0x1c),
                    Region(7, 4),
                    Set32(Global(0x011c_3f2c), Sample(0)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Global(0x011d_ea3c), At(7)),
                    Set32(Member(1, 4), At(9)),
                    Set32(Member(9, 0), At(11)),
                    Set32(Member(9, 4), Zero),
                    Answer(0x0087_eaa0, &[At(1)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(0x8000_0000)]),
                    SlotAt(Member(3, 0x18), 128, 0x18, &[Bits(1), Zero, Zero]),
                    SlotAt(Member(11, 0x18), 129, 0x18, &[Zero]),
                    Slot(7, 0x3e0, &[Bits(0x40)]),
                    Answer(0x0070_3c00, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_0740,
        streams::script_set_pos_base(Ptr, u8, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2)])],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Bits(1)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x58), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Bits(1)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x59), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Bits(1)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x5a), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Bits(1)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x5a), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x5a), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(0x2000)]),
                Answer(0x0093_06d0, &[Zero]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x5a), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(0x2000)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Zero]),
                Answer(0x0056_20e0, &[Sample(11)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x5a), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x1f4, &[At(3)]),
                Answer(0x0057_5830, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(0x2000)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x005c_0860, &[Zero]),
                Answer(0x0056_20e0, &[Sample(11)]),
                Slot(0, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0044_0460, &[Sample(13)]),
                Answer(0x00c6_bd00, &[Sample(14)]),
                Answer(0x0043_d410, &[Sample(15)]),
                Answer(0x00a5_9c60, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005b5dd0() {
    Diff::new(entry!(0x005b_5dd0, streams::script_toggle_occlusion() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_9181), Zero),
                    Answer(0x0070_3c00, &[Sample(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_9181), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_6f10, streams::script_toggle_verbose_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005b_6f70, &[Sample(0), Bits(1)]),
                    Answer(0x005b_6f60, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005b_6f70, &[Sample(0), Zero]),
                    Answer(0x005b_6f60, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_6f80, streams::script_toggle_god_mode_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x0095_26b0, &[Sample(0), Zero, Zero]),
                    Answer(0x0095_26a0, &[Sample(1)]),
                    Answer(0x0095_26f0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(7)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0095_26b0, &[Sample(0), Bits(1), Zero]),
                    Answer(0x0095_26a0, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(7)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0095_26b0, &[Sample(0), Zero, Zero]),
                    Answer(0x0095_26a0, &[Sample(1)]),
                    Answer(0x0095_26f0, &[Bits(1)]),
                    Answer(0x0095_26e0, &[Sample(4)]),
                    Answer(0x0070_3c00, &[Sample(5), Sample(7)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0095_26b0, &[Sample(0), Zero, Bits(1)]),
                    Answer(0x0095_26a0, &[Sample(1)]),
                    Answer(0x0095_26f0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_7000, streams::script_toggle_demigod_mode_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x0095_26f0, &[Sample(0), Bits(1)]),
                    Answer(0x0095_26e0, &[Sample(1)]),
                    Answer(0x0095_26a0, &[Sample(2)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0095_26f0, &[Sample(0), Zero]),
                    Answer(0x0095_26e0, &[Sample(1)]),
                    Answer(0x0095_26a0, &[Sample(2)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_7070, streams::script_toggle_scripts_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005a_c740, &[Sample(0), Bits(1)]),
                    Answer(0x005a_c730, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005a_c740, &[Sample(0), Zero]),
                    Answer(0x005a_c730, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_70c0, streams::script_toggle_grass_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x0054_f4c0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(10, 0xc),
                    Set8(Global(0x0118_c000), Sample(3)),
                    Set32(Global(0x011f_426c), Sample(7)),
                    Set32(Global(0x011f_4270), Sample(8)),
                    Set32(Global(0x011f_4274), Sample(9)),
                    Answer(0x0054_f4c0, &[Bits(2)]),
                    Answer(0x0045_6610, &[Bits(1)]),
                    Answer(0x0045_0f90, &[Sample(2)]),
                    Answer(0x0045_c670, &[Sample(5)]),
                    Answer(0x0066_29f0, &[Bits(1)]),
                    Answer(0x0045_bb80, &[At(10)]),
                    Answer(0x0057_d0a0, &[Sample(14)]),
                    Answer(0x0070_3c00, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x0118_c000), Sample(3)),
                    Answer(0x0054_f4c0, &[Bits(2)]),
                    Answer(0x0045_6610, &[Zero]),
                    Answer(0x0045_0f90, &[Sample(2)]),
                    Answer(0x00b6_2a20, &[Sample(4)]),
                    Answer(0x0070_3c00, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x0118_c000), Sample(3)),
                    Answer(0x0054_f4c0, &[Bits(2)]),
                    Answer(0x0045_6610, &[Bits(0x80)]),
                    Answer(0x0045_0f90, &[Sample(2)]),
                    Answer(0x0045_c670, &[Sample(5)]),
                    Answer(0x0066_29f0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(15)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_7250, streams::render_test_cell_from_navmesh() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Bits(1), Sample(3)]),
                    Answer(0x0055_7dd0, &[Sample(4)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_72a0, streams::render_test_cell_from_player() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Bits(1), Sample(3)]),
                    Answer(0x0055_7dd0, &[Sample(4)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_7420, streams::script_toggle_emotions_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005b_7470, &[Sample(0), Bits(1)]),
                    Answer(0x005b_7480, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005b_7470, &[Sample(0), Zero]),
                    Answer(0x005b_7480, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_8fc0, streams::set_base_map_texture(Ptr, u32)))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0096_ae90, &[Sample(6)]),
                    Answer(0x004d_c540, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x004d_c540, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x00a6_9dd0, &[Sample(5)]),
                    Answer(0x0096_ae90, &[Sample(6)]),
                    Answer(0x004d_c540, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9100, streams::script_toggle_conversation_stats_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005b_9160, &[Sample(0), Bits(1)]),
                    Answer(0x005b_9150, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005b_9160, &[Sample(0), Zero]),
                    Answer(0x005b_9150, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9170, streams::script_toggle_full_help() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x0070_3100, &[Sample(0)]),
                    Answer(0x0070_3150, &[Bits(1)]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0070_3100, &[Sample(0)]),
                    Answer(0x0070_3150, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_91b0, streams::script_toggle_magic_stats_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005b_9210, &[Sample(0), Bits(1)]),
                    Answer(0x005b_9200, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005b_9210, &[Sample(0), Zero]),
                    Answer(0x005b_9200, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9370, streams::script_toggle_borders_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae44), Zero),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0045_6cb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae44), Zero),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005f_36f0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae44), Zero),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0045_6cb0, &[Sample(3)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae44), Bits(1)),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0045_6cb0, &[Sample(3)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9400, streams::script_toggle_projectile_debug_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_9470, &[Sample(0)]),
                    Answer(
                        0x0070_3c00,
                        &[Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)],
                    ),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005b_9470, &[Sample(0)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9490, streams::script_toggle_menus_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x0118_c6f0), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3810, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x0118_c6f0), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0070_3810, &[Sample(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x0118_c6f0), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3810, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005b9540() {
    Diff::new(entry!(0x005b_9540, streams::script_toggle_sky_function() -> bool))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(1)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005f_36f0, &[Bits(1), Sample(6)]),
                    Answer(0x0045_4b10, &[Bits(1)]),
                    Answer(0x0063_a3f0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae45), Bits(1)),
                    Set32(Global(0x011d_ea10), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(0x81)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0063_a3f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(1)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0063_a3f0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(1)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005f_36f0, &[Bits(0x8000_0000), Sample(6)]),
                    Answer(0x0045_4b10, &[Zero]),
                    Answer(0x0063_a3f0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(1)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005f_36f0, &[Bits(0x8000_0000), Sample(6)]),
                    Answer(0x0045_4b10, &[Zero]),
                    Answer(0x0063_a3f0, &[Sample(9)]),
                    Answer(0x0070_3c00, &[Sample(11)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Set8(Global(0x011c_ae45), Bits(0x80)),
                    Set32(Global(0x011d_ea10), At(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0063_a3f0, &[Sample(3)]),
                    Answer(0x0070_3c00, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9720, streams::script_toggle_leaves_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_9790, &[Sample(0), Zero]),
                    Answer(0x005b_97d0, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005b_9790, &[Sample(0)]),
                    Answer(0x005b_97d0, &[Sample(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_9790, &[Sample(0), Bits(1)]),
                    Answer(0x005b_97d0, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_97f0, streams::script_toggle_wireframe_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae46), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0045_c670, &[Sample(1)]),
                    Answer(0x0045_0b80, &[Sample(2)]),
                    Answer(0x005b_9870, &[Sample(3)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae46), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0045_c670, &[Sample(1)]),
                    Answer(0x0045_0b80, &[Sample(2)]),
                    Answer(0x005b_9870, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_ae46), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0045_c670, &[Sample(1)]),
                    Answer(0x0045_0b80, &[Sample(2)]),
                    Answer(0x005b_9870, &[Sample(3)]),
                    Answer(0x0070_3c00, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9ea0, streams::script_set_target_dof() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set8(ThreadLocal(0x268), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a560, streams::script_toggle_ragdoll_anim() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0055_24d0, &[Sample(0), Zero]),
                    Answer(0x0045_6c90, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0055_24d0, &[Sample(0)]),
                    Answer(0x0045_6c90, &[Sample(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0055_24d0, &[Sample(0), Bits(1)]),
                    Answer(0x0045_6c90, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a6d0, streams::script_toggle_lite_brite_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_a740, &[Sample(0), Zero]),
                    Answer(0x005b_a750, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005b_a740, &[Sample(0)]),
                    Answer(0x005b_a750, &[Sample(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_a740, &[Sample(0), Bits(1)]),
                    Answer(0x005b_a750, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a760, streams::script_toggle_debug_text_function() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3000, &[Sample(0)]),
                    Answer(0x0070_2fc0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0070_3000, &[Sample(0)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3000, &[Sample(0)]),
                    Answer(0x0070_2fc0, &[Bits(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_bda0, streams::script_toggle_ai_detection() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1221), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1221), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1221), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c0d0, streams::script_toggle_combat_ai() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_c130, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x005b_c130, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x005b_c130, &[Bits(1)]),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c3b0, streams::script_toggle_high_process() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1228), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1228), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1228), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                    Answer(0x0097_1ba0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c430, streams::script_toggle_low_process() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1229), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1229), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_1229), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c4a0, streams::script_toggle_middle_low_process() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122b), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122b), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122b), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c510, streams::script_toggle_middle_high_process() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122a), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122a), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122a), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c580, streams::script_toggle_ai_schedules() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122c), Zero),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122c), Zero),
                    Set8(ThreadLocal(0x268), Zero),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_122c), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_3c00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_40d0, streams::script_show_1st_person_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2), Sample(7), Sample(9)]),
                    Answer(0x0045_6610, &[Zero, Zero]),
                    Answer(0x0045_0f90, &[Sample(10)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x004e_af60, &[Zero]),
                    Answer(0x005c_4210, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2)]),
                    Answer(0x0045_6610, &[Bits(1)]),
                    Answer(0x005c_4210, &[Sample(4)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2)]),
                    Answer(0x0045_6610, &[Bits(1)]),
                    Answer(0x005c_4210, &[Sample(4)]),
                    Answer(0x0070_3c00, &[Sample(6)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2), Sample(7), Sample(12)]),
                    Answer(0x0045_6610, &[Zero, Bits(1)]),
                    Answer(0x0045_0f90, &[Sample(13)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2), Sample(7), Sample(9)]),
                    Answer(0x0045_6610, &[Zero, Zero]),
                    Answer(0x0045_0f90, &[Sample(10)]),
                    Answer(0x0070_3c00, &[Sample(11)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x004e_af60, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(2), Sample(7), Sample(12)]),
                    Answer(0x0045_6610, &[Zero, Bits(1)]),
                    Answer(0x0045_0f90, &[Sample(13)]),
                    Answer(0x0070_3c00, &[Sample(14)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x004e_af60, &[Zero]),
                    Answer(0x005c_4210, &[Sample(15)]),
                    Answer(0x0070_3c00, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_57f0, streams::script_toggle_trees() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x0054_ee20, &[Sample(0), Bits(1)]),
                    Answer(0x0054_ee60, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0054_ee20, &[Sample(0), Zero]),
                    Answer(0x0054_ee60, &[Sample(1)]),
                    Answer(0x0070_3c00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005d8660() {
    Diff::new(entry!(0x005d_8660, streams::script_toggle_vats_light() -> bool))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x005d_8710, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x005d_8710, &[Bits(1), Sample(1), Sample(12)]),
                    Answer(0x004e_6540, &[Sample(2), Sample(13)]),
                    Answer(0x0045_6610, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(11)]),
                    Answer(0x0045_0f90, &[Sample(14)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x005d_8710, &[Bits(1), Sample(1), Sample(5), Sample(8)]),
                    Answer(0x004e_6540, &[Sample(2), Sample(6)]),
                    Answer(0x0045_6610, &[Bits(1)]),
                    Answer(0x0070_3c00, &[Sample(4)]),
                    Answer(0x0045_0f90, &[Sample(7)]),
                    Answer(0x0045_0b80, &[Sample(9)]),
                    Answer(0x00b5_d270, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}
