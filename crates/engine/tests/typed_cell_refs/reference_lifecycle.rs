//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_core::{entry, Engine, Ptr, Ret};

use crate::snapshot;

const WORD: u32 = 4;
const DATA: u32 = 0x3430_0000;
const REGION_SIZE: u32 = 0x1_0000;
const TABLES: u32 = 0x3530_0000;
const METHODS: u32 = 0x3630_0000;
const MAX_SLOT: u32 = 0x1000;
const STRIDE: u32 = 0x9e37_79b9;
const PATHS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const SEEDS: &[u32] = &[0, 1, 0x80ff_0100, 0x1234_5679];
const FLOAT_BITS: &[u32] = &[
    0x8000_0000,
    0x3f80_0001,
    0x7f80_0000,
    0x7f80_1234,
    0xffc0_0001,
];
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

#[derive(Clone, Copy)]
enum Value {
    Zero,
    Bits(u32),
    At(u32),
    Sample(u32),
}
use Value::*;
fn base(id: u32) -> u32 {
    DATA + REGION_SIZE * id
}
impl Value {
    fn resolve(self, seed: u32) -> u32 {
        match self {
            Zero => 0,
            Bits(word) => word,
            At(id) => base(id),
            Sample(index) => seed.wrapping_add(index.wrapping_mul(STRIDE)),
        }
    }
}
#[derive(Clone, Copy)]
enum Location {
    Global(u32),
    Member(u32, u32),
}
use Location::*;
impl Location {
    fn addr(self) -> u32 {
        match self {
            Global(a) => a,
            Member(index, offset) => base(index) + offset,
        }
    }
}
#[derive(Clone, Copy)]
enum Setup {
    Arguments(&'static [Value]),
    Region(u32, u32),
    Set8(Location, Value),
    Set32(Location, Value),
    Answer(u32, &'static [Value]),
    Slot(u32, u32, &'static [Value]),
}
use Setup::*;

fn regions(e: &mut Engine, steps: &[Setup], seed: u32) -> Vec<(u32, u32)> {
    let mut allocations = Vec::new();
    for &step in steps {
        match step {
            Region(index, bytes) => {
                let extent = bytes.next_multiple_of(WORD);
                let object = base(index);
                e.map(object, extent);
                for offset in (0..extent).step_by(WORD as usize) {
                    e.mem
                        .set_u32(object + offset, Sample(index + offset / WORD).resolve(seed));
                }
                allocations.push((object, extent));
            }
            Set8(Global(at), _) | Set32(Global(at), _) => {
                e.map(at, WORD);
                allocations.push((at, WORD));
            }
            _ => {}
        }
    }
    allocations
}

fn reply(e: &mut Engine, addr: u32, values: &'static [Value], regions: &[(u32, u32)], seed: u32) {
    let observed = regions.to_vec();
    let count = e.mem.alloc(WORD);
    e.mem.set_u32(count, 0);
    e.register_double(addr, move |e, _| {
        snapshot::witness(e, &observed);
        let index = e.mem.u32(count);
        e.mem.set_u32(count, index + 1);
        let eax = values[index as usize].resolve(seed);
        Ret {
            eax,
            edx: !eax,
            st0: f64::from(f32::from_bits(eax)),
        }
    });
}

fn world(e: &mut Engine, steps: &[Setup], seed: u32) -> Vec<u32> {
    let regions = regions(e, steps, seed);
    let mut args = Vec::new();
    for &step in steps {
        match step {
            Arguments(values) => args.extend(values.iter().map(|v| v.resolve(seed))),
            Region(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(), v.resolve(seed).to_le_bytes()[0]),
            Set32(at, v) => e.mem.set_u32(at.addr(), v.resolve(seed)),
            Answer(target, results) => reply(e, target, results, &regions, seed),
            Slot(id, slot, results) => {
                let object = base(id);
                let table = TABLES + id * REGION_SIZE;
                let target = METHODS + id * REGION_SIZE + slot;
                e.map(table, MAX_SLOT + WORD);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + slot, target);
                reply(e, target, results, &regions, seed);
            }
        }
    }
    args
}

trait BranchDiff {
    fn with_paths(self, paths: &'static [&'static [Setup]], float: bool) -> Self;
}
impl BranchDiff for Diff {
    fn with_paths(self, paths: &'static [&'static [Setup]], float: bool) -> Self {
        let d = if float {
            self.control_words(ROUNDING_BY_THREAD)
        } else {
            self
        };
        let targets: Vec<u32> = paths
            .iter()
            .flat_map(|steps| {
                steps.iter().filter_map(|s| {
                    if let Answer(target, _) = s {
                        Some(*target)
                    } else {
                        None
                    }
                })
            })
            .collect();
        d.goes_by_address(&targets)
            .inputs(&[
                Input::Of(&PATHS[..paths.len()]),
                Input::Of(if float { FLOAT_BITS } else { SEEDS }),
            ])
            .setup(move |e, c| world(e, paths[c.word(0) as usize], c.word(1)))
    }
}

use engine_typed::cell_refs::{reference_lifecycle, CELL_REFS};

