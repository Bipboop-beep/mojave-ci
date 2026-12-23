use super::*;
use engine_typed::main_unit::{operations, MAIN};

#[test]
fn writes_from_00802bf0() {
    Diff::new(entry!(
        0x0080_2bf0,
        operations::debugtextmanager_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0080_2c50, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_ee80, operations::falloutaudio_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0082_eee0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_ef50, operations::falloutaudio_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0082_efb0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_f520, operations::construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0082_f1b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_b6b0, operations::impactmixer_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0083_b710, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_1190, operations::bgs_reconstruct_forms_map_constructor(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0084_4040, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_1340, operations::bgs_reconstruct_cells_map_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0084_4070, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0084_16c0, operations::bgs_reconstruct_cell_sub_blocks_map_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_40a0, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_19f0, operations::bgs_reconstruct_cell_blocks_map_constructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x15), Answer(0x0084_40d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0084_1ea0, operations::bgs_reconstruct_world_spaces_map_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_4100, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0084_2180, operations::bgs_reconstruct_forms_in_file_map_constructor(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Answer(0x0084_4070, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_3190, operations::bgs_offset_data_array_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0084_4f00, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0084_33d0, operations::bgsreconstructformsinallfilesmap_constructor(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x34),
            Answer(0x0084_4130, &[Sample(1)]),
            Answer(0x0084_3470, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_34d0,
        operations::bgs_reconstruct_forms_in_all_files_map_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_35a0, &[Sample(2)]),
            Answer(0x0084_3540, &[Sample(3)]),
            Answer(0x0084_4e20, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_4040, operations::bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0084_42a0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_40d0, operations::bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0084_4870, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn writes_from_00844100() {
    Diff::new(entry!(0x0084_4100, operations::bgsreconstructformsinallfilesmap_construct_3(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0084_4970, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_4130, operations::bgsreconstructformsinallfilesmap_construct_4(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0084_4db0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn queries_from_0082f550() {
    Diff::new(entry!(0x0082_f550, operations::destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0082_f1f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_1fe0, operations::query_step(Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0083_1eb0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_1ff0, operations::query_step_2(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0083_1f10, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_2000, operations::query_step_3(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0083_1ee0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_3240,
        operations::bgsreconstructformsinallfilesmap_call_member_offset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0084_4ae0, &[Sample(1), Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_3470, operations::bgsreconstructformsinallfilesmap_query_offset_2(Ptr) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0)]), Answer(0x0084_4a90, &[Sample(1), Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0084_3540,
        operations::bgsreconstructformsinallfilesmap_call_member_offset_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0084_4ac0, &[Sample(1), Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_3be0,
        operations::bgsreconstructformsinallfilesmap_call_member_offset_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0084_4c20, &[Sample(2), Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00843270() {
    Diff::new(entry!(0x0084_3270, operations::bgsreconstructformsinallfilesmap_query_form_type(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,4), Region(2,4), Set32(Member(1,0),At(2)), Slot(2,0xf0, &[Bits(1)]), Answer(0x0084_4eb0, &[Sample(6)])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Region(2,4), Set32(Member(1,0),At(2)), Slot(2,0xf0, &[Zero]), Answer(0x0040_1170, &[Zero, Zero]), Answer(0x0084_4eb0, &[Sample(7)])]], false).run().assert_same();
}

#[test]
fn conditions_from_008432e0() {
    Diff::new(entry!(0x0084_32e0, operations::bgsreconstructformsinallfilesmap_query_offset(Ptr, u32) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0xc), Set32(Member(0,8),Bits(2)), Answer(0x0084_4160, &[Sample(3)])], &[Arguments(&[At(0), Bits(0x4000_0000)]), Region(0,0xc), Set32(Member(0,8),Bits(1)), Answer(0x0084_4160, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0087_a730, operations::test_queue_is_processing(Ptr) -> bool))
        .family(&MAIN)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0087_a770, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0087_a770, &[Zero]),
                    Answer(0x0054_3c30, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}
