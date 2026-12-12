use super::*;
use engine_typed::interface::{methods, INTERFACE};

#[test]
fn writes_from_00705fe0() {
    Diff::new(entry!(0x0070_5fe0, methods::fo_rendered_menu_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x007f_aa20, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_a8a0, methods::timer_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x0101_7d00), Sample(4)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_3d60,
        methods::interfacemanager_initialize_globals_tile_update_depth()
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011f_32d4), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_49f0,
        methods::interfacemanager_initialize_globals_worker_was_blocked()
    ))
    .family(&INTERFACE)
    .with_paths(&[&[Arguments(&[]), Set8(Global(0x011f_5b08), Zero)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_6980, methods::interfacemanager_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x22),
                Set8(Member(0, 0x21), Zero),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0040_37b0, &[Sample(1), Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_9160, methods::interfacemanager_construct_2(Ptr, u32, u32) -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Answer(0x0040_37b0, &[Sample(4)]),
                Answer(0x0040_6f60, &[Sample(5)]),
                Answer(0x004a_fad0, &[Sample(6)]),
                Answer(0x009f_f8a0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_9340,
        methods::soft_system_color_set_color(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(3, 4),
            Answer(0x0043_d4d0, &[At(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_9440,
        methods::interfacemanager_initialize_shift(u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), At(3), At(4)]),
            Region(1, 4),
            Region(2, 4),
            Region(3, 4),
            Region(4, 4),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_33b0, methods::char_gen_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_920c), Sample(2)),
                Answer(0x0072_1150, &[Sample(3)]),
                Answer(0x00a1_c520, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_a0d0,
        methods::list_box_unsigned_int_initialize(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x1c),
            Answer(0x00a0_8b20, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_b270, methods::container_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_93f8), Sample(2)),
                Answer(0x0048_3710, &[Sample(3)]),
                Answer(0x0073_08e0, &[Sample(4), Sample(5)]),
                Answer(0x0046_ffb0, &[Sample(6)]),
                Answer(0x00a1_c520, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_2150,
        methods::dialogmenu_initialize_globals_flag()
    ))
    .family(&INTERFACE)
    .with_paths(&[&[Arguments(&[]), Set8(Global(0x011d_cfa4), Zero)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_24c0,
        methods::dialogmenu_initialize_globals_flag_2()
    ))
    .family(&INTERFACE)
    .with_paths(&[&[Arguments(&[]), Set8(Global(0x011d_cfa4), Zero)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_fb80, methods::inventory_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_9ea4), Sample(2)),
                Answer(0x0046_ffb0, &[Sample(3)]),
                Answer(0x0070_1520, &[Sample(4)]),
                Answer(0x0073_08e0, &[Sample(5)]),
                Answer(0x00a1_c520, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_32e0,
        methods::inventorymenu_update_list_restore_state(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x2c),
            Answer(0x0073_1360, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007b_39e0, methods::menu_option_list_menu_option_list(Ptr, u32, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x24),
            Region(8, 0x7c),
            Set32(Global(0x011d_a634), At(8)),
            Answer(0x0048_f200, &[Sample(3)]),
            Answer(0x00a1_ddb0, &[Sample(10)]),
            Answer(0x0070_0320, &[Sample(12), Sample(14), Sample(16)]),
            Answer(0x00a0_1350, &[Sample(13)]),
            Answer(0x00a0_0940, &[Sample(15)]),
            Answer(0x00a0_4640, &[Sample(17)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_007bfb30() {
    Diff::new(entry!(0x007b_fb30, methods::sleep_wait_menu_sleep_wait_menu(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set8(Member(0, 0x44), Zero),
                Set8(Member(0, 0x46), Zero),
                Set32(Global(0x011d_a918), Sample(8)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x00a0_1860, &[Sample(7)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_fc00, methods::sleep_wait_menu_destruct(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_a920), Sample(2)),
                Answer(0x00a1_c520, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6910, methods::menu_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_af74), Sample(2)),
                Answer(0x0046_ffb0, &[Sample(3)]),
                Answer(0x0078_6c80, &[Sample(4)]),
                Answer(0x00a1_c520, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_7b30,
        methods::trait_select_menu_destruct(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x011d_b00c), Sample(2)),
            Answer(0x00a1_c520, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_6820, methods::vatsmenu_chance_to_hit(u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x39),
                Set8(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x2d), Zero),
                Set8(Member(0, 0x2e), Zero),
                Set8(Member(0, 0x2f), Zero),
                Set8(Member(0, 0x38), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_7a50, methods::initialize_offset_x(f32, f32)))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0120_07d0), Sample(2)),
                Set32(Global(0x0120_07d4), Sample(3)),
                Set8(Global(0x011a_e5d4), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_8160,
        methods::fopipboymanager_set_open_state(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Set8(Global(0x0118_abb1), Zero)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_9030,
        methods::fopipboymanager_set_f_blur_intensity(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x48)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_9050,
        methods::fopipboymanager_initialize_b_do_scanlines(Ptr, u8, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero, Sample(2)]),
            Region(0, 0x4d),
            Set8(Member(0, 0x4c), Zero),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_99b0,
        methods::fopipboymanager_set_f_screen_light_flicker_intensity(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x40)]], true)
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0070ad00() {
    Diff::new(entry!(0x0070_ad00, methods::interfacemanager_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0071_b040, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0071_b040, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_b6c0, methods::tile_image_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0066_b0d0, &[Sample(2)]),
                    Answer(0x0070_9a20, &[Zero]),
                    Answer(0x009f_f690, &[Sample(4)]),
                    Answer(0x0045_cec0, &[Sample(5), Sample(6)]),
                    Answer(0x009f_f340, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0066_b0d0, &[Sample(2)]),
                    Answer(0x0070_9a20, &[Bits(1)]),
                    Answer(0x0045_cec0, &[Sample(5), Sample(6)]),
                    Answer(0x009f_f340, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_ed30, methods::inventory_menu_is_keyring_open() -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_9ea4), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_9ea4), At(0)),
                    Set32(Global(0x011d_9eb8), Sample(1)),
                    Answer(0x00a0_1230, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_49b0, methods::interfacemanager_query_wait_for_single_object(Ptr, u32) -> u32)).family(&INTERFACE).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0xc), Answer(0x00fd_f1c8, &[Bits(0x102)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0xc), Answer(0x00fd_f1c8, &[Zero]), Answer(0x0040_19a0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0071_4a00, methods::interfacemanager_read_global_worker_object() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0x1b1),
                    Set32(Global(0x011f_5b04), At(0)),
                    Set8(Member(0, 0x1b0), Zero),
                ],
                &[Arguments(&[]), Set32(Global(0x011f_5b04), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_5770, methods::interfacemanager_xui_is_up() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(1)),
                    Answer(0x0070_edf0, &[Bits(1)]),
                    Answer(0x004a_4080, &[Sample(2)]),
                ],
                &[Arguments(&[]), Answer(0x0070_edf0, &[Zero])],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(1)),
                    Answer(0x0070_edf0, &[Bits(1)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_7010,
        methods::interfacemanager_update_string_length(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x22),
                Set8(Member(0, 0x21), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x22),
                Set8(Member(0, 0x21), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x22),
                Set8(Member(0, 0x21), Zero),
                Answer(0x0040_48e0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_7050,
        methods::interfacemanager_update_fade_clock_read(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Set32(Member(0, 0x1c), Bits(0xf49f_fbfc)),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0082_5c00, &[Bits(0x11f3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0xffff_ffde)),
                Answer(0x0082_5c00, &[Bits(0xd5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_8960,
        methods::interfacemanager_clear_offset(Ptr, u8)
    ))
    .family(&INTERFACE)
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
    Diff::new(entry!(0x0071_9bb0, methods::interfacemanager_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0071_9be0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0071_9be0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_3030, methods::list_box_belongs_to(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00a0_3c90, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_ce60, methods::bs_simple_array_tes_recipe_category_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0072_ce90, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0072_ce90, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0073_af60, methods::bookmenu_address_of_p_text_tile(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x28), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0073_b480, methods::book_menu_close(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x00a0_9030, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[Bits(1), Sample(4)]),
                    Answer(0x0070_0320, &[Sample(3)]),
                    Answer(0x00a1_d910, &[Sample(5)]),
                    Answer(0x0040_9700, &[Sample(7)]),
                    Answer(0x0071_7280, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                    Answer(0x00a0_3c90, &[Bits(1), Sample(4)]),
                    Answer(0x0070_0320, &[Sample(3)]),
                    Answer(0x00a1_d910, &[Sample(5)]),
                    Answer(0x0040_9700, &[Bits(1)]),
                    Answer(0x0071_7280, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_83b0,
        methods::computersmenu_clear_step(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x75),
                Set8(Member(0, 0x74), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x75),
                Set8(Member(0, 0x74), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_98a0, methods::animating_text_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0072_6cf0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0072_6cf0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0075b6e0() {
    Diff::new(entry!(
        0x0075_b6e0,
        methods::containermenu_set_flag_holder(u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Region(1, 0x4ce),
                Set32(Global(0x011d_8a80), At(1)),
                Set8(Member(1, 0x4cd), Zero),
            ],
            &[Arguments(&[Zero]), Set32(Global(0x011d_8a80), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_f6f0,
        methods::creditsmenu_set_step(Ptr, u32, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0x1ac)],
            &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0x1ac)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_27e0, methods::dialogmenu_query_form_type(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0040_1170, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_2820, methods::dialogmenu_query_form_type_2(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0040_1170, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x56)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_2860,
        methods::dialog_menu_set_goodbye_state(Ptr, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x30),
                Answer(0x0096_11e0, &[Sample(2)]),
                Answer(0x0061_9df0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x0096_11e0, &[Sample(2)]),
                Answer(0x0061_9df0, &[Zero]),
                Answer(0x0061_a2d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0x30),
                Set32(Member(1, 0x28), Zero),
                Answer(0x0096_11e0, &[Sample(2)]),
                Answer(0x0061_9df0, &[Zero]),
                Answer(0x0061_a2d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_87d0, methods::hacking_menu_grid_grid(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0070_21b0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_af60, methods::hackingmenu_get_2(u8, u8) -> u8))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[Arguments(&[Bits(1), Bits(0x20)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_32b0, methods::hudmainmenu_read_global() -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_96c0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x220),
                    Set32(Global(0x011d_96c0), At(0)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_2810, methods::inventorymenu_test_form_type(u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0040_1170, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_8360, methods::levelupmenu_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0078_8390, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0078_8390, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_a1f0, methods::loadingmenu_test_sequence_state(u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(1)),
                    Answer(0x0080_41a0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_d200, methods::loadingmenu_test_current_thread_id(Ptr) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_fc90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_fc90, &[Zero]),
                    Answer(0x0043_b460, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_fc90, &[Zero]),
                    Answer(0x0043_b460, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_d570,
        methods::loadingmenu_update_semaphore_release(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4a),
                Set8(Member(0, 0x49), Bits(1)),
                Set8(Member(0, 0x48), Zero),
                Answer(0x0044_2550, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4a),
                Set8(Member(0, 0x49), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_8b10, methods::menu_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Global(0x0119_f348), Zero),
                    Set32(Global(0x011d_a4f0), Sample(3)),
                    Set8(Global(0x011d_a4ed), Bits(1)),
                    Set8(Global(0x011d_a4ee), Zero),
                    Answer(0x0076_43c0, &[Sample(6)]),
                    Answer(0x00a1_c520, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Global(0x0119_f348), Zero),
                    Set32(Global(0x011d_a4f0), Sample(3)),
                    Set8(Global(0x011d_a4ed), Zero),
                    Answer(0x0076_43c0, &[Sample(6)]),
                    Answer(0x00a1_c520, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_ae70, methods::messagemenu_read_global()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Region(3, 0xc),
                    Region(5, 4),
                    Region(6, 8),
                    Set32(Global(0x011d_a52c), Bits(0x8000_0000)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(5, 0), At(6)),
                    Answer(0x0070_3fa0, &[Zero]),
                    Answer(0x006a_7ad0, &[At(2), At(5)]),
                    Answer(0x005a_c1e0, &[Sample(8)]),
                    Answer(0x0084_54f0, &[Sample(18)]),
                ],
                &[
                    Arguments(&[]),
                    Region(9, 4),
                    Region(10, 0xc),
                    Region(14, 4),
                    Region(15, 0xc),
                    Set32(Global(0x011d_a52c), Bits(5)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Global(0x011d_ea3c), Sample(13)),
                    Set32(Member(14, 0), At(15)),
                    Answer(0x0070_3fa0, &[Bits(4)]),
                    Answer(0x006a_7ad0, &[At(9), At(14)]),
                    Answer(0x0077_8930, &[Sample(12)]),
                    Answer(0x0057_3170, &[Sample(17)]),
                    Answer(0x0084_54f0, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_afb0, methods::messagemenu_query_string_index_assert(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00ec_7c56, &[Sample(3)]),
                    Answer(0x0044_a970, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2000_0001)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x3000_0000)),
                    Answer(0x0044_a970, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_007ab640() {
    Diff::new(entry!(0x007a_b640, methods::bs_simple_array_perk_activation_scalar_deleting_destructor(u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x007a_b670, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x007a_b670, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x007a_d9c0, methods::racesexmenu_test_head_part_list(u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 0xdc),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Zero),
                ],
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_a634), Zero)],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 0xdc),
                    Region(3, 8),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(0x4000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Zero),
                    Answer(0x0060_2170, &[At(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0xdc),
                    Region(3, 8),
                    Region(0, 0xc),
                    Region(6, 4),
                    Set32(Global(0x011d_a634), At(1)),
                    Set32(Member(1, 0xd8), Bits(0x4000_0000)),
                    Set32(Member(3, 4), Bits(0x8000_0000)),
                    Set32(Member(3, 0), Zero),
                    Answer(0x0060_2170, &[At(3), At(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_dc60,
        methods::race_sex_menu_set_flag(Ptr, u32, bool)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0xf0)],
            &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0xf0)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_2570, methods::racesexmenu_get_offset_2(u32) -> u8))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Set32(Member(0, 0xc), At(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007b_3810,
        methods::racesexmenu_invoke_set_string_trait(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x00a0_1350, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_3970,
        methods::menu_option_set_enabled(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_3fa0, methods::racesexmenu_destruct_2(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0048_3710, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0048_3710, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_3fd0, methods::menu_option_list_focus(Ptr, bool) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(0x3432_0000)),
                    Answer(0x004b_7210, &[Sample(6)]),
                    Answer(0x0071_5860, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x80)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x80)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0), Bits(0x0100_0000)),
                    Answer(0x004b_7210, &[Sample(4)]),
                    Answer(0x0071_5860, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_06f0, methods::slot_machine_menu_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x158),
                    Set32(Global(0x011d_a99c), Sample(5)),
                    Set32(Global(0x011d_a998), Sample(7)),
                    Set32(Global(0x011d_ea3c), Sample(10)),
                    Set32(Global(0x011d_a9ac), Sample(14)),
                    Answer(0x00a1_c4a0, &[Sample(1)]),
                    Answer(0x00ec_782f, &[Sample(3)]),
                    Answer(0x00a0_0940, &[Sample(4), Sample(6)]),
                    Answer(0x007b_8f10, &[Sample(11)]),
                    Answer(0x0073_16d0, &[Bits(1), Sample(16)]),
                    Answer(0x0057_5610, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x158),
                    Set32(Global(0x011d_a99c), Sample(5)),
                    Set32(Global(0x011d_a998), Sample(7)),
                    Set32(Global(0x011d_ea3c), Sample(10)),
                    Set32(Global(0x011d_a9ac), Sample(14)),
                    Answer(0x00a1_c4a0, &[Sample(1)]),
                    Answer(0x00ec_782f, &[Sample(3)]),
                    Answer(0x00a0_0940, &[Sample(4), Sample(6)]),
                    Answer(0x007b_8f10, &[Sample(11)]),
                    Answer(0x0073_16d0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_b710, methods::startmenu_construct() -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac4), Zero),
                    Answer(0x0040_1000, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_aac4), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac4), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0041_43c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_b7a0, methods::startmenu_initialize_globals()))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac4), Bits(1)),
                    Answer(0x0040_1030, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_aac4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_c680,
        methods::startmenu_clear_offset(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x248)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x248)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007c_e660, methods::start_menu_option_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x007c_e690, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x007c_e690, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_f670,
        methods::start_menu_do_down_click(Ptr, i32, Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Bits(1)])],
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x64), Bits(1)]),
                Answer(0x0070_0320, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1400,
        methods::startmenu_invoke_set_hardcore(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0096_9e90, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0096_9e90, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0), Bits(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_14c0,
        methods::startmenu_set_flags_object(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_96c0), Zero),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(2, 0x1c4),
                Set32(Global(0x011d_96c0), At(2)),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 0x1c4),
                Set32(Global(0x011d_96c0), At(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007d30b0() {
    Diff::new(entry!(0x007d_30b0, methods::startmenu_set_object(u8)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x1b89),
                    Set32(Global(0x011f_35cc), At(1)),
                    Set8(Member(1, 0x1b88), Zero),
                ],
                &[Arguments(&[Zero]), Set32(Global(0x011f_35cc), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5eb0, methods::startmenu_idle_timer(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x007d_5f10, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x007d_5f10, &[Bits(0x80)]),
                    Answer(0x007d_5f30, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x007d_5f10, &[Bits(0x80)]),
                    Answer(0x007d_5f30, &[Zero]),
                    Answer(0x0045_7fe0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_61b0, methods::startmenu_initialize_limit(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x4000_0001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x8000_0001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6510, methods::start_menu_option_list_box_get_highlight_target(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Bits(0xf)])], &[Arguments(&[Sample(0), Zero]), Answer(0x007d_76e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x007d_6bd0, methods::startmenu_test_form_fn_570_f40(Ptr, bool) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x248),
                    Answer(0x0057_0f40, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x40)]),
                    Region(0, 0x248),
                    Answer(0x0057_0f40, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_7630, methods::startmenu_is_visible(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00a0_40a0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007d_86c0, methods::startmenu_query_file_entry_list_get_at(Ptr, u32, u8) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x007a_6fa0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Region(3, 8),
                Answer(0x007a_6fa0, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_6e10, methods::trait_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_af74), Zero),
                    Answer(0x0077_da30, &[Sample(0)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Set32(Global(0x011d_af74), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Answer(0x0077_da30, &[Sample(0)]),
                    Answer(0x0073_14c0, &[Sample(2)]),
                    Answer(0x0046_4e10, &[Sample(4)]),
                    Answer(0x008d_51f0, &[Bits(1)]),
                    Answer(0x008c_3c40, &[Sample(6)]),
                    Answer(0x007d_f4e0, &[Sample(7)]),
                    Answer(0x007d_f5d0, &[Sample(8)]),
                    Answer(0x0070_0320, &[Sample(10)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Set32(Global(0x011d_af74), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Answer(0x0077_da30, &[Sample(0)]),
                    Answer(0x0073_14c0, &[Sample(2)]),
                    Answer(0x0046_4e10, &[Sample(4)]),
                    Answer(0x008d_51f0, &[Zero]),
                    Answer(0x007d_f4e0, &[Sample(7)]),
                    Answer(0x007d_f5d0, &[Sample(8)]),
                    Answer(0x0070_0320, &[Sample(10)]),
                    Answer(0x00a1_d910, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_73c0, methods::trait_menu_do_idle(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(4)),
                    Answer(0x0052_5430, &[Sample(2)]),
                    Answer(0x00a1_dc20, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_7de0, methods::trait_select_menu_close()))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_b00c), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_b00c), At(0)),
                    Set32(Global(0x011d_df38), Sample(1)),
                    Answer(0x0042_ce10, &[Bits(1)]),
                    Answer(0x0070_0320, &[Sample(5)]),
                    Answer(0x00a1_d910, &[Sample(6)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_b00c), At(0)),
                    Set32(Global(0x011d_df38), Sample(1)),
                    Answer(0x0042_ce10, &[Zero]),
                    Answer(0x0097_5d10, &[Sample(3)]),
                    Answer(0x0070_0320, &[Sample(5)]),
                    Answer(0x00a1_d910, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_ae70,
        methods::fo_rendered_menu_set_screen_texture(Ptr, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x29),
                Set8(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x29),
                Set8(Member(0, 0x28), Bits(0x40)),
                Answer(0x005b_5e40, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x29),
                Set8(Member(0, 0x28), Bits(0x40)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0043_8220, &[Sample(5)]),
                Answer(0x00a5_9d30, &[Sample(6)]),
                Answer(0x0043_8230, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x29),
                Set8(Member(0, 0x28), Bits(0x40)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0043_8220, &[Sample(5)]),
                Answer(0x00a5_9d30, &[Sample(6)]),
                Answer(0x0043_8230, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b040,
        methods::fo_rendered_menu_on_menu_open(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xba),
                Set8(Member(0, 0xb9), Zero),
                Answer(0x0096_11e0, &[Bits(1), Sample(2)]),
                Answer(0x00a0_3c90, &[Sample(3)]),
                Answer(0x0086_7a20, &[Sample(4)]),
                Answer(0x0070_6cd0, &[Sample(5)]),
                Answer(0x00a0_79d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xba),
                Set8(Member(0, 0xb9), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0070_6cd0, &[Sample(5)]),
                Answer(0x00a0_79d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xba),
                Set32(Member(0, 0x1c), Bits(1)),
                Set8(Member(0, 0xb9), Zero),
                Answer(0x0096_11e0, &[Sample(1)]),
                Answer(0x0070_6cd0, &[Sample(5)]),
                Answer(0x00a0_79d0, &[Sample(6)]),
                Answer(0x0045_0f90, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_fe00,
        methods::fo_rendered_terminal_release_static_geometry()
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_b63c), Bits(1)),
                Set32(Global(0x011a_0bb0), Sample(1)),
                Set32(Global(0x011c_3b3c), Sample(2)),
                Answer(0x0044_5300, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_b63c), Zero),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_1420,
        methods::fovatseffectmanager_invoke_draw(Ptr, u8, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0080_1450, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0080_1880, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_007148c0() {
    Diff::new(entry!(
        0x0071_48c0,
        methods::interfacemanager_invoke_object_is_kind(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x004a_0e10, &[Bits(1)]),
                Slot(0, 0x188, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2)]),
                Answer(0x004a_0e10, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_60b0,
        methods::interface_manager_force_texture_release(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Set32(Global(0x011d_ea10), Sample(5)),
            Answer(0x007f_fe00, &[Sample(1)]),
            Answer(0x0058_6150, &[At(2)]),
            Slot(2, 0x1c, &[Sample(3)]),
            Answer(0x007a_1670, &[Sample(4)]),
            Answer(0x0045_2490, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_d4a0,
        methods::container_menu_do_wheel_move(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(6), Sample(2)]),
                Region(0, 4),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x0070_ec70, &[Bits(0x8000_0000)]),
                Slot(0, 0xc, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 4),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x0070_ec70, &[Bits(0x8000_0000)]),
                Slot(0, 0xc, &[Sample(5)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0001),
                Sample(2),
            ])],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 4),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x0070_ec70, &[Zero]),
                Slot(0, 0xc, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_16d0,
        methods::creditsmenu_update_array_construct_elements(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0076_1630, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xf000_0000), Bits(0xe000_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0076_1630, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_81d0, methods::levelupmenu_update_array_is_full(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0043_8b90, &[Bits(1)]),
                    Slot(0, 4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0043_8b90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x0043_8b90, &[Bits(0x80)]),
                    Answer(0x009a_3910, &[Sample(5)]),
                    Answer(0x009a_3c50, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_b9a0,
        methods::stats_menu_update_set_string(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2c),
                Region(2, 4),
                Set32(Member(0, 0x28), At(2)),
                Answer(0x0048_9100, &[Sample(3)]),
                Slot(2, 0x48, &[Sample(4)]),
                Answer(0x007d_f4e0, &[Sample(5)]),
                Answer(0x0070_0320, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x28),
                Answer(0x0070_0320, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_3af0, methods::racesexmenu_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(1, 4),
                    Set32(Member(0, 0x14), At(1)),
                    Slot(1, 0, &[Sample(2)]),
                    Answer(0x007b_45b0, &[Sample(3)]),
                    Answer(0x004a_1a30, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x007b_45b0, &[Sample(3)]),
                    Answer(0x004a_1a30, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_e970, methods::startmenu_destruct(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Slot(1, 0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_4260, methods::surgery_menu_do_key(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x57)]),
                    Region(0, 4),
                    Slot(0, 0xc, &[Sample(2)]),
                ],
                &[Arguments(&[Bits(0x3430_0000), Bits(0x8000_0057)])],
                &[
                    Arguments(&[At(0), Bits(0x53)]),
                    Region(0, 4),
                    Slot(0, 0xc, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_75d0, methods::trait_menu_do_gamepad_up_event(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero, Sample(2)])],
                &[
                    Arguments(&[At(0), Bits(0xb), Sample(2)]),
                    Region(0, 0x44),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Answer(0x0070_6f30, &[Sample(5)]),
                    Slot(0, 0xc, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xb), Sample(2)]),
                    Region(0, 0x44),
                    Answer(0x00a0_1230, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_76e0,
        methods::traitmenu_invoke_tile_is_true(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_af5c), Sample(2)),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 4),
                Set32(Global(0x011d_af5c), Sample(2)),
                Set32(Global(0x011d_ea3c), At(4)),
                Answer(0x00a0_1230, &[Bits(0x80)]),
                Slot(4, 0x4a0, &[Sample(5)]),
                Slot(4, 0x498, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_9130, methods::vats_menu_destruct(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(5, 8),
                    Region(6, 4),
                    Set32(Global(0x011d_8804), Sample(2)),
                    Set32(Global(0x011d_b0d4), At(5)),
                    Set32(Member(5, 4), At(6)),
                    Answer(0x0070_10e0, &[Sample(3)]),
                    Answer(0x007f_6920, &[Sample(4)]),
                    Slot(6, 0, &[Sample(7)]),
                    Answer(0x009c_a4c0, &[Sample(8)]),
                    Answer(0x0072_3820, &[Sample(9)]),
                    Answer(0x00a1_c520, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(5, 8),
                    Set32(Global(0x011d_8804), Sample(2)),
                    Set32(Global(0x011d_b0d4), At(5)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x0070_10e0, &[Sample(3)]),
                    Answer(0x007f_6920, &[Sample(4)]),
                    Answer(0x009c_a4c0, &[Sample(8)]),
                    Answer(0x0072_3820, &[Sample(9)]),
                    Answer(0x00a1_c520, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007f_3bf0, methods::vats_menu_get_actor_value_from_body_part(Ptr, u32) -> u32),
    )
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011f_21cc), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Set32(Global(0x011f_21cc), At(2)),
                Slot(2, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011f_21cc), At(2)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0041_81e0, &[At(4)]),
                Slot(4, 0x180, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011f_21cc), At(2)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0041_81e0, &[At(4)]),
                Slot(4, 0x180, &[Bits(1)]),
                Answer(0x005e_50f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011f_21cc), At(2)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0041_81e0, &[At(4)]),
                Slot(4, 0x180, &[Bits(1)]),
                Answer(0x005e_50f0, &[Bits(1)]),
                Answer(0x005e_5190, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xe)]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011f_21cc), At(2)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0041_81e0, &[At(4)]),
                Slot(4, 0x180, &[Bits(1)]),
                Answer(0x005e_50f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_6fb0, methods::list_box_unsigned_int_get_last_item(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0072_6b40, &[Sample(1)]),
                Slot(0, 0x14, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_a990, methods::invoke_step(Ptr)))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(3, 0x6c),
                Region(4, 4),
                Region(0, 4),
                Set32(Global(0x0120_2d98), Sample(1)),
                Set32(Global(0x011d_ea3c), At(3)),
                Set32(Member(3, 0x68), At(4)),
                Answer(0x00c3_dfa0, &[Sample(2)]),
                Slot(4, 0x170, &[Sample(5)]),
                Slot(4, 0x468, &[Sample(6)]),
                Slot(4, 0x464, &[Sample(7)]),
                Slot(0, 0x28, &[Sample(8)]),
                Slot(0, 0x24, &[Sample(9)]),
                Answer(0x005d_b4c0, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_c6f0,
        methods::fo_rendered_menu_clear_menu_light(Ptr)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 4),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x0055_85e0, &[At(2)]),
                Slot(2, 0xc, &[Zero]),
                Answer(0x00b5_eed0, &[Sample(8)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 4),
                Region(4, 4),
                Region(5, 4),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x0055_85e0, &[At(2), At(4)]),
                Slot(2, 0xc, &[Bits(0x8000_0000)]),
                Slot(4, 0xc, &[At(5)]),
                Slot(5, 0xe8, &[Sample(6)]),
                Answer(0x00b5_eed0, &[Sample(8)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_007fe4e0() {
    Diff::new(entry!(0x007f_e4e0, methods::forendered_menu_race_sex_on_idle(Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0097_4d90, &[Zero]),
                    Answer(0x0070_37e0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Set32(Global(0x011d_ea3c), At(3)),
                    Answer(0x0097_4d90, &[Bits(0x80)]),
                    Answer(0x0095_0a60, &[Sample(4), Sample(7)]),
                    Answer(0x008e_eaa0, &[Sample(5)]),
                    Slot(3, 0x1e0, &[Sample(6)]),
                    Answer(0x0088_85e0, &[Sample(8)]),
                    Answer(0x007f_af10, &[Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00718e90() {
    Diff::new(entry!(0x0071_8e90, methods::interfacemanager_get_shift(u32, u32, u32, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_9320, methods::soft_system_color_get_color(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 4),
                Answer(0x0043_d4d0, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_9ae0, methods::interfacemanager_test_object(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x0071_9b00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0076_14c0, methods::creditsmenu_query_array_construct_elements(Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Answer(0x0076_1540, &[Sample(2)]),
            Answer(0x0076_1630, &[Sample(4)]),
            Answer(0x0043_ba10, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_27c0, methods::dialogmenu_get_step(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x26),
                Set8(Member(0, 0x25), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_3fd0, methods::dialogmenu_get_step_2(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x27),
                Set8(Member(0, 0x26), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_a3b0, methods::hackingmenu_get(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_b2e0, methods::hackingmenu_query_random_below() -> i32))
        .family(&INTERFACE)
        .with_paths(
            &[&[Arguments(&[]), Answer(0x005a_00a0, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_2820, methods::hudmainmenu_get_offset(Ptr) -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd0)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_37a0, methods::hudmainmenu_get_offset_2(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x24)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_5210, methods::hudmainmenu_get_offset_3(Ptr) -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_a590, methods::hudmainmenu_test_mask(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x005a_8080, &[At(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_eac0, methods::hudmainmenu_test_global(Ptr) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0046_9860, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_ada0, methods::loadingmenu_get_mask(u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_bc60, methods::loadingmenu_get_offset(u32) -> u32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x38)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_cdf0, methods::loadingmenu_get_texture(u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ed3c), Sample(1)),
                Answer(0x004b_c320, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_007ab810() {
    Diff::new(entry!(0x007a_b810, methods::read_global_entered_name() -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011d_aed8), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_dc30, methods::race_sex_menu_get_flag(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xf0)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_1e50, methods::racesexmenu_get_offset(u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xac)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_c5d0, methods::startmenu_option(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0660, methods::startmenu_address_of_offset(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5280, methods::startmenu_address_of_offset_2(Ptr) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x44)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6120, methods::startmenu_get_offset(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x30)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6140, methods::startmenu_get_offset_2(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_4fc0, methods::surgerymenu_get_stride(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6760, methods::test(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x007a_b810, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_a970, methods::address_of_offset(Ptr) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xe4)]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007f_fb80, methods::forenderedterminal_query_setting_value_address() -> u32),
    )
    .family(&INTERFACE)
    .with_paths(
        &[&[Arguments(&[]), Region(0, 4), Answer(0x0043_d4d0, &[At(0)])]],
        false,
    )
    .run()
    .assert_same();
}