#[test]
fn extra_saved_animation_delete_buffer_paths() {
    Diff::new(entry!(
        0x0043_5c10,
        reference_lifecycle::extra_saved_animation_delete_buffer(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Answer(0x008c_71b0, &[Sample(2)]),
            Answer(0x0043_5b20, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_tree_model_run_paths() {
    Diff::new(entry!(
        0x0043_da00,
        reference_lifecycle::queued_tree_model_run(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x50),
            Set32(Global(0x011d_5c48), Sample(2)),
            Answer(0x0040_4eb0, &[Sample(1)]),
            Answer(0x0066_4f50, &[Sample(5)]),
            Answer(0x0066_5b80, &[Sample(6)]),
            Answer(0x0040_4ee0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_offset_paths() {
    Diff::new(entry!(0x0043_e750, reference_lifecycle::modelloader_get_offset(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x30)]], false)
        .run()
        .assert_same();
}

#[test]
fn queued_file_destruct_paths() {
    Diff::new(entry!(
        0x0043_f080,
        reference_lifecycle::queued_file_destruct(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00ec_5fce, &[Sample(1), Sample(2), Sample(3)]),
            Answer(0x00c3_c620, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_task_pointer_construct_paths() {
    Diff::new(entry!(
        0x0044_0710,
        reference_lifecycle::modelloader_invoke_task_pointer_construct(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x20),
            Answer(0x0052_8cb0, &[Sample(2)]),
            Answer(0x0044_9240, &[Sample(4)]),
            Answer(0x0044_cbf0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_task_pointer_construct_2_paths() {
    Diff::new(entry!(
        0x0044_2580,
        reference_lifecycle::modelloader_invoke_task_pointer_construct_2(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x3c),
            Answer(0x0052_8cb0, &[Sample(2)]),
            Answer(0x0044_9240, &[Sample(4)]),
            Answer(0x0044_cbf0, &[Sample(5)]),
            Answer(0x0044_2600, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_invoke_setting_lod_fade_out_mult_items_paths() {
    Diff::new(entry!(
        0x0045_06b0,
        reference_lifecycle::tes_invoke_setting_lod_fade_out_mult_items()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 4),
            Region(3, 4),
            Region(6, 4),
            Answer(0x0040_3e20, &[At(0), At(3), At(6)]),
            Answer(
                0x0045_04f0,
                &[
                    Sample(2),
                    Sample(5),
                    Sample(8),
                    Sample(9),
                    Sample(10),
                    Sample(11),
                    Sample(12),
                    Sample(13),
                ],
            ),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bipedanim_address_of_bones_offset_paths() {
    Diff::new(entry!(0x004a_b230, reference_lifecycle::bipedanim_address_of_bones_offset(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
}

#[test]
fn ragdolldata_invoke_float_swap_paths() {
    Diff::new(entry!(
        0x004d_9280,
        reference_lifecycle::ragdolldata_invoke_float_swap(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
                &[
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn coord_data_construct_paths() {
    Diff::new(entry!(0x0053_a510, reference_lifecycle::coord_data_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_invoke_scale_vector_paths() {
    Diff::new(entry!(
        0x0055_4720,
        reference_lifecycle::tesobjectcell_invoke_scale_vector(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_3e00, &[Sample(2)]),
            Answer(0x00c9_a1f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_call_member_queued_attach_destruct_paths() {
    Diff::new(entry!(
        0x0055_a040,
        reference_lifecycle::tesobjectcell_call_member_queued_attach_destruct(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0055_a0c0, &[Sample(2)]),
            Answer(0x0055_9900, &[Sample(3)]),
            Answer(0x0062_08d0, &[Sample(4)]),
            Answer(0x0055_a1e0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn biped_anim_get_parent_bone_paths() {
    Diff::new(
        entry!(0x00ba_87e0, reference_lifecycle::biped_anim_get_parent_bone(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0, 0x1c)]], false)
    .run()
    .assert_same();
}

#[test]
fn extradataobjects_construct_paths() {
    Diff::new(
        entry!(0x0043_7510, reference_lifecycle::extradataobjects_construct(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(1, 8),
                Answer(0x0040_ec80, &[Sample(2)]),
                Answer(0x0040_1000, &[At(1)]),
                Answer(0x0096_a2d0, &[Sample(3)]),
                Answer(0x005a_e3d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn extra_follower_swim_breadcrumbs_extra_follower_swim_breadcrumbs_paths() {
    Diff::new(entry!(0x0043_7c40, reference_lifecycle::extra_follower_swim_breadcrumbs_extra_follower_swim_breadcrumbs(Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x20), Set32(Global(0x011f_426c),Sample(4)), Set32(Global(0x011f_4270),Sample(6)), Set32(Global(0x011f_4274),Sample(8)), Answer(0x0040_ec80, &[Sample(1)]), Answer(0x0096_a2d0, &[Sample(11)])]], false).run().assert_same();
}

#[test]
fn multi_bound_marker_data_construct_paths() {
    Diff::new(
        entry!(0x0043_8f50, reference_lifecycle::multi_bound_marker_data_construct(Ptr) -> Ptr),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Set32(Global(0x011c_3ae4), Sample(1)),
            Set32(Global(0x011c_3ae8), Sample(3)),
            Set32(Global(0x011c_3aec), Sample(5)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn door_teleport_data_load_game_paths() {
    Diff::new(entry!(
        0x0043_a9a0,
        reference_lifecycle::door_teleport_data_load_game(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x011d_e45c), Sample(1)),
            Answer(0x0085_79e0, &[Sample(2), Sample(3)]),
            Answer(0x0085_7aa0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_initialize_2_paths() {
    Diff::new(
        entry!(0x0043_baf0, reference_lifecycle::modelloader_initialize_2(Ptr, u32, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xe),
            Set32(Global(0x011c_3b3c), Sample(8)),
            Answer(0x0044_a670, &[Sample(4)]),
            Answer(0x0040_1000, &[Sample(5)]),
            Answer(0x0040_6d30, &[Sample(6)]),
            Answer(0x0044_8330, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_construct_paths() {
    Diff::new(
        entry!(0x0043_bd10, reference_lifecycle::modelloader_construct(Ptr, u32, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x35),
            Answer(0x00c3_ce60, &[Sample(3)]),
            Answer(0x0063_3c90, &[Sample(5)]),
            Answer(0x00af_4200, &[Sample(7)]),
            Answer(0x00c3_cee0, &[Sample(8)]),
            Answer(0x00c3_cf60, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_file_construct_paths() {
    Diff::new(
        entry!(0x0043_ef10, reference_lifecycle::queued_file_construct(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x121),
            Answer(0x00c3_c590, &[Sample(4)]),
            Answer(0x00ec_782f, &[Sample(7), Sample(8), Sample(9)]),
            Answer(0x0043_f010, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_initialize_count_paths() {
    Diff::new(entry!(
        0x0043_fa80,
        reference_lifecycle::modelloader_initialize_count(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x24), Region(0, 0x58)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn setting_collection_list_setting_remove_paths() {
    Diff::new(entry!(
        0x0044_f870,
        reference_lifecycle::setting_collection_list_setting_remove(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0090_5330, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsautowater_initialize_offset_paths() {
    Diff::new(entry!(
        0x0049_eea0,
        reference_lifecycle::bgsautowater_initialize_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0x3c)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdecalmanager_construct_paths() {
    Diff::new(entry!(0x004a_2c70, reference_lifecycle::bgsdecalmanager_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xc),
                Answer(0x0063_3c90, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsdecalmanager_initialize_paths() {
    Diff::new(
        entry!(0x004a_3970, reference_lifecycle::bgsdecalmanager_initialize(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xc),
            Answer(0x0045_8700, &[Sample(2), Sample(5), Sample(8)]),
            Answer(0x0045_86d0, &[Sample(3), Sample(6), Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_frame_bytes_paths() {
    Diff::new(entry!(
        0x004a_3f70,
        reference_lifecycle::initialize_frame_bytes(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x28)]], false)
    .run()
    .assert_same();
}

#[test]
fn ni_object_construct_paths() {
    Diff::new(
        entry!(0x004a_5ff0, reference_lifecycle::ni_object_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), At(3)]),
            Region(0, 0xeb),
            Region(1, 0xc),
            Region(2, 8),
            Region(3, 0x24),
            Answer(0x00a5_d3a0, &[Sample(4)]),
            Answer(0x0045_c620, &[Sample(34)]),
            Answer(0x0040_1050, &[Sample(35)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_construct_paths() {
    Diff::new(
        entry!(0x004a_6fc0, reference_lifecycle::bgsprimitive_construct(Ptr, Ptr, Ptr) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(0, 0x24),
            Region(1, 0xc),
            Region(2, 0xc),
            Answer(0x00c4_f980, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_construct_2_paths() {
    Diff::new(entry!(0x004a_70b0, reference_lifecycle::bgsprimitive_construct_2(Ptr, Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(0, 0x48),
                Region(3, 0x24),
                Answer(0x004a_6fc0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_multi_bound_sphere_bs_multi_bound_sphere_paths() {
    Diff::new(entry!(0x004a_7b40, reference_lifecycle::bs_multi_bound_sphere_bs_multi_bound_sphere(Ptr, Ptr, f32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2)]), Region(0,0x1c), Region(1,0xc), Answer(0x00c4_f980, &[Sample(3)])]], true).run().assert_same();
}

#[test]
fn bs_multi_bound_sphere_set_center_paths() {
    Diff::new(entry!(
        0x004a_7ba0,
        reference_lifecycle::bs_multi_bound_sphere_set_center(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0x18)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn rag_doll_data_rag_doll_data_paths() {
    Diff::new(entry!(0x004d_9330, reference_lifecycle::rag_doll_data_rag_doll_data(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x011f_426c), Sample(3)),
                Set32(Global(0x011f_4270), Sample(5)),
                Set32(Global(0x011f_4274), Sample(7)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn placeable_water_group_placeable_water_group_paths() {
    Diff::new(entry!(0x004e_d5f0, reference_lifecycle::placeable_water_group_placeable_water_group(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x61),
                Answer(0x00a6_9940, &[Sample(1), Sample(2)]),
                Answer(
                    0x0048_f200,
                    &[
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                    ],
                ),
                Answer(
                    0x0063_3c90,
                    &[
                        Sample(7),
                        Sample(8),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
                    ],
                ),
                Answer(0x0066_b0d0, &[Sample(17), Sample(18), Sample(19)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesland_update_hk_array_allocator_paths() {
    Diff::new(entry!(
        0x0054_0750,
        reference_lifecycle::tesland_update_hk_array_allocator(Ptr, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_4840, &[Sample(2)]),
            Answer(0x0054_0860, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesland_release_paths() {
    Diff::new(entry!(
        0x0054_0ad0,
        reference_lifecycle::tesland_release(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x004a_4840, &[Sample(1)]),
            Answer(0x0054_0b70, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_world_cinfo_destructor_paths() {
    Diff::new(entry!(
        0x0055_3540,
        reference_lifecycle::hkp_world_cinfo_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0055_8e80, &[Sample(2), Sample(3), Sample(4)]),
            Answer(0x0053_8e10, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_initialize_paths() {
    Diff::new(entry!(0x0055_3fc0, reference_lifecycle::tesobjectcell_initialize(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(2, 4),
                Region(5, 4),
                Region(8, 4),
                Region(11, 4),
                Answer(0x0056_0d30, &[At(2), At(5), At(8), At(11)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_update_queued_attach_destruct_paths() {
    Diff::new(entry!(
        0x0055_9f20,
        reference_lifecycle::tesobjectcell_update_queued_attach_destruct(
            Ptr, Ptr, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(1, 8),
            Answer(0x0055_9900, &[Sample(7)]),
            Answer(0x0062_08d0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn splat_first_lane_paths() {
    Diff::new(entry!(0x0056_1240, reference_lifecycle::splat_first_lane(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 4), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_construct_paths() {
    Diff::new(entry!(0x0056_2e70, reference_lifecycle::tesobjectrefr_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], false)
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_update_count_paths() {
    Diff::new(entry!(
        0x0057_7090,
        reference_lifecycle::tesobjectrefr_update_count(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(4, 4),
            Region(6, 4),
            Answer(0x0057_7110, &[Sample(1)]),
            Answer(0x0057_70e0, &[At(2), At(4), At(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_release_paths() {
    Diff::new(entry!(
        0x0057_caf0,
        reference_lifecycle::tesobjectrefr_release(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x004a_4840, &[Sample(1)]),
            Answer(0x0057_cb20, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn extradataobjects_update_crumb_delete_paths() {
    Diff::new(entry!(
        0x0043_7df0,
        reference_lifecycle::extradataobjects_update_crumb_delete(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x007b_3fa0, &[Sample(2)]),
                Answer(0x0072_6c60, &[Sample(3)]),
                Answer(0x0063_f7b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x0072_6c60, &[Sample(3)]),
                Answer(0x0063_f7b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn multi_bound_marker_data_load_paths() {
    Diff::new(
        entry!(0x0043_8fc0, reference_lifecycle::multi_bound_marker_data_load(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0047_26b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0047_26b0, &[Bits(0x4f42_4d58)]),
                Answer(0x0047_2890, &[Sample(3)]),
                Answer(0x0040_1680, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0047_26b0, &[Bits(0x4f42_4d58)]),
                Answer(0x0047_2890, &[Sample(3)]),
                Answer(0x0040_1680, &[Bits(1)]),
                Answer(0x0040_1080, &[Sample(5), Sample(6), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn multi_bound_marker_data_copy_paths() {
    Diff::new(entry!(
        0x0043_9120,
        reference_lifecycle::multi_bound_marker_data_copy(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0xc)],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn xtel_update_get_tes_chunk_paths() {
    Diff::new(entry!(
        0x0043_a4e0,
        reference_lifecycle::xtel_update_get_tes_chunk(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0047_26b0, &[Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1d),
                Answer(0x0047_26b0, &[Bits(0x4c45_5458)]),
                Answer(0x0055_a400, &[Sample(3)]),
                Answer(0x0040_3d30, &[Sample(4)]),
                Answer(0x0047_2890, &[Sample(5)]),
                Answer(0x0040_1680, &[Bits(1)]),
                Answer(0x0041_4030, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1d),
                Answer(0x0047_26b0, &[Bits(0x4c45_5458)]),
                Answer(0x0055_a400, &[Sample(3)]),
                Answer(0x0040_3d30, &[Sample(4)]),
                Answer(0x0047_2890, &[Sample(5)]),
                Answer(0x0040_1680, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn door_teleport_data_save_game_paths() {
    Diff::new(entry!(
        0x0043_a930,
        reference_lifecycle::door_teleport_data_save_game(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(4, 0x10),
                Set32(Global(0x011d_e45c), Sample(1)),
                Set32(Member(0, 0), At(4)),
                Answer(0x0085_79b0, &[Sample(2), Sample(3)]),
                Answer(0x0085_7a10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_e45c), Sample(1)),
                Set32(Member(0, 0), Zero),
                Answer(0x0085_79b0, &[Sample(2), Sample(3)]),
                Answer(0x0085_7a10, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_update_offset_paths() {
    Diff::new(entry!(
        0x0043_b320,
        reference_lifecycle::modelloader_update_offset(Ptr, u16, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Bits(1)]),
                Region(0, 0x3c),
                Region(3, 0x14),
                Set32(Member(0, 0x38), At(3)),
                Answer(0x0043_b350, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero]),
                Region(0, 0x3c),
                Region(3, 0x14),
                Set32(Member(0, 0x38), At(3)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_initialize_paths() {
    Diff::new(entry!(0x0043_ba10, reference_lifecycle::modelloader_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0043_ba60, &[Sample(4)]),
                    Answer(0x0043_81d0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queued_texture_finish_paths() {
    Diff::new(entry!(
        0x0043_c550,
        reference_lifecycle::queued_texture_finish(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Answer(0x0043_e530, &[Zero]),
                Answer(0x0055_b980, &[Bits(1), Sample(4), Zero]),
                Answer(0x00a6_1c50, &[Sample(5)]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0043_e530, &[Bits(1)]),
                Answer(0x0055_b980, &[Zero]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(0x0043_e530, &[Zero]),
                Answer(0x0055_b980, &[Zero, Zero]),
                Answer(0x00a6_1c50, &[Sample(7)]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x28), Zero),
                Answer(0x0043_e530, &[Zero]),
                Answer(0x0055_b980, &[Zero, Zero]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x28), Bits(0x80)),
                Answer(0x0043_e530, &[Zero]),
                Answer(0x0055_b980, &[Zero, Bits(1)]),
                Answer(0x00a6_1c50, &[Sample(7)]),
                Answer(0x0043_c630, &[Zero]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x28), Zero),
                Set32(Global(0x011c_3b3c), Sample(12)),
                Answer(0x0043_e530, &[Zero]),
                Answer(0x0055_b980, &[Zero, Bits(1), Sample(11)]),
                Answer(0x0043_c630, &[Bits(1)]),
                Answer(0x0043_c100, &[Sample(10)]),
                Answer(0x0044_8f50, &[Sample(13)]),
                Answer(0x0043_c610, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_head_run_paths() {
    Diff::new(entry!(
        0x0043_ecb0,
        reference_lifecycle::queued_head_run(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x114),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0xc), Bits(7)),
                Answer(0x0065_2140, &[Sample(1)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0060_7370, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0061_3fd0, &[Sample(9)]),
                Answer(0x0065_2190, &[Sample(10)]),
                Answer(0x0040_4ee0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x10),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0xc), Zero),
                Answer(0x0065_2140, &[Sample(1)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0060_7370, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0065_2190, &[Sample(10)]),
                Answer(0x0040_4ee0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_update_memory_context_enter_paths() {
    Diff::new(entry!(
        0x0043_ed90,
        reference_lifecycle::modelloader_update_memory_context_enter(Ptr, Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x24),
                Region(0, 0x34),
                Region(5, 0xec),
                Region(6, 0xec),
                Set32(Member(0, 0x30), At(5)),
                Set32(Member(0, 0x2c), At(6)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0060_7420, &[Sample(7)]),
                Answer(0x004b_6dc0, &[Sample(10), Sample(11)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x24),
                Region(0, 0x34),
                Region(5, 0xec),
                Region(6, 0xec),
                Set32(Member(0, 0x30), At(5)),
                Set32(Member(0, 0x2c), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0060_7420, &[Sample(7)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x24),
                Region(0, 0x34),
                Region(6, 0xec),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0xb431_0000)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0060_7420, &[Sample(7)]),
                Answer(0x004b_6dc0, &[Sample(10)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x24),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Global(0x011d_ea3c), Bits(0xb431_0000)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0060_7420, &[Sample(7)]),
                Answer(0x004b_6dc0, &[Sample(10)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_offset_2_paths() {
    Diff::new(entry!(0x0044_64c0, reference_lifecycle::modelloader_get_offset_2(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 8),
                    Region(3, 0x14),
                    Set32(Member(0, 0), Bits(5)),
                    Set32(Member(0, 4), At(3)),
                ],
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn modelloader_update_task_manager_task_count_paths() {
    Diff::new(entry!(
        0x0044_6cb0,
        reference_lifecycle::modelloader_update_task_manager_task_count(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0044_6e10, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Zero),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Zero]),
                Answer(0x0044_6dc0, &[Zero]),
                Answer(0x0044_91f0, &[Bits(0x8000_0000)]),
                Answer(0x0044_6da0, &[Zero]),
                Answer(0x0040_6d00, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Zero),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Zero]),
                Answer(0x0044_6dc0, &[Bits(0x8000_0000)]),
                Answer(0x0044_91f0, &[Zero]),
                Answer(0x0044_6da0, &[Zero]),
                Answer(0x0040_6d00, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Zero),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Bits(0x0010_0000)]),
                Answer(0x0044_6dc0, &[Zero]),
                Answer(0x0044_91f0, &[Zero]),
                Answer(0x0044_6da0, &[Zero]),
                Answer(0x0040_6d00, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Zero),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Zero]),
                Answer(0x0044_6dc0, &[Zero]),
                Answer(0x0044_91f0, &[Zero]),
                Answer(0x0044_6da0, &[Bits(0x8000_0000)]),
                Answer(0x0040_6d00, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Zero),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Zero]),
                Answer(0x0044_6dc0, &[Zero]),
                Answer(0x0044_91f0, &[Zero]),
                Answer(0x0044_6da0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(10, 0xc),
                Set32(Global(0x0120_2d98), Sample(4)),
                Set8(Global(0x011c_3bfc), Bits(0x10)),
                Set32(Global(0x011a_2fe8), Sample(9)),
                Set32(Global(0x011d_ea0c), At(10)),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0044_6c90, &[Zero]),
                Answer(0x0044_6dc0, &[Zero]),
                Answer(0x0044_91f0, &[Zero]),
                Answer(0x0044_6da0, &[Zero]),
                Answer(0x00fd_f2dc, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_interlocked_increment_paths() {
    Diff::new(entry!(
        0x0044_b0f0,
        reference_lifecycle::modelloader_invoke_interlocked_increment(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_b130, &[Bits(1)]),
                Answer(0x0040_b460, &[Sample(4)]),
                Answer(0x0082_f1f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_b130, &[Zero, Zero, Bits(1)]),
                Answer(0x0040_b460, &[Sample(4)]),
                Answer(0x0082_f1f0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_release_paths() {
    Diff::new(entry!(
        0x0044_b180,
        reference_lifecycle::modelloader_release(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0044_b130, &[Bits(1)]),
                Answer(0x0040_19a0, &[Sample(4)]),
                Answer(0x0082_f1f0, &[Sample(5)]),
                Answer(0x0044_b1f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0044_b130, &[Zero, Zero, Bits(1)]),
                Answer(0x0040_19a0, &[Sample(4)]),
                Answer(0x0082_f1f0, &[Sample(5)]),
                Answer(0x0044_b1f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0044_b130, &[Zero, Zero, Bits(1)]),
                Answer(0x0040_19a0, &[Sample(4)]),
                Answer(0x0082_f1f0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_construct_paths() {
    Diff::new(entry!(0x0045_0c50, reference_lifecycle::tes_construct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0040_4ee0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x004e_1650, &[Sample(3)]),
                    Answer(0x0040_4ee0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bg_auto_water_generate_placeable_water_for_cell_paths() {
    Diff::new(entry!(
        0x0049_c860,
        reference_lifecycle::bg_auto_water_generate_placeable_water_for_cell(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0045_18e0, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Zero]),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011c_57ac), Zero),
                Set32(Global(0x011c_57b0), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0049_c930, &[Sample(7)]),
                Answer(0x0049_db60, &[Sample(8)]),
                Answer(0x0049_e410, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011c_57ac), Bits(1)),
                Set32(Global(0x011c_57b0), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0084_54f0, &[Sample(4)]),
                Answer(0x0049_c930, &[Sample(7)]),
                Answer(0x0049_db60, &[Sample(8)]),
                Answer(0x0049_e410, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011c_57ac), Bits(1)),
                Set32(Global(0x011c_57b0), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0084_54f0, &[Sample(4)]),
                Answer(0x004e_d900, &[Sample(6)]),
                Answer(0x0049_c930, &[Sample(7)]),
                Answer(0x0049_db60, &[Sample(8)]),
                Answer(0x0049_e410, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdecalmanager_update_singleton_getter_paths() {
    Diff::new(entry!(
        0x004a_1a50,
        reference_lifecycle::bgsdecalmanager_update_singleton_getter(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0049_fef0, &[Sample(1)]),
                Answer(0x004e_d8c0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn rag_doll_data_compare_paths() {
    Diff::new(entry!(0x004d_9780, reference_lifecycle::rag_doll_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Bits(1)),
                    Answer(0x0043_9090, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Bits(1)),
                    Answer(0x0043_9090, &[Zero]),
                    Answer(0x00ec_4835, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Answer(0x0043_9090, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set8(Member(1, 0), Bits(0x80)),
                    Answer(0x0043_9090, &[Zero]),
                    Answer(0x00ec_4835, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_query_allocation_scope_construct_paths() {
    Diff::new(
        entry!(0x004e_7680, reference_lifecycle::teswater_query_allocation_scope_construct(u32, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00a7_4480, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_4480]).run()
    .assert_same();
}

#[test]
fn exteriorcellloader_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0052_7fc0,
        reference_lifecycle::exteriorcellloader_invoke_frame_bytes(Ptr)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0052_8c70, &[Sample(1)]),
                Answer(0x006e_bde0, &[Bits(1)]),
                Answer(0x0052_8800, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(5)),
                Answer(0x0052_8c70, &[Sample(1)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(3), Sample(9)]),
                Answer(0x0090_6570, &[Bits(1), Zero]),
                Answer(0x0044_ac40, &[Sample(6)]),
                Answer(0x0044_cbf0, &[Sample(7), Sample(12)]),
                Answer(0x0052_8800, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesland_construct_paths() {
    Diff::new(entry!(0x0054_0b00, reference_lifecycle::tesland_construct(Ptr, u16, u16) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_update_extra_list_get_type_1_paths() {
    Diff::new(entry!(
        0x0054_6970,
        reference_lifecycle::tesobjectcell_update_extra_list_get_type_1(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd2),
                Set32(Global(0x011c_a088), Zero),
                Answer(0x0041_b9a0, &[Bits(1)]),
                Answer(0x0045_12a0, &[Sample(5), Sample(10)]),
                Answer(0x0054_5030, &[Sample(6)]),
                Answer(0x0041_b8d0, &[Sample(7)]),
                Answer(0x0054_6a00, &[Sample(8)]),
                Answer(0x0054_6a20, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd2),
                Set32(Global(0x011c_a088), Sample(2)),
                Answer(0x0041_b9a0, &[Zero]),
                Answer(0x0045_12a0, &[Sample(5), Sample(10)]),
                Answer(0x0054_5030, &[Sample(6)]),
                Answer(0x0041_b8d0, &[Sample(7)]),
                Answer(0x0054_6a00, &[Sample(8)]),
                Answer(0x0054_6a20, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd2),
                Set32(Global(0x011c_a088), Bits(1)),
                Answer(0x0041_b9a0, &[Bits(1)]),
                Answer(0x0054_1c80, &[Sample(3)]),
                Answer(0x0062_42f0, &[Sample(4)]),
                Answer(0x0045_12a0, &[Sample(5), Sample(10)]),
                Answer(0x0054_5030, &[Sample(6)]),
                Answer(0x0041_b8d0, &[Sample(7)]),
                Answer(0x0054_6a00, &[Sample(8)]),
                Answer(0x0054_6a20, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_get_land_paths() {
    Diff::new(entry!(0x0054_6fb0, reference_lifecycle::tes_object_cell_get_land(Ptr) -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0042_5fd0, &[Bits(1)])],
                &[
                    Arguments(&[Zero]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0055_16c0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Zero),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0055_16c0, &[Zero]),
                    Answer(0x0040_4eb0, &[Sample(4)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0053_3120, &[Sample(6)]),
                    Answer(0x0053_40e0, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(0x8000_0000)),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0055_16c0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Zero),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0055_16c0, &[Zero]),
                    Answer(0x0040_4eb0, &[Sample(4)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0053_40e0, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_update_cell_extra_data_list_paths() {
    Diff::new(
        entry!(0x0054_74b0, reference_lifecycle::tesobjectcell_update_cell_extra_data_list(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_a1d0), Zero),
                Set32(Global(0x011f_426c), Sample(4)),
                Set32(Global(0x011c_a1c4), Sample(5)),
                Set32(Global(0x011f_4270), Sample(6)),
                Set32(Global(0x011c_a1c8), Sample(7)),
                Set32(Global(0x011f_4274), Sample(8)),
                Set32(Global(0x011c_a1cc), Sample(9)),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0046_10d0, &[Sample(10)]),
                Answer(0x0041_bde0, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_a1d0), Bits(1)),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0046_10d0, &[Sample(10)]),
                Answer(0x0041_bde0, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_a1d0), Zero),
                Set32(Global(0x011f_426c), Sample(4)),
                Set32(Global(0x011c_a1c4), Sample(5)),
                Set32(Global(0x011f_4270), Sample(6)),
                Set32(Global(0x011c_a1c8), Sample(7)),
                Set32(Global(0x011f_4274), Sample(8)),
                Set32(Global(0x011c_a1cc), Sample(9)),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0046_10d0, &[Sample(10)]),
                Answer(0x0041_bde0, &[Bits(1)]),
                Answer(0x0054_1ae0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_a1d0), Zero),
                Set32(Global(0x011f_426c), Sample(4)),
                Set32(Global(0x011c_a1c4), Sample(5)),
                Set32(Global(0x011f_4270), Sample(6)),
                Set32(Global(0x011c_a1c8), Sample(7)),
                Set32(Global(0x011f_4274), Sample(8)),
                Set32(Global(0x011c_a1cc), Sample(9)),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0046_10d0, &[Sample(10)]),
                Answer(0x0041_bde0, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Bits(1)]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011c_a1d0), Zero),
                Set32(Global(0x011f_426c), Sample(4)),
                Set32(Global(0x011c_a1c4), Sample(5)),
                Set32(Global(0x011f_4270), Sample(6)),
                Set32(Global(0x011c_a1c8), Sample(7)),
                Set32(Global(0x011f_4274), Sample(8)),
                Set32(Global(0x011c_a1cc), Sample(9)),
                Set32(Global(0x011c_a1c0), Sample(17)),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0046_10d0, &[Sample(10)]),
                Answer(0x0041_bde0, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0054_ddd0, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(16)]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_holder_get_world_paths() {
    Diff::new(entry!(
        0x0055_33f0,
        reference_lifecycle::tesobjectcell_update_holder_get_world(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0054_1c80, &[Bits(1)]),
                Answer(0x0055_33c0, &[Sample(3), Sample(5)]),
                Answer(0x00c9_3820, &[Sample(4)]),
                Answer(0x0062_99c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0054_1c80, &[Zero]),
                Answer(0x0062_99c0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_scene_cell_count_paths() {
    Diff::new(entry!(
        0x0055_7be0,
        reference_lifecycle::tesobjectcell_invoke_scene_cell_count(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea10), Sample(1)),
                Answer(0x0045_3980, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea10), Sample(1)),
                Answer(0x0045_3980, &[Bits(2), Bits(5), Bits(1)]),
                Answer(0x0045_9470, &[Bits(1), Bits(1)]),
                Answer(0x0055_7ae0, &[Sample(4), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea10), Sample(1)),
                Answer(0x0045_3980, &[Bits(2), Bits(5), Bits(1)]),
                Answer(0x0045_9470, &[Bits(1), Zero]),
                Answer(0x0055_7ae0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_list_remove_paths() {
    Diff::new(entry!(
        0x0055_ac40,
        reference_lifecycle::tesobjectrefr_update_list_remove(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0090_5330, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_form_save_data_paths() {
    Diff::new(entry!(
        0x0056_04b0,
        reference_lifecycle::tesobjectrefr_update_form_save_data(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 6),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0048_4ce0, &[Sample(3), Sample(6)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_0000)]),
                Answer(0x0043_fcd0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_is_active_paths() {
    Diff::new(entry!(0x0056_09b0, reference_lifecycle::bhk_rigid_body_is_active(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x00c9_bff0, &[Sample(2)]),
                    Answer(0x0056_09f0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_original_open_by_default_state_paths() {
    Diff::new(
        entry!(0x0056_1d90, reference_lifecycle::tes_object_refr_get_original_open_by_default_state(Ptr) -> u8),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_df38), Sample(2)),
                Answer(0x008c_71b0, &[Sample(1)]),
                Answer(0x0084_a6d0, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b3a0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_df38), Sample(2)),
                Answer(0x008c_71b0, &[Sample(1)]),
                Answer(0x0084_a6d0, &[Zero]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b3a0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_get_editor_location_paths() {
    Diff::new(entry!(0x0056_1df0, reference_lifecycle::tes_object_refr_get_editor_location(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Zero, Zero, Zero, Zero, Bits(1)]), Answer(0x005d_43c0, &[Sample(5)]), Answer(0x0041_0220, &[Zero])], &[Arguments(&[At(0), Zero, Zero, At(3), Zero]), Region(3,4), Region(0,0x44), Set32(Member(3,0),Zero), Set32(Member(0,0x40),Zero), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[Bits(0x8000_0000)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Zero])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), At(3), Zero]), Region(3,4), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Bits(0x8000_0000)), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Bits(0x8000_0000)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), At(3), Zero]), Region(3,4), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Zero), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Bits(0x8000_0000)])], &[Arguments(&[At(0), At(1), At(2), At(3), Zero]), Region(3,4), Region(0,0x44), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Zero), Set32(Member(0,0x40),Bits(0x4000_0000)), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Zero])], &[Arguments(&[At(0), At(1), At(2), At(3), Bits(0x100)]), Region(3,4), Region(0,0x44), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Zero), Set32(Member(0,0x40),Zero), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Zero]), Answer(0x0040_1170, &[Zero])], &[Arguments(&[At(0), At(1), At(2), At(3), Bits(0x100)]), Region(3,4), Region(0,0x44), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Zero), Set32(Member(0,0x40),Zero), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Zero]), Answer(0x0040_1170, &[Bits(0x39)]), Answer(0x0042_5fd0, &[Bits(1)])], &[Arguments(&[At(0), At(1), At(2), At(3), Bits(0x100)]), Region(3,4), Region(0,0x44), Region(6,0x24), Region(1,0xc), Region(2,0xc), Set32(Member(3,0),Zero), Set32(Member(0,0x40),Zero), Answer(0x005d_43c0, &[Sample(5), Sample(7)]), Answer(0x0041_0220, &[At(6)]), Answer(0x0041_b320, &[Zero]), Answer(0x0057_5d70, &[Zero]), Answer(0x0040_1170, &[Bits(0x39)]), Answer(0x0042_5fd0, &[Zero]), Answer(0x0054_ddd0, &[Sample(14)])]], false).run().assert_same();
}

#[test]
fn tesobjectrefr_update_collision_root_paths() {
    Diff::new(entry!(
        0x0056_2d20,
        reference_lifecycle::tesobjectrefr_update_collision_root(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x0043_fcd0, &[Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 8), Bits(1)),
                Set32(Member(1, 0xc), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x004a_8b00, &[Sample(5)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Set32(Member(1, 8), Zero),
                Set32(Member(1, 0xc), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x004a_8b00, &[Sample(5)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Set32(Member(1, 0xc), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x004a_8b00, &[Sample(5)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Set32(Member(1, 0xc), Zero),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x004a_8b00, &[Sample(5)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_save_havok_data_paths() {
    Diff::new(entry!(
        0x0056_2de0,
        reference_lifecycle::tes_object_refr_save_havok_data(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_fcd0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0056_2e70, &[Sample(3)]),
                Answer(0x0056_2d20, &[Sample(4)]),
                Answer(0x0086_5e50, &[Sample(5)]),
                Answer(0x0086_5f60, &[Sample(6)]),
                Answer(0x00c6_8900, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_buffer_load_string_paths() {
    Diff::new(entry!(
        0x0056_36e0,
        reference_lifecycle::tesobjectrefr_invoke_buffer_load_string(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Zero]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Zero]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Bits(1), Sample(4)]),
                Answer(0x0065_3270, &[Sample(5)]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Zero]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Global(0x0102_f510), Sample(16)),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0042_2850, &[Sample(9)]),
                Answer(0x0047_a490, &[Zero]),
                Answer(0x0056_3d80, &[Sample(17)]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Global(0x0102_f510), Sample(16)),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0042_2850, &[Sample(9)]),
                Answer(0x0047_a490, &[Bits(1)]),
                Answer(0x0040_4dc0, &[Zero]),
                Answer(0x0040_6d30, &[Sample(13)]),
                Answer(0x0056_3d80, &[Sample(17)]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Global(0x0102_f510), Sample(16)),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0042_2850, &[Sample(9)]),
                Answer(0x0047_a490, &[Bits(1)]),
                Answer(0x0040_4dc0, &[Bits(1), Zero]),
                Answer(0x0040_6d30, &[Sample(15)]),
                Answer(0x0056_3d80, &[Sample(17)]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Global(0x0102_f510), Sample(16)),
                Set32(Global(0x0101_2054), Sample(18)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0086_49a0, &[Sample(6)]),
                Answer(0x0044_a670, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0042_2850, &[Sample(9)]),
                Answer(0x0047_a490, &[Bits(1)]),
                Answer(0x0040_4dc0, &[Bits(1), Bits(1)]),
                Answer(0x0056_3d80, &[Sample(17)]),
                Answer(0x0056_4010, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_offset_paths() {
    Diff::new(
        entry!(0x0057_6870, reference_lifecycle::tesobjectrefr_query_offset(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0057_c400, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0057_c400, &[Bits(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_restore_rag_doll_data_paths() {
    Diff::new(entry!(
        0x0057_7330,
        reference_lifecycle::tes_object_refr_restore_rag_doll_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_d6d0, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Zero]), Answer(0x0043_fcd0, &[Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x004d_9910, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0041_d5b0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_offset_2_paths() {
    Diff::new(
        entry!(0x0057_b750, reference_lifecycle::tesobjectrefr_query_offset_2(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0057_c400, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0057_c400, &[Bits(0x10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_frame_bytes_2_paths() {
    Diff::new(
        entry!(0x0057_c5d0, reference_lifecycle::tesobjectrefr_update_frame_bytes_2(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0057_c6a0, &[Zero]),
                Answer(0x0055_9a40, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0057_c6a0, &[Bits(1)]),
                Answer(0x004a_4500, &[Sample(4)]),
                Answer(0x0055_9a40, &[Sample(5)]),
                Answer(0x0045_cec0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_frame_bytes_3_paths() {
    Diff::new(entry!(0x0057_c730, reference_lifecycle::tesobjectrefr_update_frame_bytes_3(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0049_c680, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x3431_0000)]),
                    Answer(0x0049_c680, &[Bits(0x8000_0000)]),
                    Answer(0x0049_f590, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_av_object_attach_property_paths() {
    Diff::new(entry!(
        0x0043_9410,
        reference_lifecycle::ni_av_object_attach_property(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x8c, &[Zero]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0043_9fd0, &[Sample(4)]),
                Answer(0x0045_cec0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x8c, &[Bits(0x4000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn loaded_file_destructor_paths() {
    Diff::new(entry!(
        0x0043_bb80,
        reference_lifecycle::loaded_file_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Region(10, 4),
                Set8(Member(0, 0xc), Zero),
                Set8(Member(0, 0xd), Zero),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x00ec_623a, &[Sample(8)]),
                Answer(0x0043_bce0, &[Bits(1)]),
                Answer(0x0043_bd00, &[At(10)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0040_1030, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Region(10, 4),
                Set8(Member(0, 0xc), Zero),
                Set8(Member(0, 0xd), Bits(1)),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x00ec_623a, &[Sample(8)]),
                Answer(0x0043_bce0, &[Bits(1)]),
                Answer(0x0043_bd00, &[At(10)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0040_1030, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Region(10, 4),
                Set8(Member(0, 0xc), Bits(1)),
                Set8(Member(0, 0xd), Zero),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x005b_5e40, &[Sample(4)]),
                Answer(0x0044_8370, &[Sample(6)]),
                Answer(0x00ec_623a, &[Sample(8)]),
                Answer(0x0043_bce0, &[Bits(1)]),
                Answer(0x0043_bd00, &[At(10)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0040_1030, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Set8(Member(0, 0xc), Zero),
                Set8(Member(0, 0xd), Zero),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_1030, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Set8(Member(0, 0xc), Zero),
                Set8(Member(0, 0xd), Zero),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x00ec_623a, &[Sample(8)]),
                Answer(0x0043_bce0, &[Zero]),
                Answer(0x0040_1030, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Region(13, 4),
                Set8(Member(0, 0xc), Zero),
                Set8(Member(0, 0xd), Zero),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 8), At(13)),
                Answer(0x00ec_623a, &[Sample(8)]),
                Answer(0x0043_bce0, &[Zero]),
                Answer(0x0040_1030, &[Sample(12)]),
                Slot(13, 0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_model_check_finished_paths() {
    Diff::new(entry!(
        0x0043_ca30,
        reference_lifecycle::queued_model_check_finished(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0043_caf0, &[Zero]),
                Answer(0x00c3_c930, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0043_caf0, &[Bits(1)]),
                Answer(0x0043_caa0, &[Bits(1)]),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x00c3_c930, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0043_caf0, &[Bits(1)]),
                Answer(0x0043_caa0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(5, 4),
                Set32(Global(0x0120_2d98), At(5)),
                Answer(0x0043_caf0, &[Bits(1)]),
                Answer(0x0043_caa0, &[Bits(0x80)]),
                Answer(0x0069_b080, &[Bits(0x80)]),
                Slot(5, 0x48, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_stream_save_link_id_paths() {
    Diff::new(entry!(
        0x0043_d050,
        reference_lifecycle::ni_stream_save_link_id(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0x2c, &[Sample(2)]),
            Answer(0x0044_adf0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_reference_attach_distant_3d_paths() {
    Diff::new(entry!(
        0x0044_0310,
        reference_lifecycle::queued_reference_attach_distant_3d(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x00a6_9e00, 0x00a6_aa40])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Region(2, 4),
                Set32(Member(0, 0x28), At(2)),
                Set32(Global(0x011d_ea0c), Sample(9)),
                Set32(Global(0x011d_ea10), Sample(14)),
                Slot(2, 0x1f4, &[Sample(3)]),
                Answer(0x0044_0460, &[Sample(4)]),
                Answer(0x0056_fa00, &[Sample(5)]),
                Answer(0x0043_fa80, &[Sample(6)]),
                Answer(0x0056_7400, &[Sample(7)]),
                Answer(0x0044_0490, &[Sample(8)]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0057_0f70, &[Sample(12)]),
                Answer(0x008d_6f30, &[Sample(13)]),
                Answer(0x0045_1ef0, &[Sample(15)]),
                Answer(0x0056_5210, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Region(2, 4),
                Set32(Member(0, 0x28), At(2)),
                Set32(Global(0x011d_ea0c), Sample(9)),
                Set32(Global(0x011c_3b3c), Sample(21)),
                Slot(2, 0x1f4, &[Sample(3)]),
                Answer(0x0044_0460, &[Sample(4)]),
                Answer(0x0056_fa00, &[Sample(5)]),
                Answer(0x0043_fa80, &[Sample(6)]),
                Answer(0x0056_7400, &[Sample(7)]),
                Answer(0x0044_0490, &[Sample(8)]),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_74f0, &[Sample(19)]),
                Answer(0x0044_0710, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Region(2, 4),
                Set32(Member(0, 0x28), At(2)),
                Set32(Global(0x011d_ea0c), Sample(9)),
                Set32(Global(0x011c_3b3c), Sample(21)),
                Slot(2, 0x1f4, &[Sample(3)]),
                Answer(0x0044_0460, &[Sample(4)]),
                Answer(0x0056_fa00, &[Sample(5)]),
                Answer(0x0043_fa80, &[Sample(6)]),
                Answer(0x0056_7400, &[Sample(7)]),
                Answer(0x0044_0490, &[Sample(8)]),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0044_04c0, &[Sample(18)]),
                Answer(0x006f_74f0, &[Sample(19)]),
                Answer(0x0044_0710, &[Sample(22)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_frame_bytes_paths() {
    Diff::new(entry!(0x0044_7010, reference_lifecycle::modelloader_get_frame_bytes(Ptr, u32, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 4),
                Set32(Member(0, 0), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn modelloader_get_offset_3_paths() {
    Diff::new(
        entry!(0x0044_7040, reference_lifecycle::modelloader_get_offset_3(Ptr, u32, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 8),
            Region(3, 4),
            Set32(Member(0, 4), At(3)),
            Slot(3, 0x10, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_offset_4_paths() {
    Diff::new(
        entry!(0x0044_8330, reference_lifecycle::modelloader_get_offset_4(Ptr, u32, u32) -> u8),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x28),
            Region(3, 4),
            Set32(Member(0, 0x24), At(3)),
            Slot(3, 0x10, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn rag_doll_data_update_data_from_reference_paths() {
    Diff::new(
        entry!(0x004d_9800, reference_lifecycle::rag_doll_data_update_data_from_reference(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 1),
                Set8(Member(0, 0), Bits(1)),
                Slot(1, 0x1d0, &[Bits(1), Zero]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x004d_9bd0, &[Zero]),
                Answer(0x004d_a010, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 1),
                Set8(Member(0, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 1),
                Set8(Member(0, 0), Bits(1)),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Region(0, 1),
                Set8(Member(0, 0), Bits(2)),
                Slot(1, 0x1d0, &[Bits(1), At(3)]),
                Slot(3, 0xc, &[Sample(4)]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x004d_9bd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Slot(1, 0x1d0, &[Bits(1), At(3)]),
                Slot(3, 0xc, &[Sample(4)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Answer(0x004d_a340, &[Sample(6)]),
                Answer(0x004d_a010, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn renderer_test_renderer_getter_paths() {
    Diff::new(entry!(0x004d_ce50, reference_lifecycle::renderer_test_renderer_getter(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Global(0x011c_74b8), Sample(2)),
                    Set32(Global(0x011c_74bc), Sample(4)),
                    Set32(Global(0x011c_74c0), Sample(6)),
                    Answer(0x004b_c3f0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set32(Global(0x011c_74b8), Sample(2)),
                    Set32(Global(0x011c_74bc), Sample(4)),
                    Set32(Global(0x011c_74c0), Sample(6)),
                    Answer(0x004b_c3f0, &[Bits(0x8000_0000), At(9)]),
                    Answer(0x0041_4430, &[Sample(8)]),
                    Slot(9, 0xac, &[Sample(10)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn renderer_test_windowed_from_setting_paths() {
    Diff::new(entry!(0x004d_d180, reference_lifecycle::renderer_test_windowed_from_setting(u32, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Set32(Global(0x011c_73b4), Zero),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(5, 4),
                    Set32(Global(0x011c_73b4), Bits(0x8000_0000)),
                    Answer(0x004d_c040, &[At(5)]),
                    Answer(0x004b_9930, &[Sample(6)]),
                    Answer(0x004d_d220, &[Sample(7)]),
                    Answer(0x004d_c210, &[Sample(8)]),
                    Slot(5, 0x2c, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(5, 4),
                    Set32(Global(0x011c_73b4), Bits(0x8000_0000)),
                    Answer(0x004d_c270, &[Sample(3)]),
                    Answer(0x004d_cbe0, &[Sample(4)]),
                    Answer(0x004d_c040, &[At(5)]),
                    Answer(0x004b_9930, &[Sample(6)]),
                    Answer(0x004d_d220, &[Sample(7)]),
                    Answer(0x004d_c210, &[Sample(8)]),
                    Slot(5, 0x2c, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_set_render_object_device_offset_paths() {
    Diff::new(entry!(
        0x004e_d190,
        reference_lifecycle::teswater_set_render_object_device_offset(u32, i32, i32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Bits(0x8000_0001), Sample(3)])],
            &[
                Arguments(&[At(0), Sample(1), Bits(2), Sample(3)]),
                Region(0, 0x28c),
                Region(4, 4),
                Set32(Member(0, 0x288), At(4)),
                Slot(4, 0xdc, &[Sample(5), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn exteriorcellloader_query_frame_bytes_paths() {
    Diff::new(
        entry!(0x0052_8080, reference_lifecycle::exteriorcellloader_query_frame_bytes(Ptr, u16, u16) -> u8),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0058_7410, &[Sample(3)]),
            Answer(0x0052_8cb0, &[Sample(4)]),
            Slot(0, 8, &[Sample(5)]),
            Answer(0x0044_cbf0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn exterior_cell_loader_queue_cell_load_paths() {
    Diff::new(entry!(
        0x0052_83c0,
        reference_lifecycle::exterior_cell_loader_queue_cell_load(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2), Sample(3)])],
            &[
                Arguments(&[Zero, Bits(0x200), Sample(2), Sample(3)]),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0058_75a0, &[Bits(0x8000_0000)]),
                Answer(0x0045_3490, &[Zero]),
                Answer(0x0052_8080, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x200), Sample(2), Sample(3)]),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0052_8080, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x200), Sample(2), Sample(3)]),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0058_75a0, &[Bits(1)]),
                Answer(0x0045_3490, &[Bits(0x80)]),
                Answer(0x0045_4b90, &[Sample(7)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x200), Sample(2), Sample(3)]),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0058_75a0, &[Bits(1)]),
                Answer(0x0045_3490, &[Zero]),
                Answer(0x0052_8080, &[Zero]),
                Answer(0x0052_85c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x200), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(15, 4),
                Set32(Global(0x011d_ea10), Sample(5)),
                Set32(Global(0x0120_2d98), At(15)),
                Answer(0x0058_75a0, &[Bits(1)]),
                Answer(0x0045_3490, &[Zero]),
                Answer(0x0052_8080, &[Zero]),
                Answer(0x0052_85c0, &[Bits(0x8000_0000)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0052_7c00, &[Sample(11)]),
                Answer(0x0052_8cb0, &[Sample(12)]),
                Answer(0x0058_7410, &[Sample(13)]),
                Slot(0, 0x10, &[Sample(14)]),
                Slot(15, 0x48, &[Sample(16)]),
                Answer(0x0044_cbf0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x200), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(15, 4),
                Set32(Global(0x011d_ea10), Sample(5)),
                Set32(Global(0x0120_2d98), At(15)),
                Answer(0x0058_75a0, &[Bits(1)]),
                Answer(0x0045_3490, &[Zero]),
                Answer(0x0052_8080, &[Zero]),
                Answer(0x0052_85c0, &[Bits(0x8000_0000)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0052_8cb0, &[Sample(12)]),
                Answer(0x0058_7410, &[Sample(13)]),
                Slot(0, 0x10, &[Sample(14)]),
                Slot(15, 0x48, &[Sample(16)]),
                Answer(0x0044_cbf0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_pick_paths() {
    Diff::new(entry!(0x0055_3ee0, reference_lifecycle::tes_object_cell_pick(Ptr, Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0045_43c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x0045_43c0, &[At(2)]),
                    Slot(2, 0xc8, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x0045_43c0, &[At(2)]),
                    Slot(2, 0xc8, &[Bits(1)]),
                    Answer(0x00c6_6fd0, &[Sample(4)]),
                    Answer(0x004b_5a80, &[Zero]),
                    Answer(0x00c6_6fb0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x0045_43c0, &[At(2)]),
                    Slot(2, 0xc8, &[Bits(1)]),
                    Answer(0x00c6_6fd0, &[Sample(4)]),
                    Answer(0x004b_5a80, &[Bits(1)]),
                    Answer(0x0043_b4f0, &[Sample(6)]),
                    Answer(0x0043_b4d0, &[Zero]),
                    Answer(0x00c6_6fb0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x0045_43c0, &[At(2)]),
                    Slot(2, 0xc8, &[Bits(1)]),
                    Answer(0x00c6_6fd0, &[Sample(4)]),
                    Answer(0x004b_5a80, &[Bits(1)]),
                    Answer(0x0043_b4f0, &[Sample(6)]),
                    Answer(0x0043_b4d0, &[Bits(0x11)]),
                    Answer(0x0054_5cb0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_node_d_paths() {
    Diff::new(entry!(
        0x0055_78f0,
        reference_lifecycle::tesobjectcell_invoke_cell_node_d(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0052_4cf0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0052_4cf0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b480, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0052_4cf0, &[At(1)]),
                Answer(0x0043_b480, &[Bits(1), Bits(3), Bits(1)]),
                Answer(0x0043_b4a0, &[Bits(1), Zero]),
                Answer(0x0041_3f40, &[Sample(4)]),
                Answer(0x0043_b1b0, &[Bits(1)]),
                Answer(0x0040_8b20, &[Zero]),
                Slot(1, 0xf0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0052_4cf0, &[Bits(0x3431_0000)]),
                Answer(0x0043_b480, &[Bits(1), Bits(3), Bits(1)]),
                Answer(0x0043_b4a0, &[Bits(1), Zero]),
                Answer(0x0041_3f40, &[Sample(4)]),
                Answer(0x0043_b1b0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_get_rotation_paths() {
    Diff::new(entry!(
        0x0056_0c20,
        reference_lifecycle::bhk_rigid_body_get_rotation(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_40d0])
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0062_40d0, &[Sample(2)]),
            Slot(0, 0xd8, &[Sample(3)]),
            Answer(0x0056_0c80, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_quaternion_invoke_quaternion_construct_paths() {
    Diff::new(entry!(
        0x0056_1150,
        reference_lifecycle::ni_quaternion_invoke_quaternion_construct(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_40d0])
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0062_40d0, &[Sample(2)]),
            Answer(0x0056_1500, &[Sample(3)]),
            Answer(0x0056_11c0, &[Sample(4)]),
            Slot(0, 0xe0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_update_3d_position_paths() {
    Diff::new(entry!(
        0x0056_2020,
        reference_lifecycle::tes_object_refr_update_3d_position(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0043_fcd0, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_fcd0, &[Bits(0x8000_0000)]),
                Slot(0, 0xfc, &[Zero]),
                Answer(0x0044_0460, &[Sample(5)]),
                Answer(0x0056_fa00, &[Sample(6)]),
                Answer(0x0043_fa80, &[Sample(7)]),
                Answer(0x00c6_9f50, &[Sample(8)]),
                Answer(0x0043_d410, &[Sample(9)]),
                Answer(0x00a5_9c60, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_fcd0, &[Bits(0x8000_0000)]),
                Slot(0, 0xfc, &[Bits(1)]),
                Answer(0x0093_06d0, &[Zero]),
                Answer(0x0044_0460, &[Sample(5)]),
                Answer(0x0056_fa00, &[Sample(6)]),
                Answer(0x0043_fa80, &[Sample(7)]),
                Answer(0x00c6_9f50, &[Sample(8)]),
                Answer(0x0043_d410, &[Sample(9)]),
                Answer(0x00a5_9c60, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_fcd0, &[Bits(0x8000_0000)]),
                Slot(0, 0xfc, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x0056_20e0, &[Sample(4)]),
                Answer(0x0044_0460, &[Sample(5)]),
                Answer(0x0056_fa00, &[Sample(6)]),
                Answer(0x0043_fa80, &[Sample(7)]),
                Answer(0x00c6_9f50, &[Sample(8)]),
                Answer(0x0043_d410, &[Sample(9)]),
                Answer(0x00a5_9c60, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_draw_ref_link_paths() {
    Diff::new(entry!(
        0x0056_9be0,
        reference_lifecycle::tes_object_refr_draw_ref_link(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Slot(0, 0x1d0, &[At(2)]),
                Slot(2, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Region(3, 4),
                Slot(0, 0x1d0, &[At(2)]),
                Slot(2, 0xc, &[At(3)]),
                Answer(0x0043_8170, &[Sample(4)]),
                Slot(3, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(6)]),
                Slot(3, 0xe8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Region(3, 4),
                Slot(0, 0x1d0, &[At(2)]),
                Slot(2, 0xc, &[At(3)]),
                Answer(0x0043_8170, &[Sample(4)]),
                Slot(3, 0x9c, &[Zero]),
                Answer(0x0043_81b0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0056_e810,
        reference_lifecycle::tesobjectrefr_invoke_frame_bytes(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0056_e860, &[Sample(2)]),
            Answer(0x004b_4db0, &[Sample(3)]),
            Slot(0, 0xb0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0056_ea00,
        reference_lifecycle::tesobjectrefr_update_frame_bytes(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0056_ea40, &[Sample(2)]),
            Slot(0, 0xb0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_slot_paths() {
    Diff::new(entry!(0x0057_71f0, reference_lifecycle::tesobjectrefr_query_slot(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Answer(0x004a_e750, &[At(1)]),
                    Slot(1, 0x10, &[Bits(0x40)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Answer(0x004a_e750, &[At(1)]),
                    Slot(1, 0x10, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn check_within_multi_bound_task_post_process_paths() {
    Diff::new(entry!(
        0x0057_aa90,
        reference_lifecycle::check_within_multi_bound_task_post_process(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(2, 4),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(2, 4),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x10, &[Bits(1)]),
                Answer(0x009a_d610, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(2, 4),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x10, &[Bits(1)]),
                Answer(0x009a_d610, &[Bits(1)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(2, 4),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x10, &[Bits(1)]),
                Answer(0x009a_d610, &[Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0057_ab50, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(2, 4),
                Set8(Member(0, 0x24), Bits(8)),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x10, &[Bits(1)]),
                Answer(0x009a_d610, &[Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0057_ab50, &[Bits(1)]),
                Answer(0x0084_4700, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
