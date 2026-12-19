use super::*;
use engine_typed::interface::{operations, INTERFACE};

#[test]
fn queries_from_007000b0() {
    Diff::new(entry!(0x0070_00b0, operations::animatingtext_test(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0070_00f0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_00d0, operations::animatingtext_test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0070_00f0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_8930,
        operations::interfacemanager_invoke_object(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_ea3c), Sample(2)),
            Answer(0x0071_8960, &[Sample(3)]),
            Answer(0x0095_f530, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_9740,
        operations::interfacemanager_invoke_set_renderer_flag(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_ea0c), Sample(5)),
            Answer(0x004d_e2d0, &[Sample(2)]),
            Answer(0x004b_7210, &[Sample(3)]),
            Answer(0x0071_9630, &[Sample(4)]),
            Answer(0x0087_7720, &[Sample(6)]),
            Answer(0x0054_07b0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_4930,
        operations::chargenmenu_invoke_argument_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0075_4a00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_97f0,
        operations::animating_text_manager_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0075_9850, &[Sample(1)]),
            Answer(0x004a_1a30, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_9f20, operations::animating_text_reset_buffer(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_8390, &[Sample(2)]),
                Answer(0x006f_fda0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_a5e0,
        operations::list_box_terminal_menu_item_sort(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0083_fd60, &[Sample(2)]),
            Answer(0x0075_aa50, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_4900, operations::list_box_int_sort(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0083_fd60, &[Sample(2)]),
                Answer(0x0076_4930, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_5810, operations::hackingmenu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0076_b2a0, &[Sample(1)]),
                Answer(0x0046_ffb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_b200, operations::hackingmenu_grid_row(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 8),
                Answer(0x0076_8920, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_6550,
        operations::levelupmenu_for_each(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_9fdc), Sample(2)),
            Answer(0x0078_66e0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_71c0,
        operations::list_box_bgs_perk_sort(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0083_fd60, &[Sample(2)]),
            Answer(0x0078_7aa0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_7760,
        operations::levelupmenu_invoke(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0078_7c40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_7780,
        operations::levelupmenu_invoke_argument_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0078_7c40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_7c20, operations::levelupmenu_test(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0078_7c40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_0078a230() {
    Diff::new(entry!(
        0x0078_a230,
        operations::loadingmenu_invoke_tile_show_frame(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x58),
            Set32(Global(0x0101_2054), Sample(2)),
            Answer(0x00a2_0ed0, &[Sample(3)]),
        ]],
        true,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_bb40,
        operations::loadingmenu_invoke_p_current_load_screen(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1e0),
            Answer(0x0078_bb60, &[Sample(2)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_d1f0, operations::loadingmenu_test_redraw_lock() -> bool))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0078_d200, &[Sample(0)])]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0079_15e0, operations::lovetestermenu_create()))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0079_15f0, &[Sample(0)])]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_af80, operations::messagemenu_query_c_string_length(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0044_a670, &[Sample(4)]), Answer(0x007a_b0a0, &[Sample(5)])]], false).goes_by_address(&[0x00a6_d2d0]).run().assert_same();
    Diff::new(
        entry!(0x007b_3b80, operations::racesexmenu_query_list_item_template(Ptr, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x007b_4650, &[Sample(3)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_5fb0, operations::special_book_menu_create()))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x007c_5fc0, &[Sample(0)])]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_7a80, operations::startmenu_test(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_9000, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_8420,
        operations::list_box_file_entry_sort(Ptr, u32)
    ))
    .goes_by_address(&[0x007d_9590])
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0083_fd60, &[Sample(2)]),
            Answer(0x007d_9590, &[Sample(3)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_8d60, operations::list_box_file_entry_set_selection(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_9660, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_8d80, operations::startmenu_test_2(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_9660, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_8fe0, operations::startmenu_test_3(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_9000, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_8e20,
        operations::tutorialmenu_invoke_i_current_page(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x4c),
            Answer(0x007e_8ed0, &[Sample(2)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_8e40,
        operations::tutorialmenu_invoke_i_current_page_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x4c),
            Answer(0x007e_8ed0, &[Sample(2)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_d640, operations::ni_pointer_get_offset(Ptr) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x94)]], false)
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0070a0b0() {
    Diff::new(entry!(0x0070_a0b0, operations::interfacemanager_destruct()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_8a80), Bits(1)),
                    Answer(0x0070_a100, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_8a80), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0070_acb0,
        operations::interfacemanager_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_8ce8), Bits(1)),
                Answer(0x0070_ad00, &[Sample(1)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011d_8ce8), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_3c70,
        operations::interfacemanager_update_get_setting_value(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(0, 0xdd),
                Set32(Member(1, 0), Bits(2)),
                Set8(Global(0x011d_8908), Sample(8)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x0071_3d80, &[Sample(3)]),
                Answer(0x0071_3d90, &[Zero]),
                Answer(0x0071_3c00, &[Sample(7)]),
                Answer(0x007f_a950, &[Sample(9)]),
                Answer(0x00a0_4510, &[Sample(10)]),
                Answer(0x0070_5ea0, &[Zero]),
                Answer(0x00a0_4200, &[Sample(16)]),
                Answer(0x00a0_80d0, &[Sample(17)]),
                Answer(0x0071_3d60, &[Sample(18)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x0071_3d70, &[Sample(20), Sample(23)]),
                Answer(0x0045_38a0, &[Sample(21)]),
                Answer(0x0071_3e20, &[Sample(22)]),
                Answer(0x0045_38c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(0, 0xdd),
                Set32(Member(1, 0), Bits(0x8000_0002)),
                Set8(Global(0x011d_8908), Sample(8)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x0071_3c00, &[Sample(7)]),
                Answer(0x007f_a950, &[Sample(9)]),
                Answer(0x00a0_4510, &[Sample(10)]),
                Answer(0x0070_5ea0, &[Zero]),
                Answer(0x00a0_4200, &[Sample(16)]),
                Answer(0x00a0_80d0, &[Sample(17)]),
                Answer(0x0071_3d60, &[Sample(18)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x0071_3d70, &[Sample(20), Sample(23)]),
                Answer(0x0045_38a0, &[Sample(21)]),
                Answer(0x0071_3e20, &[Sample(22)]),
                Answer(0x0045_38c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(0, 0xdd),
                Set32(Member(1, 0), Bits(2)),
                Set8(Global(0x011d_8908), Sample(8)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x0071_3d80, &[Sample(3), Sample(5)]),
                Answer(0x0071_3d90, &[Bits(0x80)]),
                Answer(0x008c_7a70, &[Sample(6)]),
                Answer(0x0071_3c00, &[Sample(7)]),
                Answer(0x007f_a950, &[Sample(9)]),
                Answer(0x00a0_4510, &[Sample(10)]),
                Answer(0x0070_5ea0, &[Zero]),
                Answer(0x00a0_4200, &[Sample(16)]),
                Answer(0x00a0_80d0, &[Sample(17)]),
                Answer(0x0071_3d60, &[Sample(18)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x0071_3d70, &[Sample(20), Sample(23)]),
                Answer(0x0045_38a0, &[Sample(21)]),
                Answer(0x0071_3e20, &[Sample(22)]),
                Answer(0x0045_38c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(0, 0xdd),
                Set32(Member(1, 0), Bits(2)),
                Set8(Global(0x011d_8908), Sample(8)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x0071_3d80, &[Sample(3), Sample(5)]),
                Answer(0x0071_3d90, &[Bits(0x80)]),
                Answer(0x008c_7a70, &[Sample(6)]),
                Answer(0x0071_3c00, &[Sample(7)]),
                Answer(0x007f_a950, &[Sample(9)]),
                Answer(0x00a0_4510, &[Sample(10)]),
                Answer(0x0070_5ea0, &[Bits(1)]),
                Answer(0x0070_edf0, &[Zero]),
                Answer(0x00a0_9030, &[Sample(14)]),
                Answer(0x00a0_4620, &[Sample(15)]),
                Answer(0x00a0_80d0, &[Sample(17)]),
                Answer(0x0071_3d60, &[Sample(18)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x0071_3d70, &[Sample(20), Sample(23)]),
                Answer(0x0045_38a0, &[Sample(21)]),
                Answer(0x0071_3e20, &[Sample(22)]),
                Answer(0x0045_38c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(0, 0xdd),
                Set32(Member(1, 0), Bits(2)),
                Set8(Global(0x011d_8908), Sample(8)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x0071_3d80, &[Sample(3), Sample(5)]),
                Answer(0x0071_3d90, &[Bits(0x80)]),
                Answer(0x008c_7a70, &[Sample(6)]),
                Answer(0x0071_3c00, &[Sample(7)]),
                Answer(0x007f_a950, &[Sample(9)]),
                Answer(0x00a0_4510, &[Sample(10)]),
                Answer(0x0070_5ea0, &[Zero]),
                Answer(0x00a0_4200, &[Sample(16)]),
                Answer(0x00a0_80d0, &[Sample(17)]),
                Answer(0x0071_3d60, &[Sample(18)]),
                Answer(0x0076_b610, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_3f00,
        operations::interfacemanager_update_get_frame_scene_node(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x149),
                Answer(0x007f_a950, &[Sample(2)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x0070_5ea0, &[Zero]),
                Answer(0x0071_3c70, &[Sample(5)]),
                Answer(0x0070_79f0, &[Zero]),
                Answer(0x0066_29f0, &[Sample(10)]),
                Answer(0x004e_a970, &[Sample(11), Sample(13)]),
                Answer(0x00ba_3390, &[Sample(12)]),
                Answer(0x00ba_30f0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x149),
                Answer(0x007f_a950, &[Sample(2)]),
                Answer(0x0070_23a0, &[Bits(1)]),
                Answer(0x0070_79f0, &[Zero]),
                Answer(0x0066_29f0, &[Sample(10)]),
                Answer(0x004e_a970, &[Sample(11), Sample(13)]),
                Answer(0x00ba_3390, &[Sample(12)]),
                Answer(0x00ba_30f0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x149),
                Answer(0x007f_a950, &[Sample(2)]),
                Answer(0x0070_23a0, &[Zero]),
                Answer(0x0070_5ea0, &[Zero, Zero]),
                Answer(0x0071_3c70, &[Sample(5)]),
                Answer(0x0070_79f0, &[Bits(1)]),
                Answer(0x0070_2c80, &[Sample(8)]),
                Answer(0x0066_29f0, &[Sample(10)]),
                Answer(0x004e_a970, &[Sample(11), Sample(13)]),
                Answer(0x00ba_3390, &[Sample(12)]),
                Answer(0x00ba_30f0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_4900, operations::interfacemanager_read_global() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011f_5b04), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_5b04), Bits(1)),
                    Answer(0x0071_4930, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_4960, operations::interfacemanager_query_worker_object(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011f_5b04), Bits(1)),
                    Answer(0x0071_49b0, &[Zero]),
                ],
                &[Arguments(&[Sample(0)]), Set32(Global(0x011f_5b04), Zero)],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011f_5b04), Bits(1)),
                    Answer(0x0071_49b0, &[Bits(1), Sample(4)]),
                    Answer(0x0071_49f0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_7990, operations::interface_manager_is_current_rendered_menu_topmost() -> bool)).with_paths(&[&[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Zero)], &[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Bits(1)), Answer(0x0071_78a0, &[Zero]), Answer(0x0071_b160, &[Sample(4)]), Answer(0x004a_4020, &[Zero]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x0071_4f00, &[Sample(7)]), Answer(0x00a0_9030, &[Zero])], &[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Bits(1)), Answer(0x0071_78a0, &[Bits(1)]), Answer(0x0071_7920, &[Sample(3)])], &[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Bits(1)), Answer(0x0071_78a0, &[Zero]), Answer(0x0071_b160, &[Sample(4)]), Answer(0x004a_4020, &[Bits(1)])], &[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Bits(1)), Answer(0x0071_78a0, &[Zero]), Answer(0x0071_b160, &[Sample(4)]), Answer(0x004a_4020, &[Zero]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x0071_4f00, &[Sample(7)]), Answer(0x00a0_9030, &[Bits(1)]), Answer(0x0056_c7f0, &[Zero])], &[Arguments(&[]), Region(0,0x170), Set32(Global(0x011d_8a80),At(0)), Set32(Member(0,0x16c),Bits(1)), Answer(0x0071_78a0, &[Zero]), Answer(0x0071_b160, &[Sample(4)]), Answer(0x004a_4020, &[Zero]), Answer(0x004b_7210, &[Sample(6)]), Answer(0x0071_4f00, &[Sample(7)]), Answer(0x00a0_9030, &[Bits(1)]), Answer(0x0056_c7f0, &[Bits(1)]), Answer(0x0063_d040, &[Sample(10)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0071_7de0,
        operations::interface_manager_clear_menu_button(i32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x004b_71d0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x7e),
                Set8(Member(2, 0x7d), Zero),
                Set32(Global(0x011d_ea0c), Sample(4)),
                Answer(0x004b_71d0, &[Bits(0x80)]),
                Answer(0x004b_7210, &[At(2)]),
                Answer(0x0087_7720, &[Sample(5)]),
                Answer(0x0071_89c0, &[Sample(6)]),
                Answer(0x00a2_5560, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x7e),
                Set8(Member(2, 0x7d), Bits(1)),
                Answer(0x004b_71d0, &[Bits(0x80)]),
                Answer(0x004b_7210, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_8b60, operations::system_color_manager_get_instance() -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_8a88), Zero),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_8a88), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_8a88), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0071_8c90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_8bf0,
        operations::system_color_manager_destruct()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_8a88), Bits(1)),
                Answer(0x0071_9010, &[Sample(1)]),
                Answer(0x0071_8c40, &[Sample(2)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_8a88), Zero),
                Answer(0x0071_9010, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0071_9060, operations::system_color_manager_get_color(Ptr, u32, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0071_8fb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0071_8fb0, &[Bits(1)]),
                Answer(0x0071_93b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0071_90e0, operations::system_color_manager_set_color(Ptr, u32, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0071_8fb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0071_8fb0, &[Bits(1)]),
                Answer(0x0071_9490, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0072_8a30,
        operations::recipemenu_update_recipe_menu(u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011d_8e90), Zero),
                Set8(Global(0x011d_8ea4), Sample(3)),
            ],
            &[Arguments(&[Zero]), Set8(Global(0x011d_8ea4), Sample(3))],
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011d_8e90), Bits(1)),
                Set8(Global(0x011d_8ea4), Sample(3)),
                Answer(0x0072_7680, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0073_ad00, operations::book_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0073_ad30, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0073_ad30, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0073_b6b0, operations::book_menu_do_key(Ptr, i32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x20)]),
                    Answer(0x0073_b480, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_8350, operations::computersmenu_get_bool(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x75),
                    Set32(Member(0, 0x6c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x6c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00758a80() {
    Diff::new(entry!(
        0x0075_8a80,
        operations::computers_menu_display_previous_terminal(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0x98), Bits(1)),
                Answer(0x0063_f7b0, &[Sample(1)]),
                Answer(0x0075_86e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0x98), Zero),
                Answer(0x0063_f7b0, &[Sample(1)]),
                Answer(0x0075_7ea0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_96d0, operations::computers_menu_animating_text_manager_get_instance() -> u32)).with_paths(&[&[Arguments(&[]), Set32(Global(0x011d_9338),Zero), Answer(0x0040_1000, &[Zero])], &[Arguments(&[]), Set32(Global(0x011d_9338),Bits(1))], &[Arguments(&[]), Set32(Global(0x011d_9338),Zero), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0075_9760, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0075_9780,
        operations::computersmenu_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_9338), Bits(1)),
                Answer(0x0075_97c0, &[Sample(1)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011d_9338), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_c250, operations::container_menu_do_key(Ptr, i32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x20)]),
                    Answer(0x0075_b750, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_f200,
        operations::credits_menu_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011c_3f3c), Sample(2)),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x0046_dce0, &[Sample(3)]),
                Answer(0x007d_6c90, &[Sample(5)]),
                Answer(0x0076_14a0, &[Sample(6)]),
                Answer(0x0045_cec0, &[Sample(7)]),
                Answer(0x00a1_c520, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011c_3f3c), Sample(2)),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0046_dce0, &[Sample(3)]),
                Answer(0x0076_14a0, &[Sample(6)]),
                Answer(0x0045_cec0, &[Sample(7)]),
                Answer(0x00a1_c520, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_1410, operations::creditsmenu_read_global_2()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(1)),
                    Set32(Global(0x011d_9474), Zero),
                    Answer(0x0075_f600, &[Sample(0)]),
                    Answer(0x0075_f6f0, &[Sample(2)]),
                    Answer(0x0070_3fa0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(1)),
                    Answer(0x0075_f600, &[Sample(0)]),
                    Answer(0x0075_f6f0, &[Sample(2)]),
                    Answer(0x0070_3fa0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(1)),
                    Set32(Global(0x011d_9474), Bits(1)),
                    Answer(0x0075_f600, &[Sample(0)]),
                    Answer(0x0075_f6f0, &[Sample(2)]),
                    Answer(0x0070_3fa0, &[Zero]),
                    Answer(0x0076_1460, &[Sample(5)]),
                    Answer(0x0083_04f0, &[Sample(6)]),
                    Answer(0x0084_67b0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_15d0,
        operations::creditsmenu_update_array_free_buffer(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0076_1760, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0076_1760, &[Sample(4)]),
                Answer(0x006a_8500, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_1960, operations::dialog_menu_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x130),
                    Region(3, 0x130),
                    Set8(Global(0x011d_9514), Sample(2)),
                    Set32(Global(0x011d_9510), At(3)),
                    Set32(Member(3, 0x12c), Bits(1)),
                    Answer(0x0052_93f0, &[Sample(6)]),
                    Answer(0x0083_e510, &[Sample(7)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0076_43c0, &[Sample(9)]),
                    Answer(0x00a1_c520, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(3, 0x130),
                    Set8(Global(0x011d_9514), Sample(2)),
                    Set32(Global(0x011d_9510), At(3)),
                    Set32(Member(3, 0x12c), Zero),
                    Answer(0x0083_e510, &[Sample(7)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0076_43c0, &[Sample(9)]),
                    Answer(0x00a1_c520, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_24d0, operations::dialogmenu_read_global() -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_9510), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_9510), Bits(1)),
                    Answer(0x004f_b070, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_4a00, operations::list_box_int_highlight(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x0076_4e40, &[Zero])],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x0076_4e40, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Bits(1)]),
                    Answer(0x00a0_0940, &[Sample(4)]),
                    Answer(0x00a0_1230, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Answer(0x0076_4e40, &[Bits(0x80)]),
                    Answer(0x0076_4ef0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)]),
                    Answer(0x0076_4e40, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x14),
                    Answer(0x0076_4e40, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Bits(0x80)]),
                    Answer(0x00a0_0940, &[Sample(4)]),
                    Answer(0x00a0_1230, &[Bits(0x80)]),
                    Answer(0x0076_4ef0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_6aa0, operations::hacking_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_95b8), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_95b8), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Set32(Global(0x011d_95bc), Sample(5)),
                    Set32(Global(0x011d_95c0), Sample(16)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x0070_7af0, &[Zero]),
                    Answer(0x0070_0320, &[Sample(13)]),
                    Answer(0x00a1_d910, &[Sample(14)]),
                    Answer(0x0045_7fe0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_95b8), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Set32(Global(0x011d_95bc), Sample(5)),
                    Set32(Global(0x011d_95c0), Sample(16)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x0070_7af0, &[Bits(0x0400_0000), Sample(7)]),
                    Answer(0x0063_d040, &[Bits(1)]),
                    Answer(0x0056_c7f0, &[Zero]),
                    Answer(0x0070_0320, &[Sample(13)]),
                    Answer(0x00a1_d910, &[Sample(14)]),
                    Answer(0x0045_7fe0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_95b8), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Set32(Global(0x011d_95bc), Sample(5)),
                    Set32(Global(0x011d_95c0), Sample(16)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x0070_7af0, &[Bits(0x0400_0000), Sample(7), Sample(10)]),
                    Answer(0x0063_d040, &[Bits(1)]),
                    Answer(0x0056_c7f0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Sample(11)]),
                    Answer(0x007f_faf0, &[Sample(12)]),
                    Answer(0x0070_0320, &[Sample(13)]),
                    Answer(0x00a1_d910, &[Sample(14)]),
                    Answer(0x0045_7fe0, &[Sample(15)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0076_7b80, operations::hacking_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x1c8),
                Answer(0x0076_6aa0, &[Sample(4)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_000a),
                Sample(2),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_a510,
        operations::hackingmenu_invoke_game_time(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1d4),
                Set32(Member(0, 0x1d0), Zero),
                Answer(0x0045_7fe0, &[Bits(2)]),
                Answer(0x0076_a540, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1d4),
                Set32(Member(0, 0x1d0), Bits(0x8000_0000)),
                Answer(0x0045_7fe0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_8b10,
        operations::hud_main_menu_refresh_info_for_ref()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 0x1bc),
                Set32(Global(0x011d_96c0), At(0)),
                Answer(0x0077_5a00, &[Sample(2)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011d_96c0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_8b40, operations::hudmainmenu_clear(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x1bc),
                    Set32(Global(0x011d_96c0), At(1)),
                    Set32(Member(1, 0x1b8), Bits(4)),
                ],
                &[Arguments(&[Zero]), Set32(Global(0x011d_96c0), Zero)],
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x1bc),
                    Set32(Global(0x011d_96c0), At(1)),
                    Set32(Member(1, 0x1b8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0077_da30,
        operations::hud_main_menu_clear_xp_meter_finished_moving()
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 0x205),
                Set32(Global(0x011d_96c0), At(0)),
                Set32(Global(0x011a_010c), Sample(2)),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_96c0), Zero),
                Set32(Global(0x011a_010c), Sample(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00781620() {
    Diff::new(entry!(
        0x0078_1620,
        operations::inventory_menu_do_leave(Ptr, i32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x1e), Sample(2)]),
                Region(0, 8),
                Set32(Global(0x011d_9ebc), Sample(6)),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0078_1b10, &[Sample(5)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1d), Sample(2)]),
                Region(0, 8),
                Set32(Global(0x011d_9ebc), Sample(6)),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0078_1b10, &[Sample(5)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_001d),
                Sample(2),
            ])],
            &[
                Arguments(&[At(0), Bits(0x1d), Sample(2)]),
                Region(0, 8),
                Set32(Global(0x011d_9ebc), Sample(6)),
                Answer(0x004b_71d0, &[Bits(0x80)]),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x0078_1b10, &[Sample(5)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1d), Sample(2)]),
                Region(0, 8),
                Set32(Global(0x011d_9ebc), Sample(6)),
                Answer(0x004b_71d0, &[Bits(0x80)]),
                Answer(0x0070_23c0, &[Bits(0x3f8)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_2470,
        operations::inventorymenu_invoke_interface_singleton(u8)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_9ea4), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x88),
                Set32(Global(0x011d_9ea4), At(1)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x0070_4370, &[Sample(4)]),
                Answer(0x007f_a0f0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_24b0, operations::inventorymenu_read_global_inventory_menu() -> u8))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_9ea4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x85),
                    Set32(Global(0x011d_9ea4), At(0)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_71f0, operations::list_box_bgs_perk_highlight(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x0078_7b70, &[Zero])],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x0078_7b70, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Answer(0x0078_7b70, &[Bits(0x80)]),
                    Answer(0x0078_7d80, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)]),
                    Answer(0x0078_7b70, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Bits(0x80)]),
                    Answer(0x00a0_0940, &[Sample(4)]),
                    Answer(0x00a0_1230, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x14),
                    Answer(0x0078_7b70, &[Bits(0x80)]),
                    Answer(0x0072_42f0, &[Bits(0x80)]),
                    Answer(0x00a0_0940, &[Sample(4)]),
                    Answer(0x00a0_1230, &[Bits(0x80)]),
                    Answer(0x0078_7d80, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_cfc0,
        operations::loading_menu_suspend_background_thread()
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_a0c0), Zero)],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_a0c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_a0c4), Bits(2)),
                Answer(0x0089_05f0, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(1, 0x49),
                Set32(Global(0x011d_a0c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_a0c4), At(1)),
                Set8(Member(1, 0x48), Bits(1)),
                Answer(0x0089_05f0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[]),
                Region(1, 0x49),
                Set32(Global(0x011d_a0c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_a0c4), At(1)),
                Set8(Member(1, 0x48), Zero),
                Answer(0x0089_05f0, &[Bits(0x80)]),
                Answer(0x00aa_6560, &[Sample(4)]),
                Answer(0x0044_24e0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_d020,
        operations::loading_menu_resume_background_thread()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_a0c0), Bits(1)),
                Set32(Global(0x011d_a0c4), Zero),
            ],
            &[Arguments(&[]), Set32(Global(0x011d_a0c0), Zero)],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_a0c0), Bits(1)),
                Set32(Global(0x011d_a0c4), Bits(1)),
                Answer(0x0078_d570, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_d050,
        operations::loadingmenu_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 0x4b),
                Set32(Global(0x011d_a0c4), At(0)),
                Answer(0x0078_d570, &[Sample(2)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011d_a0c4), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_d280,
        operations::loading_menu_setup_for_main_menu(u8)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_a0c0), Zero)],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011d_a0c0), Bits(1)),
                Answer(0x0078_cfc0, &[Sample(3)]),
                Answer(0x0078_cbd0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011d_a0c0), Zero),
                Answer(0x0078_8cc0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_d2d0, operations::loadingmenu_read_global()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_a0c0), Bits(1)),
                    Answer(0x0078_cbd0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_a0c0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0079_5c60,
        operations::love_tester_menu_next_page()
    ))
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[]),
                Region(0, 0x55),
                Set32(Global(0x011d_a2c8), At(0)),
                Set8(Member(0, 0x54), Zero),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x55),
                Set32(Global(0x011d_a2c8), At(0)),
                Set8(Member(0, 0x54), Bits(1)),
                Answer(0x0079_49f0, &[Sample(2)]),
                Answer(0x0079_5e20, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0079_5ca0,
        operations::love_tester_menu_previous_page(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_a2c8), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_a2c8), At(1)),
                Set8(Member(1, 0x54), Zero),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_a2c8), At(1)),
                Set8(Member(1, 0x54), Bits(1)),
                Answer(0x0079_49f0, &[Sample(3)]),
                Answer(0x0079_5e20, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_30a0, operations::list_box_get_tile_at(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x007a_6fa0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(3, 4),
                    Answer(0x007a_6fa0, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_a6b0,
        operations::message_menu_disable_message_menu(u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Set8(Global(0x011d_a4ec), Sample(1)),
                Set32(Global(0x011d_a4f0), Bits(1)),
                Answer(0x007a_8df0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Set8(Global(0x011d_a4ec), Sample(1)),
                Set32(Global(0x011d_a4f0), Zero),
            ],
            &[
                Arguments(&[Zero]),
                Region(5, 4),
                Set8(Global(0x011d_a4ec), Sample(1)),
                Set32(Global(0x011d_a4f0), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x007a_92a0, &[Bits(1)]),
                Answer(0x0043_d4d0, &[At(5)]),
                Answer(0x007a_8ba0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(5, 4),
                Set8(Global(0x011d_a4ec), Sample(1)),
                Set32(Global(0x011d_a4f0), Zero),
                Set32(Member(5, 0), Bits(0x2000_0000)),
                Answer(0x007a_92a0, &[Bits(1)]),
                Answer(0x0043_d4d0, &[At(5)]),
                Answer(0x0070_9470, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_af20,
        operations::message_menu_set_pause_menu_mode(u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011d_a544), Sample(1)),
                Set32(Global(0x011d_a4f4), Sample(2)),
                Set8(Global(0x011d_a4ec), Sample(4)),
                Set8(Global(0x011d_a594), Sample(5)),
                Answer(0x007a_8df0, &[Sample(3)]),
                Answer(0x007a_a6b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011d_a4f4), Sample(2)),
                Set8(Global(0x011d_a594), Sample(5)),
                Answer(0x007a_a6b0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_d940, operations::racesexmenu_test_get_sex(u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(1, 0xdc),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x005f_0cc0, &[Bits(0x8000_0000), Zero]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Set32(Global(0x011d_a634), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0xdc),
                    Region(0, 8),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Set32(Member(0, 4), Bits(0x8000_0015)),
                    Answer(0x005f_0cc0, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0xdc),
                    Region(0, 8),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Set32(Member(0, 4), Bits(0x15)),
                    Answer(0x005f_0cc0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0xdc),
                    Region(0, 8),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Set32(Member(0, 4), Bits(0x8000_0015)),
                    Answer(0x005f_0cc0, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_f610,
        operations::race_sex_menu_make_preset_head_list(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x0084_54f0, &[Sample(1)]),
                Answer(0x005f_0cc0, &[Sample(3)]),
                Answer(0x004a_c110, &[Sample(4)]),
                Answer(0x0060_3280, &[Sample(5)]),
                Answer(0x007b_4210, &[Sample(7)]),
                Answer(0x0076_b610, &[Bits(1)]),
                Answer(0x007b_3970, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe8),
                Answer(0x0084_54f0, &[Sample(1)]),
                Answer(0x005f_0cc0, &[Sample(3)]),
                Answer(0x004a_c110, &[Sample(4)]),
                Answer(0x0060_3280, &[Sample(5)]),
                Answer(0x007b_4210, &[Sample(7)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x007b_3970, &[Sample(10)]),
                Answer(0x007b_3890, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007b3890() {
    Diff::new(entry!(
        0x007b_3890,
        operations::menu_option_set_range(Ptr, i32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0070_0320, &[Sample(4), Sample(5)]),
                Answer(0x007b_3740, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0070_0320, &[Sample(4), Sample(5)]),
                Answer(0x007b_3740, &[Zero, Zero]),
                Answer(0x007b_3760, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0070_0320, &[Sample(4), Sample(5)]),
                Answer(0x007b_3740, &[Zero, Bits(1)]),
                Answer(0x007b_3760, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_01b0, operations::sleep_wait_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_a920), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x46),
                    Set32(Global(0x011d_a920), At(0)),
                    Set32(Global(0x011d_df38), Sample(1)),
                    Set8(Member(0, 0x45), Zero),
                    Answer(0x0042_ce10, &[Bits(1)]),
                    Answer(0x0070_0320, &[Sample(8)]),
                    Answer(0x00a1_d910, &[Sample(9)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x46),
                    Set32(Global(0x011d_a920), At(0)),
                    Set32(Global(0x011d_df38), Sample(1)),
                    Set8(Member(0, 0x45), Zero),
                    Answer(0x0042_ce10, &[Zero]),
                    Answer(0x0097_5d10, &[Sample(3)]),
                    Answer(0x0070_0320, &[Sample(8)]),
                    Answer(0x00a1_d910, &[Sample(9)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x46),
                    Set32(Global(0x011d_a920), At(0)),
                    Set32(Global(0x011d_df38), Sample(1)),
                    Set8(Member(0, 0x45), Bits(0x80)),
                    Set32(Global(0x011d_8804), Sample(5)),
                    Answer(0x0042_ce10, &[Zero]),
                    Answer(0x0097_5d10, &[Sample(3)]),
                    Answer(0x0070_10e0, &[Sample(6)]),
                    Answer(0x0070_0320, &[Sample(8)]),
                    Answer(0x00a1_d910, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_04d0, operations::startmenu_read_global()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Set32(Global(0x0101_2054), Sample(2)),
                    Answer(0x0075_f6f0, &[Sample(1)]),
                    Answer(0x007d_61e0, &[Sample(3), Sample(4), Sample(5)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0680, operations::startmenu_read_global_2()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0075_f6f0, &[Sample(3)]),
                    Answer(0x007d_3b60, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_06c0, operations::startmenu_read_global_3()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0075_f6f0, &[Sample(3)]),
                    Answer(0x007d_3b60, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_0700,
        operations::start_menu_choose_settings()
    ))
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x0101_2054), Sample(2)),
                Answer(0x007d_74f0, &[Sample(1)]),
                Answer(0x007d_61e0, &[Sample(3), Sample(5)]),
                Answer(0x007d_7b50, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_12d0,
        operations::startmenu_invoke_in_order(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_1340, &[Bits(1), Zero]),
                Answer(0x007d_1320, &[Sample(3)]),
                Answer(0x007d_1360, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_1340, &[Zero, Zero]),
                Answer(0x007d_1320, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x007d_1340, &[Bits(1), Zero]),
                Answer(0x007d_1320, &[Sample(3)]),
                Answer(0x007d_1360, &[Bits(1)]),
                Answer(0x0093_e770, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_3a30, operations::startmenu_read_global_4()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                    Answer(0x0070_3fa0, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x1cc),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Global(0x011d_ea0c), Sample(3)),
                    Answer(0x0070_3fa0, &[Bits(1)]),
                    Answer(0x0087_7720, &[Sample(4)]),
                    Answer(0x00a2_4b70, &[Sample(5)]),
                    Answer(0x0075_f6f0, &[Sample(6)]),
                    Answer(0x0073_14c0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_4950,
        operations::startmenu_invoke(Ptr, u32, u32, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Bits(1)]),
                Answer(0x007d_49a0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Zero]),
                Answer(0x007d_49a0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_8e20,
        operations::startmenu_update_array_buffer_release(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x007d_9e80, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x007d_9e80, &[Sample(4)]),
                Answer(0x006a_8500, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_65b0, operations::initialize_globals()))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aec4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_aec4), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x00a1_d910, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_65f0,
        operations::invoke_editor_is_active(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0071_6ae0, &[Bits(1)]),
                Answer(0x0071_7050, &[Sample(2)]),
                Answer(0x007e_6700, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0071_6ae0, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_7630,
        operations::trait_menu_reset_perks_func(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_af5c), Sample(1)),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_af5c), Sample(1)),
                Set32(Global(0x011d_af74), Sample(4)),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(3)]),
                Answer(0x007e_7850, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_82b0,
        operations::trait_select_menu_do_wheel_move(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x0101_81bc), Sample(5)),
                Answer(0x004b_7210, &[Sample(3), Sample(7)]),
                Answer(0x0070_ec70, &[Bits(0x8000_0000), Zero]),
                Answer(0x007e_8310, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x004b_7210, &[Sample(3), Sample(7)]),
                Answer(0x0070_ec70, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x0105_0e24), Sample(9)),
                Answer(0x004b_7210, &[Sample(3), Sample(7)]),
                Answer(0x0070_ec70, &[Zero, Bits(1)]),
                Answer(0x007e_8310, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_8860,
        operations::traitselectmenu_invoke_uncheck(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x80),
                Set32(Member(0, 0x7c), Zero),
                Answer(0x007e_8840, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x80),
                Set32(Member(0, 0x7c), Bits(1)),
                Answer(0x007e_86c0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_f710, operations::vats_menu_do_key(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0x62)]),
                    Set32(Global(0x011f_2258), Zero),
                ],
                &[
                    Arguments(&[Zero, Bits(0x42)]),
                    Set32(Global(0x011f_2258), Zero),
                ],
                &[Arguments(&[Zero, Bits(0x8000_0042)])],
                &[
                    Arguments(&[At(0), Bits(0x42)]),
                    Region(0, 0xf9),
                    Set32(Global(0x011f_2258), Bits(2)),
                    Set8(Member(0, 0xf8), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x42)]),
                    Region(0, 0xf9),
                    Set32(Global(0x011f_2258), Bits(2)),
                    Set8(Member(0, 0xf8), Bits(1)),
                    Answer(0x007e_fa10, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_007f3bd0() {
    Diff::new(entry!(0x007f_3bd0, operations::vatsmenu_set_vats_menu(u8)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0xf9),
                    Set32(Global(0x011d_b0d4), At(1)),
                ],
                &[Arguments(&[Sample(0)]), Set32(Global(0x011d_b0d4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_5280, operations::vatsmenu_read_global_vats_menu() -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0x119),
                    Set32(Global(0x011d_b0d4), At(0)),
                    Set8(Member(0, 0x118), Zero),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_b0d4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x119),
                    Set32(Global(0x011d_b0d4), At(0)),
                    Set8(Member(0, 0x118), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_a8d0,
        operations::fo_rendered_menu_invoke_set_app_culled(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x007f_a970, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x007f_a970, &[Bits(1), Sample(5)]),
                Answer(0x0045_0f90, &[Sample(4), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_b0b0, operations::forenderedmenu_clear(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xba),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Answer(0x0045_0f90, &[Sample(5)]),
                    Answer(0x007f_ae70, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xba),
                    Set32(Member(0, 0x1c), Zero),
                    Answer(0x007f_ae70, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00718c90() {
    Diff::new(entry!(0x0071_8c90, operations::system_color_manager_new(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0048_f200, &[Sample(1)]),
                Answer(0x0071_8db0, &[Sample(3), Sample(6)]),
                Answer(0x0071_8ee0, &[Sample(4), Sample(5), Sample(7), Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0071_9250, operations::interfacemanager_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x10),
            Answer(0x0071_9160, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_92c0,
        operations::interfacemanager_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0071_9230, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0071_92e0, operations::interfacemanager_construct_2(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x10),
            Answer(0x0071_9160, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_9390,
        operations::interfacemanager_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0071_9230, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0072_6f50, operations::recipe_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_8e90), Sample(4)),
                Answer(0x0046_fb20, &[Sample(3)]),
                Answer(0x0072_b2e0, &[Sample(5)]),
                Answer(0x0072_a890, &[Sample(6)]),
                Answer(0x0072_9a70, &[Sample(7)]),
                Answer(0x00a1_c520, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_9f90, operations::computersmenu_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2e),
                Answer(0x0072_40c0, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(2)]),
                Answer(0x007a_1950, &[Sample(13)]),
                Answer(0x0072_1130, &[Sample(14)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_a060, operations::computersmenu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0075_a3b0, &[Sample(2)]),
                Answer(0x0072_11c0, &[Sample(3)]),
                Answer(0x0046_ffb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_1470, operations::creditsmenu_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0076_16d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_43c0, operations::dialogmenu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0076_46d0, &[Sample(2)]),
                Answer(0x0072_11c0, &[Sample(3)]),
                Answer(0x0046_ffb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_b090, operations::hacking_menu_grid_grid(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0076_b0c0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_4bf0, operations::level_up_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_9fdc), Sample(2)),
                Answer(0x0046_ffb0, &[Sample(3)]),
                Answer(0x0078_6c80, &[Sample(4)]),
                Answer(0x0072_1150, &[Sample(5)]),
                Answer(0x00a1_c520, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_6c80, operations::levelupmenu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0078_6f90, &[Sample(2)]),
                Answer(0x0072_11c0, &[Sample(3)]),
                Answer(0x0046_ffb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_d2f0, operations::loading_menu_thread_loading_menu_thread(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x4b),
                Answer(0x00aa_6360, &[Sample(1)]),
                Answer(0x0078_d3b0, &[Sample(3), Sample(4)]),
                Answer(0x00aa_6540, &[Sample(8)]),
                Answer(0x00aa_6430, &[Sample(9)]),
                Answer(0x00aa_6550, &[Sample(10)]),
                Answer(0x00aa_6560, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_d670,
        operations::loadingmenu_initialize_globals_2()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011d_ea3c), Sample(0)),
            Set32(Global(0x011d_a168), Sample(2)),
            Set32(Global(0x011d_a16c), Sample(4)),
            Set32(Global(0x011d_a170), Sample(6)),
            Answer(0x0095_2b30, &[Sample(1)]),
            Answer(0x0078_d5a0, &[Sample(3)]),
            Answer(0x0087_f9f0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_6f80,
        operations::list_box_option_ptr_destruct(Ptr)
    ))
    .goes_by_address(&[0x007d_7290])
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x007d_7290, &[Sample(2)]),
            Answer(0x0072_11c0, &[Sample(3)]),
            Answer(0x0046_ffb0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_007d7d30() {
    Diff::new(entry!(
        0x007d_7d30,
        operations::list_box_file_entry_destruct(Ptr)
    ))
    .goes_by_address(&[0x007d_81f0])
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x007d_81f0, &[Sample(2)]),
            Answer(0x0072_11c0, &[Sample(3)]),
            Answer(0x0046_ffb0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_007190a0() {
    Diff::new(entry!(0x0071_90a0, operations::interfacemanager_query_slot(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0071_8fb0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x0071_8fb0, &[At(2)]),
                    Slot(2, 4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_9120, operations::interfacemanager_test_slot(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x0071_8fb0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(3, 4),
                    Answer(0x0071_8fb0, &[At(3)]),
                    Slot(3, 8, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_7430, operations::recipe_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_8e90), Zero)],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Region(2, 4),
                    Region(0, 8),
                    Set32(Global(0x011d_8e90), At(0)),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Member(1, 0x68), At(2)),
                    Slot(2, 0x474, &[Bits(1)]),
                    Answer(0x0095_0030, &[Sample(4)]),
                    Answer(0x0076_40a0, &[Sample(5)]),
                    Answer(0x0070_0320, &[Sample(7)]),
                    Answer(0x00a1_d910, &[Sample(8)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x6c),
                    Region(2, 4),
                    Region(0, 8),
                    Set32(Global(0x011d_8e90), At(0)),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Member(1, 0x68), At(2)),
                    Slot(2, 0x474, &[Zero]),
                    Answer(0x0076_40a0, &[Sample(5)]),
                    Answer(0x0070_0320, &[Sample(7)]),
                    Answer(0x00a1_d910, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_ba50, operations::recipemenu_query_slot(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0072_bab0, &[Sample(1)]),
                Slot(0, 0x14, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0075_42d0, operations::char_gen_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2)])],
            &[
                Arguments(&[At(0), Bits(0xb), Sample(2)]),
                Region(0, 0x48),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0070_6f30, &[Sample(5)]),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xb), Sample(2)]),
                Region(0, 0x48),
                Answer(0x00a0_1230, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_f600, operations::creditsmenu_read_global()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00a0_9030, &[Zero])],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(14)),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[Bits(1)]),
                    Answer(0x004b_c3f0, &[Sample(2), Sample(12)]),
                    Answer(0x004a_0370, &[Sample(3)]),
                    Answer(0x0052_aa80, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(9)]),
                    Answer(0x0070_0320, &[Sample(10)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                    Answer(0x004a_03c0, &[Sample(13)]),
                    Answer(0x0075_f6f0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(14)),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[Zero]),
                    Answer(0x0075_f6f0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x34),
                    Set32(Global(0x011d_aac0), Sample(14)),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[At(1)]),
                    Answer(0x004b_c3f0, &[Sample(2), Sample(12)]),
                    Answer(0x004a_0370, &[Sample(3)]),
                    Answer(0x0052_aa80, &[Bits(0x80)]),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(9)]),
                    Answer(0x0070_0320, &[Sample(10)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                    Answer(0x004a_03c0, &[Sample(13)]),
                    Answer(0x0075_f6f0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 0x34),
                    Region(7, 4),
                    Set32(Global(0x011d_aac0), Sample(14)),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[At(1)]),
                    Answer(0x004b_c3f0, &[Sample(2), Sample(12)]),
                    Answer(0x004a_0370, &[Sample(3)]),
                    Answer(0x0052_aa80, &[Bits(0x80)]),
                    Answer(0x0096_11e0, &[Bits(0x8000_0000), At(7)]),
                    Slot(7, 0xe8, &[Sample(8)]),
                    Answer(0x0066_b0d0, &[Sample(9)]),
                    Answer(0x0070_0320, &[Sample(10)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                    Answer(0x004a_03c0, &[Sample(13)]),
                    Answer(0x0075_f6f0, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_3ff0, operations::dialog_menu_service_start()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_9510), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x30),
                    Set32(Global(0x011d_9510), At(0)),
                    Set32(Member(0, 0x2c), Bits(1)),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x13b),
                    Set32(Global(0x011d_9510), At(0)),
                    Set32(Member(0, 0x2c), Zero),
                    Answer(0x0083_e4c0, &[Zero]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x13b),
                    Region(8, 0x7d),
                    Set32(Global(0x011d_9510), At(0)),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x80), At(8)),
                    Answer(0x0083_e4c0, &[Bits(0x8000_0000), Sample(6)]),
                    Answer(0x0083_e170, &[Sample(7)]),
                    Slot(8, 0x264, &[Sample(9)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6620, operations::test_is_trait_true(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x8000_0008)]),
                    Region(0, 0x30),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Slot(0, 0xc, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(8)]),
                    Answer(0x0071_6ae0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0008)]),
                    Region(0, 0x30),
                    Answer(0x00a0_1230, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(8)]),
                    Answer(0x0071_6ae0, &[Bits(1)]),
                    Answer(0x0071_6b00, &[Sample(6)]),
                    Answer(0x007e_6700, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007e_8e80, operations::tutorial_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Slot(0, 0x34, &[Sample(3)]),
                Answer(0x0070_2450, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x34, &[Sample(3)]),
                Answer(0x0070_2450, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x34, &[Sample(3)]),
                Answer(0x0070_2450, &[Bits(1)]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x0071_7de0, &[Sample(6)]),
                Answer(0x007e_8d60, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_7790, operations::destruct(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Region(2, 4),
                    Set32(Member(0, 0x50), At(2)),
                    Answer(0x0066_b0d0, &[Sample(1)]),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x007f_7770, &[Sample(4)]),
                    Answer(0x0045_cec0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                    Answer(0x0066_b0d0, &[Sample(1)]),
                    Answer(0x007f_7770, &[Sample(4)]),
                    Answer(0x0045_cec0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_fd50,
        operations::forenderedterminal_invoke_menu_object(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Answer(0x007f_fe40, &[Sample(1)]),
                Answer(0x0096_11e0, &[At(2)]),
                Slot(2, 0, &[Sample(3)]),
                Answer(0x0098_4f60, &[Sample(4)]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x0071_81d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x007f_fe40, &[Sample(1)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0098_4f60, &[Sample(4)]),
                Answer(0x004b_7210, &[Sample(5)]),
                Answer(0x0071_81d0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
