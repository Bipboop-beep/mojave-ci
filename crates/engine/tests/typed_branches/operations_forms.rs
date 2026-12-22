use super::*;
use engine_typed::forms::{operations, FORMS};

#[test]
fn writes_from_004012d0() {
    Diff::new(entry!(0x0040_12d0, operations::tes_form_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_1330, &[Sample(2)]),
                Answer(0x0048_3630, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_01d0, operations::construct_form_array(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0047_05e0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_44a0, operations::ni_t_pointer_map_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0047_4560, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_44d0, operations::ni_t_map_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0047_4660, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_45d0, operations::tesfile_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0047_4630, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_46d0, operations::tesfile_destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0047_4730, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4790, operations::tesfile_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0047_4880, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_6ab0,
        operations::bgsdestructibleobjectform_update_offset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xbc),
            Answer(0x0047_6ae0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0047_9190, operations::bgsdestructibleobjectform_construct(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0047_91f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_9260,
        operations::bgsdestructibleobjectform_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0047_92c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_bd10, operations::base_form_component_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_2d30, &[Sample(1)]),
                Answer(0x0047_bd40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_1680, operations::tescontainer_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0048_16e0, &[Sample(2)]),
                Answer(0x0046_ffb0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_6ab0, operations::construct_editor_id_map(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0048_6ee0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_6ee0, operations::construct_case_insensitive_map(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0048_6f40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_6f40, operations::construct_string_map(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x11),
                Answer(0x0048_6f70, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_6f70, operations::construct_pointer_map(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0048_6fa0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00489070() {
    Diff::new(entry!(0x0048_9070, operations::tes_model_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0048_90e0, &[Sample(2)]),
                Answer(0x0048_8ff0, &[Sample(3)]),
                Answer(0x0040_37d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_a490,
        operations::tes_model_texture_swap_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0048_a500, &[Sample(2)]),
            Answer(0x0046_ffb0, &[Sample(3)]),
            Answer(0x0048_9070, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_b380, operations::tesmodeltextureswap_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0048_b3e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_b460,
        operations::tesmodeltextureswap_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0048_b4c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_4bd0, operations::bgs_primitive_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004a_4c50, &[Sample(2)]),
                Answer(0x0045_cec0, &[Sample(3), Sample(4), Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_95d0, operations::bgssceneinfo_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_97e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9600, operations::bgssceneinfo_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_98e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9bf0, operations::bgssceneinfo_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_9c50, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9cc0, operations::bgssceneinfo_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x004a_9d20, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9e90, operations::bgssceneinfo_construct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_9ef0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_9f60,
        operations::bgssceneinfo_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x004a_9fc0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_a020, operations::bgssceneinfo_construct_6(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_a080, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_a0f0,
        operations::bgssceneinfo_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x004a_a150, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_a1b0, operations::bgssceneinfo_construct_7(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_a210, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_a280,
        operations::bgssceneinfo_destruct_4(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x004a_a2e0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_a3a0, operations::update(Ptr, Ptr, Ptr, u8)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Answer(0x004a_a3d0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_004b0da0() {
    Diff::new(entry!(0x004b_0da0, operations::construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x004b_0eb0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0fc0, operations::construct_2(Ptr, u32, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Answer(0x004b_10f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5040, operations::bhk_mouse_spring_action_bhk_mouse_spring_action(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Set32(Global(0x0126_8124),Sample(5)), Answer(0x004b_50c0, &[Sample(2)]), Answer(0x00c8_7260, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x004b_50c0, operations::globalfunc_destruct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8118), Sample(3)),
                Answer(0x004b_50f0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_50f0, operations::globalfunc_destruct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8154), Sample(3)),
                Answer(0x004b_5120, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9950, operations::globalfunc_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004b_99b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9cd0, operations::globalfunc_destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x004b_9d30, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_4de0, operations::inventorychanges_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004d_4e40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_4eb0,
        operations::inventorychanges_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x004d_4f10, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_62a0, operations::destruct_4(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Global(0x011f_36f8), Sample(6)),
                Set32(Global(0x011f_36f4), Sample(7)),
                Answer(0x0040_1030, &[Sample(2)]),
                Answer(0x004d_7490, &[Sample(3)]),
                Answer(0x004d_7470, &[Sample(4)]),
                Answer(0x004d_7440, &[Sample(5)]),
                Answer(0x004d_9070, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8fa0, operations::construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004d_9000, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9070, operations::destruct_5(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x004d_90d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9100, operations::construct_4(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x004d_9210, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9db0, operations::bgs_debris_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x004f_9e30, &[Sample(3)]),
                Answer(0x0046_ffb0, &[Sample(4)]),
                Answer(0x0048_3630, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_ce60, operations::bgs_projectile_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Answer(0x0050_e820, &[Sample(1)]),
                Answer(0x0040_2d00, &[Sample(2)]),
                Answer(0x0048_8f50, &[Sample(3), Sample(12)]),
                Answer(0x004f_9d90, &[Sample(4)]),
                Answer(0x0047_5350, &[Sample(5)]),
                Answer(0x004f_cc00, &[Sample(11)]),
                Answer(0x004f_15a0, &[Sample(13)]),
                Answer(0x004f_d050, &[Sample(14)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_cf80, operations::bgsprojectile_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Answer(0x004f_d090, &[Sample(6)]),
                Answer(0x0048_9070, &[Sample(7), Sample(9)]),
                Answer(0x0047_5380, &[Sample(8)]),
                Answer(0x0059_1300, &[Sample(10)]),
                Answer(0x0050_e9f0, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_004ffba0() {
    Diff::new(entry!(0x004f_fba0, operations::destruct_7(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Answer(0x004f_fc90, &[Sample(8)]),
                Answer(0x0046_ffb0, &[Sample(9)]),
                Answer(0x0051_0640, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_0960, operations::terminal_menu_item_construct(Ptr) -> Ptr))
        .goes_by_address(&[0x0050_0940])
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x75),
                Answer(0x0040_37b0, &[Sample(1), Sample(2)]),
                Answer(0x005a_a0f0, &[Sample(3)]),
                Answer(0x0068_0890, &[Sample(4)]),
                Answer(0x0048_4ab0, &[Sample(5)]),
                Answer(0x0048_4490, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_1830,
        operations::terminal_menu_item_run_result_script(Ptr, u32)
    ))
    .family(&FORMS)
    .goes_by_address(&[0x0050_0940])
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x39),
            Answer(0x005d_43c0, &[Sample(3)]),
            Answer(0x0041_8830, &[Sample(4)]),
            Answer(0x005a_c1e0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_3d40,
        operations::tes_casino_chips_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x8c),
            Answer(0x0050_3e70, &[Sample(9)]),
            Answer(0x0040_37d0, &[Sample(10)]),
            Answer(0x0047_b520, &[Sample(11)]),
            Answer(0x0047_5380, &[Sample(12)]),
            Answer(0x0048_e7d0, &[Sample(13)]),
            Answer(0x0047_a1a0, &[Sample(14)]),
            Answer(0x0040_2c40, &[Sample(15)]),
            Answer(0x0048_a490, &[Sample(16)]),
            Answer(0x0059_1300, &[Sample(17)]),
            Answer(0x0050_e9f0, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_4570, operations::tes_form_destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0050_4620, &[Sample(3)]),
                Answer(0x00ec_5fce, &[Sample(4), Sample(5)]),
                Answer(0x0059_1300, &[Sample(6)]),
                Answer(0x0048_3630, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_7500,
        operations::tes_object_door_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x74),
            Answer(0x0051_7610, &[Sample(7)]),
            Answer(0x0046_ffb0, &[Sample(8)]),
            Answer(0x0047_5380, &[Sample(9)]),
            Answer(0x0048_a490, &[Sample(10)]),
            Answer(0x0059_1300, &[Sample(11)]),
            Answer(0x0050_f740, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_9bf0, operations::tesobjectdoor_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0051_9c50, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0051_d0d0, operations::bs_shader_texture_set_bs_shader_texture_set(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0051_d190, &[Sample(1)]),
            Answer(0x00ec_782f, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_f4b0,
        operations::tesobjectweap_set_data(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x11c)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_1580,
        operations::tesobjectweap_set_data_2(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x11f)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_0d10,
        operations::teslandtexture_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0054_0dc0, &[Sample(2)]),
            Answer(0x0046_ffb0, &[Sample(3)]),
            Answer(0x0048_3630, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_1fd0, operations::base_form_component_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_2d30, &[Sample(1)]),
                Answer(0x0058_2000, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bc30, operations::ni_t_array_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0058_bcc0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_f820, operations::bgsimpactdataset_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0058_f880, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_f900,
        operations::bgsimpactdataset_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0058_f960, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_fa90, operations::bgs_list_form_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0058_fb00, &[Sample(2)]),
                Answer(0x0046_ffb0, &[Sample(3)]),
                Answer(0x0048_3630, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00590610() {
    Diff::new(entry!(0x0059_0610, operations::bgs_message_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Answer(0x0059_06d0, &[Sample(4)]),
                Answer(0x0046_ffb0, &[Sample(5)]),
                Answer(0x0059_1300, &[Sample(6)]),
                Answer(0x0048_3630, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_23c0,
        operations::bgs_texture_set_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x34),
            Answer(0x0059_24d0, &[Sample(3)]),
            Answer(0x00ec_5fce, &[Sample(4)]),
            Answer(0x004a_7090, &[Sample(5)]),
            Answer(0x0050_e9f0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_b940, operations::tes_form_destruct_4(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0059_b9c0, &[Sample(3)]),
                Answer(0x0059_1300, &[Sample(4)]),
                Answer(0x0048_3630, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_67e0, operations::tesloadscreen_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Answer(0x005a_6880, &[Sample(4)]),
                Answer(0x0040_37d0, &[Sample(5)]),
                Answer(0x0046_ffb0, &[Sample(6)]),
                Answer(0x0048_e2e0, &[Sample(7)]),
                Answer(0x0048_3630, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_6880, operations::tesloadscreen_clear(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Answer(0x005a_6e50, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_6540, operations::bgsentrypointfunction_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Answer(0x005e_6420, &[Sample(1)]),
                Answer(0x005a_a0f0, &[Sample(4)]),
                Answer(0x005e_6c30, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_6600,
        operations::bgsentrypointfunction_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x005e_6c60, &[Sample(2)]),
            Answer(0x005a_a1a0, &[Sample(3)]),
            Answer(0x005e_6470, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_9800, operations::bgsperk_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xd),
                Answer(0x005e_9530, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9bd0, operations::bgsperk_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x005e_9530, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9f60, operations::bgsperk_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x005e_9530, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_a000, operations::bgsperk_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005e_a230, &[Sample(2)]),
                Answer(0x005e_9590, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_abb0, operations::bgsperk_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Answer(0x005e_aca0, &[Sample(5)]),
                Answer(0x0046_ffb0, &[Sample(6)]),
                Answer(0x0068_08b0, &[Sample(7)]),
                Answer(0x0040_2c40, &[Sample(8)]),
                Answer(0x0059_1300, &[Sample(9)]),
                Answer(0x0048_3630, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d760, operations::construct_6(Ptr) -> Ptr))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 1),
                Answer(0x005e_d790, &[Sample(2)]),
                Answer(0x005e_ee30, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d850, operations::construct_7(Ptr) -> Ptr))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 1),
                Answer(0x005e_d8c0, &[Sample(2)]),
                Answer(0x005e_ede0, &[Sample(3)]),
                Answer(0x005e_efc0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d9f0, operations::construct_8(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 1),
                Answer(0x0040_37b0, &[Sample(2)]),
                Answer(0x005e_da60, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_dc30, operations::tes_form_destruct_5(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x005e_dfb0, &[Sample(3)]),
                Answer(0x0059_1300, &[Sample(4)]),
                Answer(0x005e_dbd0, &[Sample(5)]),
                Answer(0x005e_db70, &[Sample(6)]),
                Answer(0x005e_db10, &[Sample(7)]),
                Answer(0x005e_daf0, &[Sample(8)]),
                Answer(0x0048_9070, &[Sample(9)]),
                Answer(0x0048_3630, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_005ef1a0() {
    Diff::new(entry!(0x005e_f1a0, operations::bgsragdoll_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005e_fb30, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_f380, operations::bgsragdoll_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005e_fd40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_60e0, operations::update_offset_2(Ptr, u32)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x70),
                Answer(0x005f_5800, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_faf0, operations::tes_idle_manager_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Answer(0x0060_0ad0, &[Sample(1)]),
                Answer(0x0060_0d10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_0b00,
        operations::tesidlemanager_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0060_0d70, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_0e50, operations::ni_t_map_base_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0060_0eb0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0fd0, operations::ni_t_string_template_map_copy_construct(Ptr, u32, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Answer(0x0060_10a0, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x0060_10a0, operations::ni_t_map_copy_construct(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x11),
                Answer(0x0060_10d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_10d0, operations::ni_t_map_base_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0060_1100, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_b340,
        operations::tesnpc_update_nrows(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x20),
            Answer(0x0060_b3f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_b9e0, operations::ni_t_array_construct_2(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0060_bd20, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_ba40, operations::bs_simple_array_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0060_bdd0, &[Sample(1)]),
                Answer(0x0040_1020, &[Sample(3)]),
                Answer(0x00aa_42e0, &[Sample(4)]),
                Answer(0x006b_3eb0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_bae0,
        operations::bs_simple_array_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x0060_bac0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_6ce0, operations::get_response_list_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0061_6d70, &[Sample(1)]),
                Answer(0x0040_37b0, &[Sample(2)]),
                Answer(0x0040_37f0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_9740, operations::testopic_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x31),
                Answer(0x0061_97c0, &[Sample(1)]),
                Answer(0x0061_bf20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_97c0, operations::testopic_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0061_bef0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_0061cf40() {
    Diff::new(entry!(0x0061_cf40, operations::testopicinfo_clear(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x004f_15a0, &[Sample(5)]),
                Answer(0x0061_cfd0, &[Sample(8)]),
                Answer(0x0040_9480, &[Sample(9)]),
                Answer(0x0087_ce80, &[Sample(10), Sample(11)]),
                Answer(0x008d_8040, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_4f00,
        operations::ni_t_pointer_map_destruct(Ptr)
    ))
    .goes_by_address(&[0x0085_4f60])
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0085_4f60, &[Sample(2)]),
            Answer(0x0086_3640, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_7320, operations::tessaveloadgame_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0085_72f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_3360, operations::tessaveloadgame_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0086_35d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_3390, operations::tessaveloadgame_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0086_36d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_33c0, operations::tessaveloadgame_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0086_37d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_33f0, operations::tessaveloadgame_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0086_38f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_3420, operations::tessaveloadgame_construct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0086_39f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_35a0, operations::tessaveloadgame_construct_6(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0086_4160, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_3e00, operations::tessaveloadgame_construct_7(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0086_41d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00401330() {
    Diff::new(entry!(0x0040_1330, operations::destruct(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_17a0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0045_dfa0,
        operations::tesdatahandler_invoke_files_list_destroy(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0045_dfc0, &[Sample(1)]),
            Answer(0x0047_3270, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_1560, operations::tesdatahandler_test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0046_1580, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1bc0, operations::tes_data_handler_get_cell_from_world_coord(Ptr, f32, f32, Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x0040_6d90, &[Sample(5), Sample(6)]), Answer(0x0046_1c20, &[Sample(7)])]], true).run().assert_same();
    Diff::new(entry!(0x0046_4fc0, operations::tesdatahandler_query(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0046_4ff0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_0c70, operations::tes_file_open_tes(Ptr, u32, u8) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0047_0ca0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1ad0, operations::tesfile_query(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0047_1850, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1c20, operations::tes_file_get_master(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1ca0, operations::tes_file_get_optimized_file(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1cd0, operations::tesfile_address_of_flag_bit_4(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1d60, operations::tes_file_get_active(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1de0, operations::tesfile_address_of_flag_bit_40(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3d70, operations::tesfile_address_of_flag_registered(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3ec)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3f00, operations::tesfile_destruct(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0047_4760, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_6ae0,
        operations::bgsdestructibleobjectform_invoke(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0047_6b00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_6b70, operations::random_float(f32, f32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0047_6c00, &[Sample(2)]),
                Answer(0x0047_6b90, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_0047b4b0() {
    Diff::new(entry!(0x0047_b4b0, operations::test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0047_b4d0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_c050, operations::form_component_collection_form_component_collection(Ptr) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0)]), Answer(0x0047_c540, &[Sample(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0048_16e0,
        operations::tes_container_clear_data_component(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0048_1700, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_2cb0, operations::tes_description_save(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0048_2cd0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_98a0, operations::tesmodel_test_argument(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0048_98c0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_a500,
        operations::tes_model_texture_swap_clear_data_component(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0048_ade0, &[Sample(1)]),
            Answer(0x0048_90e0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_e580, operations::testexture_get_as_normal_file(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_8da0, &[Sample(2)]),
                Answer(0x0048_e5b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_44a0, operations::destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004a_4650, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8030, operations::bgssceneinfo_query_offset(Ptr) -> u32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Answer(0x0059_bb30, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8050, operations::bgssceneinfo_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Region(1, 0x2c),
                Set32(Member(0, 0xb8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8070, operations::bgssceneinfo_query_offset_2(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Answer(0x0055_b980, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8ab0, operations::bgssceneinfo_get_fatigue(Ptr) -> u16))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Answer(0x004a_8ae0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_a340, operations::tex_user_data_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004a_a5d0, &[Sample(1)]),
                Answer(0x004a_9850, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_13c0, operations::get_z_angle_from_vector(Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004b_1550, &[Sample(1)]),
                Answer(0x004b_1480, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_1500, operations::globalfunc_query(f32, f32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004b_1520, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5980, operations::globalfunc_query_step(Ptr) -> i32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004b_59a0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004b59c0() {
    Diff::new(entry!(0x004b_59c0, operations::globalfunc_query_2(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004b_59d0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5a20, operations::cast_collision_property(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004b_5a50, &[Sample(1)]),
                Answer(0x0065_3270, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5a80, operations::globalfunc_query_3(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004b_5aa0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5ad0, operations::cast_alternate_collision_property(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004b_5a50, &[Sample(1)]),
                Answer(0x0065_3270, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9d60, operations::ni_t_map_vertex_dist_new_item(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004b_9de0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_e060, operations::inventorychanges_query(Ptr) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004b_e080, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_5c60,
        operations::misc_stat_manager_increment(i32)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x004d_5e10, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_5d40, operations::miscstats_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004d_5d50, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_85a0, operations::query_in_order(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004d_85d0, &[Sample(2)]),
                Answer(0x004a_3a40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e490, operations::ini_pref_setting_collection_read_global() -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_35a0), Sample(1)),
                Answer(0x004d_e4a0, &[Sample(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_aa00, operations::construct_5(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004f_aa20, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c160, operations::tes_form_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004f_c170, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c1a0, operations::destruct_6(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004f_c170, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_c2e0,
        operations::bgsplaceablewater_construct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0062_4700, &[Sample(1)]),
            Answer(0x0084_3170, &[Sample(2)]),
            Answer(0x004f_c360, &[Sample(3)]),
            Answer(0x004f_c380, &[Sample(4)]),
            Answer(0x004f_c3a0, &[Sample(5)]),
            Answer(0x004f_c3c0, &[Sample(6)]),
            Answer(0x004f_c3e0, &[Sample(7)]),
            Answer(0x004f_c400, &[Sample(8)]),
            Answer(0x004f_c450, &[Sample(9)]),
            Answer(0x004f_c470, &[Sample(10)]),
            Answer(0x004f_c490, &[Sample(11)]),
            Answer(0x004f_c420, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_1c30, operations::text_differs(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0050_1c60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1c60, operations::text_matches(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0050_1c90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00505db0() {
    Diff::new(entry!(
        0x0050_5db0,
        operations::initialize_data_invoke_data(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0050_0940, &[Sample(1)]),
            Answer(0x0050_6510, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_64d0, operations::teseffectshader_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0050_6510, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_7da0, operations::query_in_order_4(Ptr, f32, f32, f32, bool) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x008d_01e0, &[Sample(5)]),
                Answer(0x0064_4930, &[Sample(6)]),
                Answer(0x0050_7e10, &[Sample(7)]),
                Answer(0x006c_a4e0, &[Sample(8)]),
                Answer(0x0051_b8e0, &[Sample(9)]),
                Answer(0x0050_82b0, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8090, operations::query_in_order_5(Ptr, f32, f32, f32, bool) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x009a_9350, &[Sample(5)]),
                Answer(0x009a_7c40, &[Sample(6)]),
                Answer(0x0050_8100, &[Sample(7)]),
                Answer(0x0050_8120, &[Sample(8)]),
                Answer(0x0075_9450, &[Sample(9)]),
                Answer(0x0050_82b0, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8140, operations::query_in_order_6(Ptr, f32, f32, f32, bool) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x009c_dac0, &[Sample(5)]),
                Answer(0x0051_b860, &[Sample(6)]),
                Answer(0x0050_81b0, &[Sample(7)]),
                Answer(0x0063_9b20, &[Sample(8)]),
                Answer(0x009d_1b50, &[Sample(9)]),
                Answer(0x0050_82b0, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e620, operations::test_3(Ptr, u8) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0050_e640, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e680, operations::query_step(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0050_e4f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_0110, operations::invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0051_02e0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_02b0, operations::query_offset(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x0051_01e0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_03a0, operations::query_c_string_length(Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0044_a670, &[Sample(3)]),
                Answer(0x0051_03d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_7670, operations::query_plus_e0(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x009d_9f40, &[Sample(1)]),
                Answer(0x0051_7690, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_7fa0, operations::tesobjectdoor_get_bool(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x85)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_7fd0, operations::tesobjectdoor_get_bool_2(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x85)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_8000, operations::tes_object_door_is_minimal_use(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x85)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_8080, operations::tes_object_door_is_sliding_door(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x85)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_d000,
        operations::tesobjecttree_invoke_argument_3(Ptr, u16)
    ))
    .goes_by_address(&[0x0051_d020])
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0051_d020, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_0051d060() {
    Diff::new(entry!(
        0x0051_d060,
        operations::tesobjecttree_invoke_argument_3_2(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0051_d080, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_d1c0,
        operations::bs_shader_texture_set_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00ec_5fce, &[Sample(1)]),
            Answer(0x004a_7090, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_4b40, operations::tesobjectweap_address_of_data(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x101)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_d160, operations::tesimagespacemodifier_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0052_d180, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_1be0, operations::tes_weather_clear_data(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0058_1f50, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b7d0, operations::destruct_8(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0058_b830, &[Sample(1)]),
                Answer(0x0058_b450, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_6760,
        operations::bgs_entry_point_function_data_one_value_save(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 8),
            Answer(0x005e_6250, &[Sample(1)]),
            Answer(0x0048_5910, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_c8f0, operations::test_4(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005e_c760, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_ce20, operations::test_5(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005e_cd10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d1b0, operations::test_6(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005e_d160, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_fb60,
        operations::tes_idle_manager_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005f_fd20, &[Sample(1)]),
            Answer(0x005f_fbd0, &[Sample(2)]),
            Answer(0x0060_0b00, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_b3f0, operations::tesnpc_invoke(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0060_b410, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b8a0, operations::tesnpc_query_offset(Ptr, u32, u32, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0060_bc10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b8e0, operations::tesnpc_query(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0060_b900, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_ba10, operations::tesnpc_query_m_us_size(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x0060_bd90, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bb40, operations::tesnpc_query_offset_2(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0060_be00, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_006174d0() {
    Diff::new(entry!(
        0x0061_74d0,
        operations::tesresponse_invoke_memcpy(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x24),
            Answer(0x0040_1460, &[Sample(2)]),
            Answer(0x0061_6de0, &[Sample(3)]),
            Answer(0x0040_37f0, &[Sample(4)]),
            Answer(0x0050_f9c0, &[Sample(6)]),
            Answer(0x0059_bb30, &[Sample(7)]),
            Answer(0x0070_37c0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_88c0, operations::destruct_9(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0061_bf50, &[Sample(1)]),
                Answer(0x0061_8920, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8920, operations::invoke_2(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0061_8940, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0061_a760, operations::tes_topic_get_matching_info_ov2(Ptr, Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x0061_a790, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_d230,
        operations::testopicinfo_invoke_shared_responses(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0061_cad0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_7f50, operations::query(u32, u32, u32, u8, u8, u8) -> f32))
        .with_paths(
            &[&[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Answer(0x0064_7d10, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_7f90, operations::query_2(u32, u32, u32, u8, u8, u8) -> f32))
        .with_paths(
            &[&[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Answer(0x0064_7f00, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_f970, operations::package_location_is_location_generic(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0067_8ca0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_5130, operations::change_data_query(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0085_5100, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_51f0, operations::tessaveloadgame_test(Ptr, Ptr, u8) -> bool))
        .family(&LEAVES)
        .goes_by_address(&[0x0085_5220])
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Answer(0x0085_5220, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_79b0,
        operations::tessaveloadgame_invoke_memcpy(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x18),
            Answer(0x0040_1460, &[Sample(4)]),
            Answer(0x0085_7bd0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x18),
            Answer(0x0040_1460, &[Sample(4)]),
            Answer(0x0085_7bd0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_86a0,
        operations::tes_save_load_game_write_file(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x0085_7b50, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_86d0, operations::tessaveloadgame_query(Ptr, Ptr, Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0085_7ba0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_f2b0,
        operations::tessaveloadgame_invoke_m_p_attached_animation_map(Ptr, Ptr, u16)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0085_efc0])
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x10),
            Region(0, 0x60),
            Answer(0x0085_efc0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_f420,
        operations::tessaveloadgame_invoke_m_p_char_controller_map(Ptr, Ptr, u16)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0085_efc0])
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x10),
            Region(0, 0x64),
            Answer(0x0085_efc0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_0085f5a0() {
    Diff::new(entry!(
        0x0085_f5a0,
        operations::tessaveloadgame_invoke_m_p_havok_data_map(Ptr, Ptr, u16)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0085_efc0])
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x10),
            Region(0, 0x68),
            Answer(0x0085_efc0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00460110() {
    Diff::new(entry!(
        0x0046_0110,
        operations::tesdatahandler_invoke_form_list_clear(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0047_0470, &[Sample(1)])],
            &[Arguments(&[Bits(0xffff_fff0)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_4f60, operations::nav_mesh_array_get_nav_mesh_by_index(Ptr, Ptr, u32) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0046_4fc0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0042_fa20, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_05e0, operations::construct_form_array_base(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x18),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_2620,
        operations::tes_file_get_tes_form_no_ret(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Zero),
                Answer(0x0047_2bc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Zero),
                Answer(0x0047_2bc0, &[Bits(1)]),
                Answer(0x0047_20d0, &[Sample(3)]),
                Answer(0x0047_2d30, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_2660, operations::tes_file_get_tes_form(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x240), Zero),
                    Answer(0x0047_2bc0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x240), Bits(1)),
                    Answer(0x0048_6890, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x240), Zero),
                    Answer(0x0047_2bc0, &[Bits(1)]),
                    Answer(0x0047_20d0, &[Sample(3)]),
                    Answer(0x0047_26b0, &[Sample(4)]),
                    Answer(0x0048_6890, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_26b0, operations::tes_file_get_tes_chunk(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x25c),
                    Set32(Member(0, 0x258), Zero),
                    Answer(0x0047_2d30, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x25c),
                    Set32(Member(0, 0x258), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_27f0, operations::tes_file_get_chunk_data(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0047_2890, &[Sample(2)]),
                    Answer(0x0040_1680, &[Bits(1)]),
                    Answer(0x0040_1080, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0047_2890, &[Sample(2)]),
                    Answer(0x0040_1680, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_2840, operations::tes_file_get_chunk_data_ov2(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0047_2890, &[Sample(2)]),
                    Answer(0x0040_1680, &[Bits(1)]),
                    Answer(0x0040_7a90, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0047_2890, &[Sample(2)]),
                    Answer(0x0040_1680, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3660, operations::tesfile_test_form_header_size(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x240), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x248),
                    Set32(Member(0, 0x240), Zero),
                    Set32(Global(0x0118_7020), Zero),
                    Answer(0x0047_1840, &[Sample(3)]),
                    Answer(0x0047_21d0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_3f20,
        operations::tesfile_update_operator_new(u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_40b0), Zero),
                Set32(Global(0x011c_40b4), Sample(8)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0084_4700, &[Sample(5)]),
                Answer(0x0047_3d70, &[Zero]),
                Answer(0x0047_3d20, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_40b0), Bits(1)),
                Set32(Global(0x011c_40b4), Sample(8)),
                Answer(0x0084_4700, &[Sample(5)]),
                Answer(0x0047_3d70, &[Zero]),
                Answer(0x0047_3d20, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_40b0), Zero),
                Set32(Global(0x011c_40b4), Sample(8)),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0047_44d0, &[Sample(4)]),
                Answer(0x0084_4700, &[Sample(5)]),
                Answer(0x0047_3d70, &[Zero]),
                Answer(0x0047_3d20, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_40b0), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0047_44d0, &[Sample(4)]),
                Answer(0x0084_4700, &[Sample(5)]),
                Answer(0x0047_3d70, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0047_53d0, operations::bgs_destructible_object_form_is_destructible(Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0047_5400, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0047_5400, &[Bits(1)]),
                Answer(0x0047_5a00, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_8600,
        operations::bgsdestructibleobjectform_update_operator_new(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0047_51d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_8690,
        operations::bgsdestructibleobjectform_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0047_53a0, &[Sample(2)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_b470, operations::test_step(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe),
                    Set16(Member(0, 0xc), Bits(0x20)),
                    Answer(0x0047_b4b0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe),
                    Set16(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_c5d0, operations::update_free_node(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x3432_0000)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x0049_c6d0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 8),
                    Set32(Member(1, 0), Bits(0x3432_0000)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(0, 4), Bits(0x3432_0000)),
                    Answer(0x0049_c740, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(8, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), At(8)),
                    Answer(0x0055_9c90, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0055_9c90, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(4, 8),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0055_9c90, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4990, operations::clear(Ptr, u32)))
        .family(&FORMS)
        .goes_by_address(&[0x0062_a100])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0062_6870, &[Sample(2)]),
                    Answer(0x0062_a100, &[Sample(4)]),
                    Answer(0x004a_4a10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x0062_6870, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_004aa6f0() {
    Diff::new(entry!(
        0x004a_a6f0,
        operations::get_texture_use_invoke_p_form(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Set32(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 8),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x004a_a720, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_0de0, operations::destruct_3(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x004b_0e20, &[Sample(3)]),
                    Answer(0x004b_0aa0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_0eb0,
        operations::bs_clone_pools_invoke_step(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x004b_0e20, &[Sample(3)]),
                Answer(0x004b_0910, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_0ef0,
        operations::interlocked_decrement_invoke_step(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_19a0, &[Zero])],
            &[Arguments(&[Sample(0)]), Answer(0x0040_19a0, &[Bits(1)])],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0040_19a0, &[Zero]),
                Answer(0x004b_0f40, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_5950, operations::globalfunc_query_limit(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004b_5980, &[Bits(2)]),
                    Answer(0x004b_59c0, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x004b_5980, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_59f0, operations::globalfunc_query_in_order(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004b_5980, &[Bits(1)]),
                    Answer(0x004b_59c0, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x004b_5980, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_e2d0, operations::item_change_get_full_name(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Zero]),
                    Answer(0x0040_3df0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_3df0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                    Answer(0x0040_8da0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004c_0bf0, operations::inventorychanges_test_in_order(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004c_0c30, &[Bits(1)]),
                    Answer(0x004c_0c60, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x004c_0c30, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_85d0, operations::query_in_order_2(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004a_e750, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x004d_8610, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8630, operations::query_in_order_3(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Zero]),
                    Answer(0x004a_3a40, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x004d_8670, &[Sample(2)]),
                    Answer(0x004a_3a40, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_e4a0,
        operations::ini_pref_setting_collection_initialize_globals()
    ))
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011f_35a0), Bits(1))],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_35a0), Zero),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_35a0), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x004d_e530, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_ede0, operations::bgs_talking_activator_is_radio_station(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x16)]),
                    Answer(0x004f_edc0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_ee20, operations::bgstalkingactivator_test_activator_test_5113_d0(Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0)]), Answer(0x004f_edc0, &[Bits(1)]), Answer(0x0051_13d0, &[Sample(2)])], &[Arguments(&[Sample(0)]), Answer(0x004f_edc0, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x004f_ee60, operations::bgstalkingactivator_test_form_type(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x16)]),
                    Answer(0x004f_edc0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x16)]),
                    Answer(0x004f_edc0, &[Bits(1)]),
                    Answer(0x004f_ee20, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0050_1270, operations::bgs_terminal_get_hack_mini_game_value(Ptr, u32) -> i32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0050_11a0, &[Bits(0x3fff_fffd)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x0050_11a0, &[Bits(0x7fff_fffc)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_1a80,
        operations::bgsterminal_invoke_extra_data(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0xa5),
                Set8(Member(0, 0xa4), Zero),
                Answer(0x0050_15d0, &[Zero]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_bf80, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(4)]),
                Region(0, 0xa5),
                Set8(Member(0, 0xa4), Zero),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_bf80, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005050d0() {
    Diff::new(entry!(
        0x0050_50d0,
        operations::initialize_data_construct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0050_5000, &[Bits(1)]),
                Answer(0x0043_c490, &[Sample(2)]),
                Answer(0x0040_1460, &[Sample(3), Sample(5), Sample(7)]),
                Answer(0x006a_b360, &[Sample(4)]),
                Answer(0x0050_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0050_5000, &[Zero]),
                Answer(0x0040_3d30, &[Sample(8), Sample(9), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_77c0, operations::tes_effect_shader_start_particle_shader(Ptr, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Sample(4)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1), Sample(4)]), Answer(0x00ba_68d0, &[Sample(5)]), Answer(0x0050_7060, &[Sample(6)]), Answer(0x00ba_6e00, &[Sample(7)])]], true).run().assert_same();
    Diff::new(entry!(
        0x0050_8f90,
        operations::tes_furniture_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0047_8be0, &[Sample(2)]),
                Answer(0x0050_9350, &[Sample(3)]),
                Answer(0x0048_4ab0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_a1d0, operations::tes_form_start_form(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_91d0, &[Sample(2)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x0050_a120, &[Sample(4)]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(0x0048_5680, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_91d0, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(0x0048_5680, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_91d0, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(0x0050_a120, &[Sample(7)]),
                    Answer(0x0048_5680, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_cf20, operations::tes_object_ligh_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xbc),
                    Set32(Member(0, 0xa8), Bits(2)),
                    Set32(Member(0, 0xb8), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_a520, &[Sample(2)]),
                    Answer(0x0048_cca0, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0048_7010, &[Sample(6)]),
                    Answer(0x0048_e370, &[Sample(7)]),
                    Answer(0x0047_a240, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(12)]),
                    Answer(0x0048_5910, &[Sample(16)]),
                    Answer(0x0048_5680, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xbc),
                    Set32(Member(0, 0xa8), Zero),
                    Set32(Member(0, 0xb8), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_a520, &[Sample(2)]),
                    Answer(0x0048_cca0, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(12)]),
                    Answer(0x0048_5910, &[Sample(16)]),
                    Answer(0x0048_5680, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xbc),
                    Set32(Member(0, 0xa8), Zero),
                    Set32(Member(0, 0xb8), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_a520, &[Sample(2)]),
                    Answer(0x0048_cca0, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x0069_3dc0, &[Sample(11)]),
                    Answer(0x0048_5e20, &[Sample(12)]),
                    Answer(0x0048_5910, &[Sample(16)]),
                    Answer(0x0048_5680, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xbc),
                    Set32(Member(0, 0xa8), Zero),
                    Set32(Member(0, 0xb8), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_a520, &[Sample(2)]),
                    Answer(0x0048_cca0, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(12)]),
                    Answer(0x0069_3dc0, &[Sample(14)]),
                    Answer(0x0048_5910, &[Sample(16)]),
                    Answer(0x0048_5680, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xbc),
                    Region(17, 0x10),
                    Set32(Member(0, 0xa8), Zero),
                    Set32(Member(0, 0xb8), At(17)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_a520, &[Sample(2)]),
                    Answer(0x0048_cca0, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(12)]),
                    Answer(0x0048_5910, &[Sample(16), Sample(19)]),
                    Answer(0x0048_5680, &[Sample(20)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_7630, operations::query_object_proxy(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x0051_7670, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9230, operations::clear_2(Ptr, u32, u8)))
        .with_paths(
            &[
                &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0x10)],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1), Zero]),
                    Answer(0x0051_9270, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_d080,
        operations::tesobjecttree_initialize_billboard_flags_offset(Ptr, u8, u16)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0, 0xae)],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0xae)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_f590,
        operations::tesobjectweap_clear_data(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x130)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x130)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_7a00, operations::bgs_world_location_is_location_loaded(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0052_7900, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x0052_7900, &[Bits(1)]),
                    Answer(0x0045_11e0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_7ba0,
        operations::bgs_world_location_load_game(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0086_4980, &[Sample(2)]),
                Answer(0x0086_48a0, &[Sample(3)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x0052_7b20, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0086_4980, &[Sample(2)]),
                Answer(0x0086_48a0, &[Sample(3)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x0052_7b20, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_1b00, operations::tes_weather_init_item(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0058_20a0, &[Sample(2)]),
                    Answer(0x0048_4ab0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b6c0, operations::invoke_setter(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Answer(0x0058_b630, &[Zero, Sample(4)]),
                    Answer(0x0048_6b80, &[Sample(6)]),
                    Answer(0x0061_bdc0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Answer(0x0058_b630, &[Bits(1), Sample(4)]),
                    Answer(0x008d_7dc0, &[Sample(5)]),
                    Answer(0x0048_6b80, &[Sample(6)]),
                    Answer(0x0061_bdc0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_6ab0,
        operations::bgs_entry_point_function_data_leveled_list_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(2, 0x10),
                Set32(Member(0, 4), At(2)),
                Answer(0x005e_6250, &[Sample(1)]),
                Answer(0x0048_5910, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x005e_6250, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_6e50,
        operations::bgs_entry_point_function_data_activate_choice_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x005e_6250, &[Sample(1)]),
                Answer(0x00ec_6130, &[Zero]),
                Answer(0x0048_5950, &[Sample(7)]),
                Answer(0x0041_3f40, &[Sample(8)]),
                Answer(0x005a_be00, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Set32(Member(0, 4), Zero),
                Answer(0x005e_6250, &[Sample(1)]),
                Answer(0x0048_5950, &[Sample(7)]),
                Answer(0x0041_3f40, &[Sample(8)]),
                Answer(0x005a_be00, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x005e_6250, &[Sample(1)]),
                Answer(0x00ec_6130, &[Bits(1)]),
                Answer(0x0044_a670, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x0048_5950, &[Sample(7)]),
                Answer(0x0041_3f40, &[Sample(8)]),
                Answer(0x005a_be00, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9130,
        operations::bgsnote_update_p_note_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x70),
                Answer(0x005e_8d40, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_8d40, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005e9270() {
    Diff::new(entry!(
        0x005e_9270,
        operations::bgsnote_update_limit(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x70),
                Answer(0x005e_8d40, &[Bits(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_8d40, &[Bits(0x8000_0003)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_92a0, operations::bgs_note_get_note_speaker(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x74),
                    Answer(0x005e_8d40, &[Bits(3)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x005e_8d40, &[Bits(0x8000_0003)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_92d0,
        operations::bgsnote_update_limit_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x74),
                Answer(0x005e_8d40, &[Bits(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_8d40, &[Bits(0x8000_0003)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9a70,
        operations::bgs_quest_perk_entry_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 8), At(2)),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x005e_9690, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x005e_9690, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0050_3210, &[Sample(5)]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x005e_9690, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x0050_3210, &[Sample(8)]),
                Answer(0x005e_9690, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9dd0,
        operations::bgs_ability_perk_entry_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 8), At(2)),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0048_5910, &[Sample(4)]),
                Answer(0x005e_9690, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x005e_9690, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_6e20, operations::tesclass_test_is_valid_skill(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005f_6dd0, &[Sample(1)]),
                    Answer(0x0047_f060, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005f_6dd0, &[Sample(1)]),
                    Answer(0x0047_f060, &[Zero]),
                    Answer(0x005f_6df0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_7b80, operations::tescreature_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x15d),
                    Set32(Member(0, 0x128), Zero),
                    Answer(0x0046_1580, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x15d),
                    Answer(0x0046_1580, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x15d),
                    Set32(Member(0, 0x128), Bits(0x8000_0000)),
                    Answer(0x0046_1580, &[Bits(0x80)]),
                    Answer(0x005f_7bf0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_9140,
        operations::tescreature_update_form_flags_test(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x12c),
                Set32(Member(0, 0x128), Zero),
                Answer(0x0046_1580, &[Bits(1)]),
                Answer(0x0047_dd50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x12c),
                Set32(Member(0, 0x128), Zero),
                Answer(0x0046_1580, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x0046_1580, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x12c),
                Set32(Member(0, 0x128), Bits(0x8000_0000)),
                Answer(0x0046_1580, &[Bits(0x80)]),
                Answer(0x005f_7bf0, &[Sample(4)]),
                Answer(0x0047_dd50, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_c3a0,
        operations::copy_eyes_from_form(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005f_c4d0, &[Sample(4)]),
                Answer(0x005f_c4f0, &[Sample(5)]),
                Answer(0x005f_c530, &[Sample(6)]),
                Answer(0x005f_c550, &[Sample(7)]),
                Answer(0x005f_c590, &[Sample(8)]),
                Answer(0x005f_c5b0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_f560,
        operations::invoke_set_idle_previous(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x005f_f4d0, &[Zero, Sample(4)]),
                Answer(0x0048_6b80, &[Sample(6)]),
                Answer(0x0061_bdc0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x005f_f4d0, &[Bits(1), Sample(4)]),
                Answer(0x0067_3400, &[Sample(5)]),
                Answer(0x0048_6b80, &[Sample(6)]),
                Answer(0x0061_bdc0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_f5d0, operations::invoke_offset(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[Arguments(&[Bits(0x3430_0000), Zero])],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x005f_f520, &[Sample(3)]),
                    Answer(0x005f_f560, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_41d0, operations::tesnpc_get_race_height(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_c110, &[Bits(1)]),
                    Answer(0x005f_0cc0, &[Sample(2)]),
                    Answer(0x0060_4210, &[Sample(3)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x004a_c110, &[Zero])],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6a60, operations::query_in_order_7(Ptr, i32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0061_6a20, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0061_6a40, &[Sample(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6f40, operations::tesresponse_test_form_type(Ptr, Ptr, u32, u32, u32, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Zero, Sample(2), Sample(3), Sample(4), Sample(5)])], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(1,0x24), Answer(0x0040_1170, &[Bits(0x8000_002c)])], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(1,0x24), Answer(0x0040_1170, &[Bits(0x16)]), Answer(0x0061_6fa0, &[Sample(8)])], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(1,0x24), Answer(0x0040_1170, &[Bits(0x2a)]), Answer(0x0061_6fa0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x0061_7530, operations::tes_response_load(Ptr, Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0047_26b0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0047_26b0, &[Bits(0x5444_5254)]),
                    Answer(0x0047_2890, &[Sample(3)]),
                    Answer(0x0040_1680, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0047_26b0, &[Bits(0x5444_5254)]),
                    Answer(0x0047_2890, &[Sample(3)]),
                    Answer(0x0040_1680, &[Bits(1)]),
                    Answer(0x0061_6c70, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_cc60,
        operations::testopicinfo_update(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0061_cc90, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0067f220() {
    Diff::new(entry!(0x0067_f220, operations::packagelocation_test_form_type_byte(Ptr, Ptr, u32, Ptr) -> bool)).family(&LEAVES).goes_by_address(&[0x0067_f2a0]).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), At(3)]), Region(0,12), Set32(Member(0,0), Zero), Region(3,1), Set32(Member(0,8), Zero)], &[Arguments(&[At(0), Sample(1), Sample(2), At(3)]), Region(0,12), Set32(Member(0,0), Zero), Region(3,1), Region(5,0x24), Set32(Member(0,8), At(5)), Answer(0x0040_1170, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), At(3)]), Region(0,12), Set32(Member(0,0), Zero), Region(3,1), Region(5,0x24), Set32(Member(0,8), At(5)), Answer(0x0040_1170, &[Bits(0x15)]), Answer(0x0062_ddb0, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), At(3)]), Region(0,12), Set32(Member(0,0), Zero), Region(3,1), Region(5,0x24), Set32(Member(0,8), At(5)), Answer(0x0040_1170, &[Bits(0x15)]), Answer(0x0062_ddb0, &[Bits(1)]), Answer(0x0062_df20, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0085_6c70,
        operations::tes_save_load_game_remove_changes(Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0085_51f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2)]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_98d0,
        operations::tessaveloadgame_invoke_log_error(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(3, 4),
                Answer(0x0085_5100, &[At(3)]),
                Answer(0x005b_5e40, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0085_5100, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0085_a290,
        operations::tessaveloadgame_invoke_lookup_form(Ptr, u32)
    ))
    .goes_by_address(&[0x0085_5220])
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0048_39c0, &[Bits(1)]),
                Answer(0x0085_a2e0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0048_39c0, &[Zero]),
                Answer(0x0085_5220, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0086_2370, operations::tessaveloadgame_query_m_i_next_save_number(Ptr) -> u32),
    )
    .goes_by_address(&[0x0086_22a0])
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Zero),
                Answer(0x0086_22a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00472f60() {
    Diff::new(entry!(
        0x0047_2f60,
        operations::tes_file_load_form(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0047_2660, &[Sample(2)]),
                Answer(0x004f_15a0, &[Sample(3)]),
                Answer(0x0052_24a0, &[Sample(4)]),
                Answer(0x0040_77c0, &[Bits(1)]),
                Answer(0x0040_3550, &[Sample(6)]),
                Answer(0x008d_8ac0, &[Sample(8)]),
                Slot(1, 0x128, &[Sample(9)]),
                Answer(0x0048_4f50, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0047_2660, &[Sample(2)]),
                Answer(0x004f_15a0, &[Sample(3)]),
                Answer(0x0052_24a0, &[Sample(4)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_3550, &[Sample(7)]),
                Answer(0x008d_8ac0, &[Sample(8)]),
                Slot(1, 0x128, &[Sample(9)]),
                Answer(0x0048_4f50, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_2df0, operations::tes_description_compare_component(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                    Answer(0x0048_2d30, &[Bits(0x4000_0000), Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                    Answer(0x0048_2d30, &[Zero, Bits(2), Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                    Answer(0x0048_2d30, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_2d30, &[Zero, Bits(0x4000_0000), Zero, Zero]),
                    Slot(2, 0x10, &[Sample(7)]),
                    Answer(0x0040_8a80, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0049_f990,
        operations::update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0049_f8f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0049_f8f0, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_8090, operations::bgssceneinfo_get_offset_2(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Region(1, 4),
                Set32(Member(0, 0xb8), At(1)),
                Slot(1, 0x90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_9e00,
        operations::bgssceneinfo_construct_4(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x004a_9ab0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x004a_9ab0, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_e420,
        operations::setting_t_ini_pref_setting_collection_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Region(2, 4),
            Answer(0x004d_e490, &[At(2)]),
            Slot(2, 8, &[Sample(3)]),
            Answer(0x0040_4950, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_de40, operations::check_projectile_and_actor(Ptr, u32, u32, u8, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00ec_43fb, &[Zero, Bits(1)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00ec_43fb, &[Bits(4), Bits(1)]), Answer(0x0041_81e0, &[Sample(8), Sample(12)]), Answer(0x004f_df20, &[Bits(1)]), Answer(0x0044_4d00, &[Bits(1)]), Answer(0x004f_df40, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00ec_43fb, &[Bits(4), Bits(1)]), Answer(0x0041_81e0, &[Sample(8), Sample(12)]), Answer(0x004f_df20, &[Zero]), Answer(0x004f_df40, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(7,4), Answer(0x00ec_43fb, &[Bits(4), At(7)]), Answer(0x0041_81e0, &[Sample(8), Sample(12)]), Answer(0x004f_df20, &[Bits(0x80)]), Answer(0x0044_4d00, &[Zero]), Slot(7,0x320, &[Zero]), Answer(0x004f_df40, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(7,4), Answer(0x00ec_43fb, &[Bits(4), At(7)]), Answer(0x0041_81e0, &[Sample(8)]), Answer(0x004f_df20, &[Bits(0x80)]), Answer(0x0044_4d00, &[Zero]), Slot(7,0x320, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00ec_43fb, &[Bits(4), Bits(0x3437_0000)]), Answer(0x0041_81e0, &[Sample(8), Sample(12)]), Answer(0x004f_df20, &[Bits(0x80)]), Answer(0x0044_4d00, &[Bits(0x80)]), Answer(0x004f_df40, &[Bits(1)]), Answer(0x0050_f670, &[Sample(14)])]], false).run().assert_same();
    Diff::new(entry!(
        0x005e_9190,
        operations::bgsnote_invoke_limit(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x70),
                Region(3, 4),
                Set32(Member(0, 0x6c), At(3)),
                Answer(0x005e_8d40, &[Bits(2)]),
                Slot(3, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_8d40, &[Bits(0x8000_0002)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9200,
        operations::bgsnote_invoke_p_note_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x70),
                Region(3, 4),
                Set32(Member(0, 0x6c), At(3)),
                Answer(0x005e_8d40, &[Bits(1)]),
                Slot(3, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_8d40, &[Bits(0x8000_0001)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_a230,
        operations::bgs_entry_point_perk_entry_clear_data(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_a2c0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(3, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), At(3)),
                Slot(3, 0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_c5d0,
        operations::player_character_update_quest_test(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(8)),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Bits(1)]),
                Answer(0x005e_c330, &[Sample(10)]),
                Answer(0x0077_a5b0, &[Sample(11)]),
                Answer(0x005e_c6e0, &[Bits(1)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x81)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x81)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Zero]),
                Answer(0x0060_c9c0, &[Sample(6)]),
                Answer(0x005c_bb50, &[Bits(4)]),
                Answer(0x005e_c330, &[Sample(10)]),
                Answer(0x0077_a5b0, &[Sample(11)]),
                Answer(0x005e_c6e0, &[Bits(1)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Zero]),
                Answer(0x0060_c9c0, &[Sample(6)]),
                Answer(0x005c_bb50, &[Zero]),
                Answer(0x0095_29d0, &[Sample(9)]),
                Answer(0x005e_c330, &[Sample(10)]),
                Answer(0x0077_a5b0, &[Sample(11)]),
                Answer(0x005e_c6e0, &[Bits(1)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Zero]),
                Answer(0x0060_c9c0, &[Sample(6)]),
                Answer(0x005c_bb50, &[Zero]),
                Answer(0x0095_29d0, &[Sample(9)]),
                Answer(0x005e_c330, &[Sample(10)]),
                Answer(0x0077_a5b0, &[Sample(11)]),
                Answer(0x005e_c6e0, &[Zero]),
                Answer(0x0077_a480, &[Sample(13)]),
                Answer(0x005e_c700, &[Sample(14)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Set32(Global(0x011d_ea3c), Sample(7)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0095_2a20, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(2, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x0044_edb0, &[At(2)]),
                Slot(2, 0x48, &[Sample(3)]),
                Answer(0x0059_e400, &[Zero]),
                Answer(0x005e_c330, &[Sample(17)]),
                Answer(0x0077_a5b0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_4400,
        operations::bs_simple_array_construct_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0064_4490, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xe000_0000), Bits(0xc000_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0064_4490, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_8bc0, operations::gameplayformulas_query_combine_first(u32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x28, &[Sample(1)]),
                Slot(0, 0x1c, &[Sample(2)]),
                Answer(0x004a_8f20, &[Sample(3)]),
                Answer(0x0064_8c10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_a240, operations::tessaveloadgame_query_create_form_of_type(Ptr, u32, u8) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Region(4,4), Answer(0x0085_a290, &[Sample(3)]), Answer(0x0067_0b90, &[At(4)]), Slot(4,0x128, &[Sample(5)])]], false).run().assert_same();
}
