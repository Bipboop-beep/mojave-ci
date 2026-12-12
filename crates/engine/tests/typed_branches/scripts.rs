use super::*;
use engine_typed::scripts::{methods, SCRIPTS};

#[test]
fn writes_from_005b5da0() {
    Diff::new(entry!(0x005b_5da0, methods::tesscriptfunctions_initialize_globals_flag_0011f9fc0() -> bool)).family(&SCRIPTS).with_paths(&[&[Arguments(&[]), Set8(Global(0x011f_9fc0),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x005b_9240, methods::tes_initialize_globals() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set8(Global(0x0126_80fc), Zero),
                Set32(Global(0x011d_ea10), Sample(1)),
                Answer(0x0045_6a60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_9470,
        methods::tesscriptfunctions_initialize_globals_projectile_debug_flag()
    ))
    .family(&SCRIPTS)
    .with_paths(&[&[Arguments(&[]), Set8(Global(0x011f_20a4), Zero)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_97d0,
        methods::tesscriptfunctions_update_offset(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Zero]),
            Region(1, 0x1a),
            Set8(Member(1, 0x19), Zero),
            Answer(0x0066_4840, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_9870,
        methods::tesscriptfunctions_set_offset(Ptr)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x132),
            Set8(Member(0, 0x131), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_9f80,
        methods::tesscriptfunctions_initialize_offset(Ptr, f32)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x5c),
            Set8(Member(0, 5), Zero),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a110,
        methods::tesscriptfunctions_update_global_value_address(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Zero]),
            Region(1, 1),
            Set8(Member(1, 0), Zero),
            Answer(0x0040_8d60, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a2f0,
        methods::tesscriptfunctions_update_global_value_address_2(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Zero]),
            Region(1, 1),
            Set8(Member(1, 0), Zero),
            Answer(0x0040_8d60, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a4d0,
        methods::tesscriptfunctions_update_global_value_address_3(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Zero]),
            Region(1, 1),
            Set8(Member(1, 0), Zero),
            Answer(0x0040_8d60, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a6b0,
        methods::tesscriptfunctions_initialize_globals_flag()
    ))
    .family(&SCRIPTS)
    .with_paths(&[&[Arguments(&[]), Set8(Global(0x011f_9fc2), Zero)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_bc30, methods::tesscriptfunctions_initialize_globals_flag_2() -> bool))
        .family(&SCRIPTS)
        .with_paths(&[&[Arguments(&[]), Set8(Global(0x011a_d884), Zero)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_c130, methods::tesscriptfunctions_initialize_globals_combat_ai_flag() -> bool)).family(&SCRIPTS).with_paths(&[&[Arguments(&[]), Set8(Global(0x011a_4880),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x005b_f860, methods::tesscriptfunctions_initialize_globals() -> bool))
        .family(&SCRIPTS)
        .with_paths(&[&[Arguments(&[]), Set8(Global(0x0118_c000), Zero)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_f9a0,
        methods::tesscriptfunctions_initialize_step(Ptr, f32, f32)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0, 0x34)]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_df20,
        methods::tesscriptfunctions_set_offset_5(Ptr, i32)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x6e0)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005b9b00() {
    Diff::new(entry!(0x005b_9b00, methods::tesscriptfunctions_test_limit() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x004d_c0a0, &[Bits(1)]),
                    Answer(0x004d_c060, &[Sample(1)]),
                ],
                &[Arguments(&[]), Answer(0x004d_c0a0, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_a130,
        methods::tesscriptfunctions_set_offset_2(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x221),
                Set8(Member(0, 0x21f), Bits(1)),
                Set8(Member(0, 0x220), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x221),
                Set8(Member(0, 0x21f), Zero),
                Set8(Member(0, 0x220), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a310,
        methods::tesscriptfunctions_set_offset_3(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x21e),
                Set8(Member(0, 0x21c), Bits(1)),
                Set8(Member(0, 0x21d), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x21e),
                Set8(Member(0, 0x21c), Zero),
                Set8(Member(0, 0x21d), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_a4f0,
        methods::tesscriptfunctions_set_offset_4(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xb2),
                Set8(Member(0, 0xb0), Bits(1)),
                Set8(Member(0, 0xb1), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xb2),
                Set8(Member(0, 0xb0), Zero),
                Set8(Member(0, 0xb1), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_a8d0, methods::tesscriptfunctions_read_global() -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_b800), Zero),
                    Answer(0x0080_2a90, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_b800), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_bd60,
        methods::tesscriptfunctions_clear_offset(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x1c)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x1c)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_d3c0, methods::script_toggle_pathing_info_function() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011d_73cc), Zero),
                    Answer(0x0070_2fc0, &[Sample(1)]),
                    Answer(0x0070_3000, &[Sample(2)]),
                    Answer(0x005b_a8d0, &[Sample(3)]),
                    Answer(0x0080_29c0, &[Sample(4)]),
                ],
                &[Arguments(&[]), Set8(Global(0x011d_73cc), Bits(0x40))],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011d_73cc), Zero),
                    Answer(0x0070_2fc0, &[Bits(1)]),
                    Answer(0x005b_a8d0, &[Sample(3)]),
                    Answer(0x0080_29c0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_d580, methods::tesscriptfunctions_get_offset(Ptr) -> f32))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(1, 4),
                    Set32(Member(0, 0x38), At(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_f770,
        methods::tesscriptfunctions_clear_render_flags(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1)]), Set32(Global(0x011f_91d8), Sample(1))],
            &[Arguments(&[Zero]), Set32(Global(0x011f_91d8), Sample(1))],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_f7b0, methods::tesscriptfunctions_read_global_2() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x004d_c060, &[Zero])],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_91d8), Sample(1)),
                    Answer(0x004d_c060, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_5560, methods::tesscriptfunctions_read_global_3() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set32(Global(0x011d_e134), Sample(2)),
                    Answer(0x0040_8d60, &[At(0)]),
                    Answer(0x0085_1d30, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_5590, methods::tesscriptfunctions_read_global_4() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set32(Global(0x011d_e134), Sample(2)),
                    Answer(0x0040_8d60, &[At(0)]),
                    Answer(0x0040_1290, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x40)),
                    Set32(Global(0x011d_e134), Sample(2)),
                    Answer(0x0040_8d60, &[At(0)]),
                    Answer(0x0040_1290, &[Bits(1)]),
                    Answer(0x0085_1d50, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_e9f0, methods::tesscriptfunctions_read_global_5() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x0087_f9f0, &[Sample(1)]),
                    Answer(0x0041_81e0, &[Sample(2)]),
                    Answer(0x0047_dfe0, &[Sample(3)]),
                    Answer(0x0070_6270, &[Sample(4)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ee30, methods::tesscriptfunctions_read_global_6() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x0070_5870, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ee50, methods::tesscriptfunctions_read_global_7() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x0070_5870, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_f640, methods::tesscriptfunctions_create() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x007e_7b60, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005cf660() {
    Diff::new(entry!(0x005c_f660, methods::tesscriptfunctions_create_2() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x007e_6990, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_fcb0,
        methods::hud_main_menu_set_hud_main_menu(u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Region(1, 0x206),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(1, 0x205), Zero),
            ],
            &[Arguments(&[Zero]), Set32(Global(0x011d_96c0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_14d0,
        methods::tesscriptfunctions_clear_player_flags_66d(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x66e),
                Set8(Member(0, 0x66d), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x66e),
                Set8(Member(0, 0x66d), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_1530,
        methods::tesscriptfunctions_clear_player_flags_66d_2(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x66e),
                Set8(Member(0, 0x66d), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x66e),
                Set8(Member(0, 0x66d), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_9fb0, methods::tesscriptfunctions_get_offset_4(Ptr, u32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[Arguments(&[Sample(0), Bits(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_ac10,
        methods::tesscriptfunctions_set_offset_6(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1f),
                Set8(Member(0, 0x1e), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1f),
                Set8(Member(0, 0x1e), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_be10, methods::tesscriptfunctions_initialize_globals_counter() -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011b_0808), Bits(0xffff))],
                &[Arguments(&[]), Set32(Global(0x011b_0808), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_e0a0,
        methods::tesscriptfunctions_clear_offset_2(Ptr, u32, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0xcc)],
            &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0xcc)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e380,
        methods::tesscriptfunctions_set_object_pointer(Ptr)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x255),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(1, 0x254), Zero),
            ],
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_96c0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_efe0,
        methods::tesscriptfunctions_clear(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Answer(0x005f_5800, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x74),
                Answer(0x005f_5800, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_005ba2d0() {
    Diff::new(entry!(0x005b_a2d0, methods::tesscriptfunctions_query_global_value_address() -> u8))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Answer(0x0040_8d60, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005b_a4b0, methods::tesscriptfunctions_query_global_value_address_2() -> u8),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 1),
            Set8(Member(0, 0), Zero),
            Answer(0x0040_8d60, &[At(0)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_f820, methods::tesscriptfunctions_get_step(Ptr) -> u32))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x12c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_f880, methods::tesscriptfunctions_test_in_order() -> bool))
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x005b_f8b0, &[Sample(0)]),
                Answer(0x005b_f8c0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_3bd0, methods::tesscriptfunctions_query_quest_flags_address(Ptr) -> u8),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(1, 2),
            Set8(Member(1, 1), Zero),
            Answer(0x005a_8080, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_53f0, methods::tesscriptfunctions_query_store_byte(Ptr, u32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x54),
                Answer(0x0062_2570, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_5120, methods::tesscriptfunctions_get_offset_2(u32) -> u32))
        .family(&SCRIPTS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_8710, methods::tesscriptfunctions_get_offset_3(u32) -> u32))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x38)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_be40, methods::tesscriptfunctions_get_offset_5(Ptr, u32) -> bool))
        .family(&SCRIPTS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_05b0, methods::tesscriptfunctions_query_block_base(Ptr, u32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_8b50, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_0600,
        methods::tesscriptfunctions_invoke_release_block(Ptr)
    ))
    .family(&SCRIPTS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x005e_0b60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_0aa0, methods::tesscriptfunctions_query_block_pool(u32, u32) -> u32))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c8_5750, &[Sample(2)]),
                Answer(0x005e_0ad0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_005d8a90() {
    Diff::new(entry!(
        0x005d_8a90,
        methods::tesscriptfunctions_invoke_extra_data_list(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x6c),
                Set32(Member(1, 0x68), Zero),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_0140, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_0140, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x6c),
                Region(3, 4),
                Set32(Member(1, 0x68), At(3)),
                Slot(1, 0x100, &[Bits(0x20)]),
                Slot(3, 0x310, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_0140, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
