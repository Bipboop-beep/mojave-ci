use super::*;
use engine_typed::main_unit::{components, MAIN};

#[test]
fn queries_from_0082d6a0() {
    Diff::new(entry!(0x0082_d6a0, components::falloutaudio_get_step(Ptr, u32) -> u16))
        .family(&MAIN)
        .with_paths(&[&[Arguments(&[At(0), Bits(8)]), Region(0, 0x62)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_6da0, components::appmemory_get(Ptr, u32) -> u32))
        .family(&MAIN)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x54),
                Region(2, 0x14),
                Region(3, 0xc),
                Set32(Member(0, 0x50), At(2)),
                Set32(Member(2, 0x10), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_6dc0, components::appmemory_query(Ptr, u32) -> u32))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x54),
                Region(2, 0x14),
                Set32(Member(0, 0x50), At(2)),
                Answer(0x0044_2530, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_6de0, components::appmemory_query_2(Ptr, u32) -> u32))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x54),
                Region(2, 0x14),
                Set32(Member(0, 0x50), At(2)),
                Answer(0x0044_24c0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6de6, components::d3dxmath_query_import_slot(u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)]), Answer(0x00fd_f3d0, &[Sample(8)])]], false).run().assert_same();
}

#[test]
fn slots_from_0082f310() {
    Diff::new(entry!(0x0082_f310, components::update_step(Ptr, u32, i32) -> u32))
        .family(&MAIN)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1), Bits(0x8000_0005)])],
                &[
                    Arguments(&[At(0), Bits(1), Bits(0x4000_0005)]),
                    Region(0, 0x130),
                    Set32(Member(0, 0x12c), Bits(0x6000_0000)),
                    Set32(Member(0, 0x108), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1), Bits(0x4000_0005)]),
                    Region(0, 0x130),
                    Set32(Member(0, 0x12c), Bits(0xe000_0000)),
                ],
                &[
                    Arguments(&[At(0), Bits(1), Bits(0x4800_1100)]),
                    Region(0, 0x130),
                    Set32(Member(0, 0x12c), Bits(0x4800_1100)),
                    Set32(Member(0, 0x128), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x5200_0001), Bits(0x4800_1100)]),
                    Region(0, 0x130),
                    Set32(Member(0, 0x12c), Bits(0x4800_1100)),
                    Set32(Member(0, 0x128), Bits(0x5280_0000)),
                    Set32(Member(0, 0x108), Bits(0x0004_0000)),
                    Answer(0x0089_05f0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x5200_0001), Bits(0x4800_1100)]),
                    Region(0, 0x138),
                    Region(5, 4),
                    Set32(Member(0, 0x12c), Bits(0x4800_1100)),
                    Set32(Member(0, 0x128), Bits(0x5280_0000)),
                    Set32(Member(0, 0x108), At(5)),
                    Set32(Global(0x010a_2480), Sample(9)),
                    Answer(0x0089_05f0, &[Bits(0x80)]),
                    Slot(5, 0x14, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_a2a0, components::int_seen_data_get_save_size(Ptr, u8) -> u16))
        .family(&MAIN)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                    Answer(0x0087_a030, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                    Answer(0x0087_a030, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Region(3, 4),
                    Set32(Member(0, 0x28), At(3)),
                    Answer(0x0087_a030, &[Sample(2)]),
                    Slot(3, 8, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_008411c0() {
    Diff::new(entry!(0x0084_11c0, components::bgs_reconstruct_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_11f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_11f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_1370, components::bgs_reconstruct_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_13a0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_13a0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_16f0, components::bgs_reconstruct_cell_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_1720, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_1720, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_1a30, components::bgs_reconstruct_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_1a60, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_1a60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_1ed0, components::bgs_reconstruct_world_spaces_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_1f00, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_1f00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_21c0, components::bgs_reconstruct_forms_in_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_21f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_21f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_31f0, components::bgs_offset_data_array_destruct(Ptr, u32) -> Ptr))
        .family(&MAIN)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0084_3220, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0084_3220, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4180, components::ni_t_map_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4470, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4470, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_41b0, components::ni_t_map_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4600, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4600, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_41e0, components::ni_t_map_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_47e0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_47e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4210, components::ni_t_map_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_48e0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_48e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4240, components::ni_t_map_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_49e0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_49e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4270, components::ni_t_map_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4e20, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4e20, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_50b0, components::ni_t_map_base_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_44d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_44d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_50e0, components::ni_t_map_base_forms_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4660, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4660, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_5110, components::ni_t_map_base_cells_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4840, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4840, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_00845140() {
    Diff::new(entry!(0x0084_5140, components::ni_t_map_base_sub_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4940, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4940, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_5170, components::ni_t_map_base_cell_blocks_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4a40, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4a40, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_51a0, components::bs_simple_array_form_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4ac0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4ac0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_51d0, components::ni_t_map_base_file_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4e80, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4e80, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_5200, components::bs_simple_array_offset_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0084_4fa0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0084_4fa0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0086_8d10,
        components::garbage_collector_clear_temp_effects()
    ))
    .family(&MAIN)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(1)),
                Answer(0x0065_8930, &[Bits(1)]),
                Answer(0x0086_8250, &[Zero]),
            ],
            &[Arguments(&[]), Answer(0x0065_8930, &[Zero])],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(1)),
                Answer(0x0065_8930, &[Bits(1)]),
                Answer(0x0086_8250, &[Bits(1)]),
                Answer(0x0086_7f50, &[Sample(3)]),
                Answer(0x004d_ffa0, &[Sample(4)]),
                Answer(0x004a_af10, &[Sample(5)]),
                Answer(0x0086_7f80, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_008442a0() {
    Diff::new(entry!(0x0084_42a0, components::bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Answer(0x00aa_1070, &[Sample(5)]), Answer(0x0040_3d30, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4870, components::bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Answer(0x00aa_1070, &[Sample(5)]), Answer(0x0040_3d30, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4970, components::bgsreconstructformsinallfilesmap_construct_3(Ptr, u32) -> Ptr)).family(&MAIN).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Answer(0x00aa_1070, &[Sample(5)]), Answer(0x0040_3d30, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4eb0, components::bgsreconstructformsinallfilesmap_update_array_next_index(Ptr, u32) -> u32)).family(&MAIN).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,8), Region(1,8), Region(3,0x18), Set32(Member(0,4),At(3)), Answer(0x0084_5460, &[Bits(2)]), Answer(0x0084_5300, &[Sample(4)])]], false).run().assert_same();
}
