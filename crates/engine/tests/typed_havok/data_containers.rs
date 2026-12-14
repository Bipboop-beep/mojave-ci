//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};

#[path = "../typed_lifecycle/snapshot.rs"]
mod snapshot;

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
    Set16(Location, Value),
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
            Set8(Global(at), _) | Set16(Global(at), _) | Set32(Global(at), _) => {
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
            Set16(at, v) => {
                let [a, b, _, _] = v.resolve(seed).to_le_bytes();
                e.mem.set_u16(at.addr(), u16::from_le_bytes([a, b]));
            }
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

use engine_typed::havok::{data_containers, HAVOK};

#[test]
fn hkp_world_viewer_base_destruct_2_paths() {
    Diff::new(entry!(0x00d6_6080, data_containers::hkp_world_viewer_base_destruct_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Region(13, 0x14),
                    Region(17, 0x14),
                    Region(21, 0x14),
                    Set32(Member(0, 0x34), Bits(0x8000_0001)),
                    Set32(Member(21, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(9), At(13), At(17), At(21)]),
                    Answer(0x00cb_1a90, &[Sample(11), Sample(15), Sample(19)]),
                    Answer(0x00a2_9680, &[Sample(12), Sample(16), Sample(20)]),
                    Answer(0x00dd_cc60, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Region(13, 0x14),
                    Region(17, 0x14),
                    Region(21, 0x14),
                    Set32(Member(0, 0x34), Bits(2)),
                    Set32(Member(21, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x00d6_5fc0, &[Sample(7), Sample(8)]),
                    Answer(0x00c8_5750, &[At(9), At(13), At(17), At(21)]),
                    Answer(0x00cb_1a90, &[Sample(11), Sample(15), Sample(19)]),
                    Answer(0x00a2_9680, &[Sample(12), Sample(16), Sample(20)]),
                    Answer(0x00dd_cc60, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Region(13, 0x14),
                    Region(17, 0x14),
                    Region(21, 0x14),
                    Region(22, 4),
                    Set32(Member(0, 0x34), Bits(2)),
                    Set32(Member(21, 0x10), At(22)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x00d6_5fc0, &[Sample(7), Sample(8)]),
                    Answer(0x00c8_5750, &[At(9), At(13), At(17), At(21)]),
                    Answer(0x00cb_1a90, &[Sample(11), Sample(15), Sample(19)]),
                    Answer(0x00a2_9680, &[Sample(12), Sample(16), Sample(20)]),
                    Slot(22, 0x10, &[Sample(25)]),
                    Answer(0x00dd_cc60, &[Sample(26)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_convex_radius_viewer_destruct_paths() {
    Diff::new(entry!(
        0x00d6_90d0,
        data_containers::hkp_convex_radius_viewer_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Region(9, 0x14),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(9, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(9)]),
                Answer(0x00dd_cc60, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Region(9, 0x14),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(9, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Answer(0x00d6_9010, &[Sample(7), Sample(8)]),
                Answer(0x00c8_5750, &[At(9)]),
                Answer(0x00dd_cc60, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Region(9, 0x14),
                Region(10, 4),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(9, 0x10), At(10)),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00d6_9010, &[Sample(7), Sample(8)]),
                Answer(0x00c8_5750, &[At(9)]),
                Slot(10, 0x10, &[Sample(13)]),
                Answer(0x00dd_cc60, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_spring_damper_constraint_motor_clone_paths() {
    Diff::new(
        entry!(0x00d8_62a0, data_containers::hkp_spring_damper_constraint_motor_clone(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(2, 4),
            Region(3, 0x1c),
            Region(0, 0x1c),
            Set32(Member(1, 0x10), At(2)),
            Answer(0x00c8_5750, &[At(1)]),
            Slot(2, 4, &[At(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_update_shape_collection_filter_paths() {
    Diff::new(entry!(
        0x00da_6e60,
        data_containers::update_update_shape_collection_filter(u32, u32, u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                At(3),
                Sample(4),
                Sample(5),
                Sample(6),
            ]),
            Region(3, 4),
            Region(7, 4),
            Set32(Member(3, 0), At(7)),
            Slot(7, 0x10, &[Sample(8)]),
            Answer(0x00da_48e0, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn write_class_name_paths() {
    Diff::new(entry!(
        0x00db_c6f0,
        data_containers::write_class_name(u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x4d),
                Region(6, 4),
                Set8(Member(1, 0x4c), Bits(1)),
                Set32(Member(1, 0x1c), At(6)),
                Answer(0x00d4_7690, &[Sample(4)]),
                Slot(6, 0x10, &[Sample(7), Sample(12)]),
                Answer(0x00d4_6d40, &[Sample(8)]),
                Slot(6, 0x20, &[Sample(9)]),
                Answer(0x00d8_74d0, &[Sample(10)]),
                Answer(0x00cb_10d0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x4d),
                Region(6, 4),
                Set8(Member(1, 0x4c), Zero),
                Set32(Member(1, 0x1c), At(6)),
                Answer(0x00d4_7690, &[Sample(4)]),
                Slot(6, 0x10, &[Sample(7), Sample(12)]),
                Answer(0x00d4_6d40, &[Sample(8)]),
                Slot(6, 0x20, &[Sample(9)]),
                Answer(0x00d8_74d0, &[Sample(10)]),
                Answer(0x00cb_10d0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_binary_tagfile_writer_save_paths() {
    Diff::new(
        entry!(0x00dc_05b0, data_containers::hk_binary_tagfile_writer_save(u32, Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2), Sample(3)]),
            Region(2, 4),
            Answer(0x00dc_0500, &[Sample(4)]),
            Answer(0x00d6_0940, &[Sample(5), Sample(6)]),
            Answer(0x00db_e790, &[Sample(7), Sample(8)]),
            Answer(0x00db_f450, &[Sample(9)]),
            Answer(0x00dc_00b0, &[Sample(10)]),
            Slot(2, 0x14, &[Sample(11)]),
            Answer(0x00dc_0460, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_data_object_util_deep_copy_world_paths() {
    Diff::new(
        entry!(0x00dc_3550, data_containers::hk_data_object_util_deep_copy_world(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(2, 0x14),
            Region(1, 4),
            Region(9, 0x14),
            Answer(0x00c8_5750, &[At(2), At(9)]),
            Answer(0x00dc_3bd0, &[Sample(4)]),
            Slot(1, 0x1c, &[Sample(5)]),
            Answer(0x00dc_5970, &[Sample(6)]),
            Answer(0x00db_a7f0, &[Sample(7), Sample(8)]),
            Answer(0x00d5_f640, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_data_world_dict_remove_class_paths() {
    Diff::new(entry!(
        0x00dc_8870,
        data_containers::hk_data_world_dict_remove_class(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Bits(1)),
                Answer(0x00db_a650, &[Sample(3)]),
                Answer(0x00db_a660, &[Sample(4)]),
                Answer(0x00dc_bdd0, &[Sample(6)]),
                Slot(2, 0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Zero),
                Answer(0x00db_a650, &[Sample(3)]),
                Answer(0x00db_a660, &[Sample(4)]),
                Answer(0x00dc_bdd0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_physics_system_with_contacts_destruct_paths() {
    Diff::new(entry!(
        0x00dc_ecc0,
        data_containers::hkp_physics_system_with_contacts_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(3, 8),
                Region(8, 0x14),
                Set32(Member(0, 0x48), Bits(2)),
                Set32(Member(0, 0x44), At(3)),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x4c), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(5), Sample(7)]),
                Answer(0x00c8_5750, &[At(8)]),
                Answer(0x00d0_6640, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(8, 0x14),
                Set32(Member(0, 0x48), Bits(0x8000_0002)),
                Set32(Member(0, 0x44), Bits(0x3433_0000)),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x4c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(8)]),
                Answer(0x00d0_6640, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(8, 0x14),
                Region(9, 4),
                Set32(Member(0, 0x48), Bits(0x8000_0002)),
                Set32(Member(0, 0x44), Bits(0x3433_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x00c8_5750, &[At(8)]),
                Slot(9, 0x10, &[Sample(11)]),
                Answer(0x00d0_6640, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_cached_shape_mediator_set_splitting_plane_directions_paths() {
    Diff::new(entry!(
        0x00dd_5cd0,
        data_containers::hkp_mopp_cached_shape_mediator_set_splitting_plane_directions(
            Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x18),
                Region(3, 4),
                Region(6, 4),
                Region(10, 4),
                Set32(Member(0, 0x14), At(3)),
                Slot(3, 4, &[Bits(2)]),
                Slot(3, 8, &[Sample(5)]),
                Slot(3, 0x14, &[At(6), At(10)]),
                Slot(6, 0x14, &[Zero]),
                Slot(3, 0xc, &[Sample(9), Sample(13)]),
                Slot(10, 0x14, &[Bits(1)]),
                Answer(0x00dd_5b00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x18),
                Region(3, 4),
                Set32(Member(0, 0x14), At(3)),
                Slot(3, 4, &[Bits(0x8000_0001)]),
                Slot(3, 8, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_process_factory_destructor_paths() {
    Diff::new(entry!(
        0x00dd_94c0,
        data_containers::hk_process_factory_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(4, 0x14),
                Region(5, 4),
                Region(7, 0x14),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00fd_f058, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(7)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(7, 0x14),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(7, 0x14),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
                Slot(8, 0x10, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_display_builder_get_current_raw_geometry_paths() {
    Diff::new(entry!(0x00dd_fc30, data_containers::hkp_shape_display_builder_get_current_raw_geometry(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x14), Region(3,0x14), Region(4,4), Region(5,0x18), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(22,0x14), Set32(Member(0,0x10),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Zero), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), Zero]), Slot(4,4, &[At(5)]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x14), Set32(Member(0,0x10),Bits(0x4000_0000))], &[Arguments(&[At(0), At(1)]), Region(0,0x14), Region(3,0x14), Region(4,4), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(22,0x14), Set32(Member(0,0x10),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Zero), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), Zero]), Slot(4,4, &[Zero]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)])], &[Arguments(&[At(0), At(1)]), Region(0,0x14), Region(3,0x14), Region(4,4), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(17,0x14), Region(22,0x14), Set32(Member(0,0x10),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Bits(4)), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), At(17)]), Slot(4,4, &[Zero]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)]), Answer(0x00c9_0940, &[Sample(21)])]], false).run().assert_same();
}

#[test]
fn hkp_ball_socket_drawer_draw_constraint_paths() {
    Diff::new(entry!(
        0x00de_8090,
        data_containers::hkp_ball_socket_drawer_draw_constraint(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3), Sample(4)]),
            Region(1, 0x10),
            Region(2, 4),
            Answer(0x00e1_0a10, &[Sample(6)]),
            Answer(0x00de_47e0, &[Sample(7)]),
            Answer(0x00c7_f640, &[Sample(8), Sample(9)]),
            Answer(0x00de_44c0, &[Sample(10)]),
            Answer(0x00de_4530, &[Sample(11)]),
            Slot(2, 0x24, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_enum_destructor_paths() {
    Diff::new(entry!(
        0x00df_dc40,
        data_containers::hkx_enum_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0020)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(5), Sample(6)]),
                Slot(2, 0x10, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_destruct_paths() {
    Diff::new(entry!(
        0x00df_dfe0,
        data_containers::hk_monitor_stream_color_table_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(5), Sample(6)]),
                Slot(2, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0002)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0xc), Bits(0x8000_0002)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_bit_field_cleanup_loaded_object_paths() {
    Diff::new(entry!(
        0x00df_e210,
        data_containers::hk_bit_field_cleanup_loaded_object(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexradiusviewer_get_offset_paths() {
    Diff::new(
        entry!(0x00d6_8a70, data_containers::hkpconvexradiusviewer_get_offset(Ptr, u32) -> i32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x20)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(4, 4),
                Set32(Member(0, 0x34), Bits(0x0004_0001)),
                Set32(Member(0, 0x30), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 0), Bits(0x20)),
            ],
            &[
                Arguments(&[At(0), Bits(0x20)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(0x8004_0000)),
                Set32(Member(0, 0x30), Bits(0x3433_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x2020)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(4, 4),
                Region(6, 4),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x30), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 0), Bits(0x20)),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_convex_hull_build_indices_paths() {
    Diff::new(entry!(
        0x00d7_6990,
        data_containers::hkgp_convex_hull_build_indices(Ptr, f32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0xc),
                Region(3, 0x1b6),
                Set32(Member(0, 8), At(3)),
                Answer(0x00d7_d2a0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Region(3, 8),
                Set32(Member(0, 8), At(3)),
                Answer(0x00d7_d2a0, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkstringmap_query_frame_bytes_paths() {
    Diff::new(
        entry!(0x00d8_7600, data_containers::hkstringmap_query_frame_bytes(Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 1),
                Set8(Member(4, 0), Bits(1)),
                Answer(0x00d8_7580, &[Sample(3)]),
                Answer(0x00d8_74b0, &[At(4)]),
                Answer(0x00d8_7440, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 1),
                Set8(Member(4, 0), Zero),
                Answer(0x00d8_7580, &[Sample(3)]),
                Answer(0x00d8_74b0, &[At(4)]),
                Answer(0x00d8_74d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkstringmap_update_frame_bytes_paths() {
    Diff::new(
        entry!(0x00d8_7650, data_containers::hkstringmap_update_frame_bytes(Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(4, 1),
                Region(2, 4),
                Set8(Member(4, 0), Bits(1)),
                Answer(0x00d8_7580, &[Sample(3)]),
                Answer(0x00d8_74b0, &[At(4)]),
                Answer(0x00d8_7440, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x3432_0000)]),
                Region(4, 1),
                Set8(Member(4, 0), Zero),
                Answer(0x00d8_7580, &[Sample(3)]),
                Answer(0x00d8_74b0, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_cached_hash_map_remove_paths() {
    Diff::new(entry!(0x00d8_7820, data_containers::hk_cached_hash_map_remove(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(3, 1),
                    Set8(Member(3, 0), Bits(1)),
                    Answer(0x00d8_7580, &[Sample(2)]),
                    Answer(0x00d8_74b0, &[At(3)]),
                    Answer(0x00d8_76a0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(3, 1),
                    Set8(Member(3, 0), Zero),
                    Answer(0x00d8_7580, &[Sample(2)]),
                    Answer(0x00d8_74b0, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkaabbtree_update_offset_paths() {
    Diff::new(entry!(
        0x00d9_c7d0,
        data_containers::hkaabbtree_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(2, 0x12),
                Set32(Member(0, 0x10), At(2)),
                Set16(Member(2, 0x10), Zero),
                Answer(0x00d9_bb50, &[Sample(4)]),
                Answer(0x00d9_c2d0, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(2, 0x12),
                Set32(Member(0, 0x10), At(2)),
                Set16(Member(2, 0x10), Bits(0x8000)),
                Answer(0x00d9_c2d0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_box_manifold_add_point_paths() {
    Diff::new(
        entry!(0x00db_0960, data_containers::hkp_box_box_manifold_add_point(Ptr, u32, u32, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x22),
                Set8(Member(0, 0x21), Bits(0x19)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x22),
                Region(5, 1),
                Set8(Member(0, 0x21), Bits(1)),
                Set8(Member(5, 0), Bits(2)),
                Answer(0x00db_09b0, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x22),
                Region(5, 1),
                Set8(Member(0, 0x21), Bits(8)),
                Set8(Member(5, 0), Zero),
                Answer(0x00db_09b0, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(0, 0x22),
                Region(5, 1),
                Region(3, 4),
                Set8(Member(0, 0x21), Bits(4)),
                Set8(Member(5, 0), Zero),
                Answer(0x00db_09b0, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkcrc32streamwriter_get_count_paths() {
    Diff::new(entry!(0x00db_7790, data_containers::hkcrc32streamwriter_get_count(u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Bits(0x1f)])]], false)
        .run()
        .assert_same();
}

#[test]
fn hkversionpatchmanager_get_offset_paths() {
    Diff::new(entry!(0x00db_7cb0, data_containers::hkversionpatchmanager_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(0, 8), Bits(u32::MAX)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(0, 8), Bits(u32::MAX)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Bits(u32::MAX)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_data_array_native_as_string_paths() {
    Diff::new(
        entry!(0x00db_bc60, data_containers::hk_data_array_native_as_string(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x5bd6_01d0)]),
                Region(0, 0x20),
                Region(4, 0x14),
                Set32(Member(0, 0x1c), Bits(0x1d)),
                Set32(Member(0, 0x18), Bits(0x0500_6235)),
                Set32(Member(0, 0x10), At(4)),
            ],
            &[
                Arguments(&[At(0), Bits(0x5bd6_01d0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x1f)),
            ],
            &[
                Arguments(&[At(0), Bits(0x5bd6_01d0)]),
                Region(0, 0x20),
                Region(4, 0x14),
                Set32(Member(0, 0x1c), Bits(0x21)),
                Set32(Member(0, 0x18), Bits(0x0500_6235)),
                Set32(Member(0, 0x10), At(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkbinarytagfilewriter_invoke_paths() {
    Diff::new(entry!(
        0x00db_edb0,
        data_containers::hkbinarytagfilewriter_invoke(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0xd)]),
                Answer(0x00db_ec60, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x4000_0005)]),
                Answer(0x00db_ec60, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_version_util_copy_defaults_paths() {
    Diff::new(entry!(
        0x00dc_1070,
        data_containers::hk_version_util_copy_defaults(u32, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(6, 4),
                Answer(0x00d4_70d0, &[Sample(3)]),
                Answer(0x00d2_74c0, &[Sample(4)]),
                Answer(0x00d4_6f00, &[Bits(2), Bits(1)]),
                Answer(0x00d4_6f20, &[At(6)]),
                Answer(0x00d4_6fe0, &[Bits(0x0100_0000)]),
                Answer(0x00d2_7520, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00d4_70d0, &[Sample(3)]),
                Answer(0x00d2_74c0, &[Sample(4)]),
                Answer(0x00d4_6f00, &[Zero]),
                Answer(0x00d2_7520, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(6, 0x14),
                Region(13, 0x14),
                Answer(0x00d4_70d0, &[Sample(3)]),
                Answer(0x00d2_74c0, &[Sample(4)]),
                Answer(
                    0x00d4_6f00,
                    &[Bits(0x0400_0000), Bits(0x0200_0000), Bits(1)],
                ),
                Answer(0x00d4_6f20, &[At(6), At(13)]),
                Answer(0x00d4_6fe0, &[Zero, Zero]),
                Answer(0x00d2_7380, &[Sample(10), Sample(17)]),
                Answer(0x00d4_71c0, &[Sample(11), Sample(18)]),
                Answer(0x00d2_7520, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_map_base_find_key_paths() {
    Diff::new(entry!(0x00dc_3920, data_containers::hk_map_base_find_key(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(u32::MAX), Bits(1)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Set32(Member(0, 8), Bits(0x7000_0001)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0), Bits(u32::MAX), Bits(1)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0xf000_0001)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xffff_fff7), Bits(1)]),
                    Region(0, 0xc),
                    Region(4, 0x18),
                    Set32(Member(0, 8), Bits(0x7000_0001)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(0xffff_fff7)),
                    Set32(Member(4, 0x14), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xe1f1_d917), Bits(1)]),
                    Region(0, 0xc),
                    Region(4, 0x24),
                    Set32(Member(0, 8), Bits(0x7000_0003)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(0xffff_fff7)),
                    Set32(Member(4, 0x20), Bits(u32::MAX)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkdataobjectutil_initialize_m_hash_mod_paths() {
    Diff::new(entry!(
        0x00dc_3980,
        data_containers::hkdataobjectutil_initialize_m_hash_mod(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(u32::MAX)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0xffff_fffe)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 0x14),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), At(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdataobjectutil_invoke_paths() {
    Diff::new(entry!(
        0x00dc_3bd0,
        data_containers::hkdataobjectutil_invoke(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(9)]),
                Answer(0x00dc_39b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x4000_0005)]),
                Answer(0x00dc_39b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdataobjectutil_invoke_2_paths() {
    Diff::new(entry!(
        0x00dc_3cc0,
        data_containers::hkdataobjectutil_invoke_2(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0xd)]),
                Answer(0x00dc_3bf0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x4000_0005)]),
                Answer(0x00dc_3bf0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_default_value_paths() {
    Diff::new(entry!(
        0x00dd_50f0,
        data_containers::initialize_default_value(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x15),
                Set32(Global(0x0101_e2bc), Sample(2)),
                Set32(Global(0x0101_df44), Sample(9)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x15),
                Set32(Global(0x0101_e2bc), Sample(2)),
                Set32(Global(0x0101_81bc), Sample(10)),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0x15),
                Set32(Global(0x0101_e2bc), Sample(2)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_construct_paths() {
    Diff::new(entry!(0x00dd_74b0, data_containers::hk_free_list_construct(Ptr, u32, u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Bits(2), Sample(3), Sample(4)]),
                    Region(0, 0x34),
                    Answer(0x00dd_73d0, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000), Bits(1), Sample(3), Sample(4)]),
                    Region(0, 0x34),
                    Answer(0x00dd_73d0, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_o_archive_invoke_archive_write_32_2_paths() {
    Diff::new(entry!(
        0x00dd_a7c0,
        data_containers::hk_o_archive_invoke_archive_write_32_2(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 4), Bits(2)),
                Set32(Member(1, 0x10), Bits(0xc000_0000)),
                Answer(0x00d6_0940, &[Sample(3), Sample(8)]),
                Answer(0x00dd_a730, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 4), Bits(0x8080_0000)),
                Set32(Member(1, 0x10), Bits(0xc000_0000)),
                Answer(0x00d6_0940, &[Sample(3), Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 4), Bits(0x8080_0000)),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x00d6_0940, &[Sample(3), Sample(8)]),
                Answer(0x00dd_a6b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 4), Bits(0x8080_0000)),
                Set32(Member(1, 0x10), Bits(2)),
                Answer(0x00d6_0940, &[Sample(3), Sample(8)]),
                Answer(0x00dd_a6b0, &[Sample(10), Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkinspectprocess_construct_paths() {
    Diff::new(entry!(0x00dd_b600, data_containers::hkinspectprocess_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(1, 8),
                    Region(10, 4),
                    Region(11, 8),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(1, 0), At(10)),
                    Set32(Member(10, 0), At(11)),
                    Set32(Member(11, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(1, 8),
                    Set32(Member(1, 4), Bits(0x8000_0001)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(1, 8),
                    Region(10, 4),
                    Region(11, 8),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(1, 0), At(10)),
                    Set32(Member(10, 0), At(11)),
                    Set32(Member(11, 4), Bits(1)),
                    Answer(0x00c9_0510, &[Sample(14)]),
                    Answer(0x00cd_13c0, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_8_paths() {
    Diff::new(entry!(0x00df_b2d0, data_containers::construct_8(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(2)]), Region(0, 0x34)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x34)],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x34),
                    Region(6, 0x28),
                    Set32(Member(0, 0x14), At(6)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_3_paths() {
    Diff::new(entry!(0x00d6_ae50, data_containers::construct_3() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn clear_offset_paths() {
    Diff::new(entry!(0x00d7_3400, data_containers::clear_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
}

#[test]
fn clear_paths() {
    Diff::new(entry!(0x00d7_3410, data_containers::clear(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x00d7_3400, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpconvexhull_initialize_implementation_paths() {
    Diff::new(
        entry!(0x00d7_4e50, data_containers::hkgpconvexhull_initialize_implementation(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0xc),
            Region(2, 0xf0),
            Region(1, 0x10),
            Set32(Member(0, 8), At(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_convex_hull_build_paths() {
    Diff::new(
        entry!(0x00d7_71c0, data_containers::hkgp_convex_hull_build(Ptr, Ptr, i32, Ptr) -> i32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0xc),
            Region(3, 0x10),
            Region(4, 0x10),
            Set32(Member(0, 8), At(4)),
            Answer(0x00d8_1510, &[Sample(13)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpconvexhull_initialize_paths() {
    Diff::new(
        entry!(0x00d7_9060, data_containers::hkgpconvexhull_initialize(u32, Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d7_8ea0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_cached_hash_map_get_with_default_paths() {
    Diff::new(
        entry!(0x00d8_7800, data_containers::hk_cached_hash_map_get_with_default(Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d8_7650, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_collision_dispatcher_update_register_agent3_paths() {
    Diff::new(
        entry!(0x00d9_23b0, data_containers::hkp_collision_dispatcher_update_register_agent3(u32) -> u32),
    )
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00cf_bd60, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_cpu_split_simulation_island_job_update_island_call_paths() {
    Diff::new(entry!(
        0x00d9_42f0,
        data_containers::hk_cpu_split_simulation_island_job_update_island_call(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x26),
            Answer(0x00d0_7120, &[Sample(3)]),
            Answer(0x00cb_6060, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_kd_tree_cinfo_hk_kd_tree_cinfo_paths() {
    Diff::new(entry!(0x00d9_76d0, data_containers::hk_kd_tree_cinfo_hk_kd_tree_cinfo(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Global(0x0104_da48), Sample(1)),
                Set32(Global(0x0104_e148), Sample(9)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_kd_tree_collidable_ray_bundle_caster_get_hit_fractions_paths() {
    Diff::new(entry!(
        0x00d9_7a10,
        data_containers::hk_kd_tree_collidable_ray_bundle_caster_get_hit_fractions(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x14),
            Region(2, 0x134),
            Region(1, 0x10),
            Set32(Member(0, 0x10), At(2)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpkdtreecollidableraycaster_initialize_one_f32_paths() {
    Diff::new(entry!(
        0x00d9_8300,
        data_containers::hkpkdtreecollidableraycaster_initialize_one_f32(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x134),
            Set32(Global(0x0101_2068), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn output_array_init_initialize_count_paths() {
    Diff::new(entry!(0x00d9_8390, data_containers::output_array_init_initialize_count(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x134)]], true)
        .run()
        .assert_same();
}

#[test]
fn construct_4_paths() {
    Diff::new(entry!(0x00d9_a040, data_containers::construct_4(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], true)
        .run()
        .assert_same();
}

#[test]
fn hkp_end_of_step_callback_util_construct_paths() {
    Diff::new(
        entry!(0x00d9_e860, data_containers::hkp_end_of_step_callback_util_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x38)]], false)
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(
        0x00d9_ec10,
        data_containers::initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xc), Region(1, 0xc)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_5_paths() {
    Diff::new(entry!(0x00da_0780, data_containers::construct_5() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_6_paths() {
    Diff::new(entry!(0x00da_07d0, data_containers::construct_6() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_list_agent3_initialize_paths() {
    Diff::new(entry!(
        0x00da_6fd0,
        data_containers::hk_list_agent3_initialize(u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x31)]], false)
    .run()
    .assert_same();
}

#[test]
fn update_register_agent_paths() {
    Diff::new(entry!(
        0x00da_7020,
        data_containers::update_register_agent(u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00da_6fd0, &[Sample(1)]),
            Answer(0x00cf_bd60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpgskfagent_update_register_agent_paths() {
    Diff::new(entry!(
        0x00da_cca0,
        data_containers::hkpgskfagent_update_register_agent(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00da_cc70, &[Sample(1)]),
            Answer(0x00cf_bbe0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_gskf_agent_process_collision_no_tim_paths() {
    Diff::new(entry!(
        0x00da_ccd0,
        data_containers::hkp_gskf_agent_process_collision_no_tim(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4)]),
            Region(0, 0xc),
            Region(1, 0xc),
            Region(2, 0xc),
            Answer(0x00cb_22f0, &[Sample(8)]),
            Answer(0x00db_4180, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpboxboxmanifold_clear_offset_paths() {
    Diff::new(entry!(0x00db_0920, data_containers::hkpboxboxmanifold_clear_offset(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x23)]], false)
        .run()
        .assert_same();
}

#[test]
fn construct_7_paths() {
    Diff::new(entry!(0x00db_7c40, data_containers::construct_7() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_data_world_native_wrap_object_paths() {
    Diff::new(entry!(0x00db_b4f0, data_containers::hk_data_world_native_wrap_object(Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00db_b260, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn save_context_save_context_paths() {
    Diff::new(entry!(0x00db_d8a0, data_containers::save_context_save_context(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x4d),
                Region(1, 6),
                Set8(Global(0x011b_7b89), Sample(14)),
                Answer(0x00e0_2bb0, &[Sample(9)]),
                Answer(0x00d8_7790, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn chase_pointers_paths() {
    Diff::new(entry!(
        0x00db_db10,
        data_containers::chase_pointers(u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00dc_1670, &[Sample(3)]),
            Answer(0x00e0_2bb0, &[Sample(4)]),
            Answer(0x00e0_2ef0, &[Sample(5)]),
            Answer(0x00e0_2a80, &[Sample(6)]),
            Answer(0x00e0_2c70, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_data_class_dict_construct_paths() {
    Diff::new(entry!(0x00dc_abb0, data_containers::hk_data_class_dict_construct(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x40),
                Region(1, 0xc),
                Answer(0x00dc_8d70, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_count_3_paths() {
    Diff::new(entry!(
        0x00dc_cf40,
        data_containers::initialize_count_3(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x30)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mesh_shape_construct_paths() {
    Diff::new(entry!(0x00dc_d310, data_containers::hkp_mesh_shape_construct(u32, f32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x54),
                Set32(Global(0x0101_2068), Sample(4)),
                Answer(0x00d2_1410, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_save_contact_points_util_load_contact_points_paths() {
    Diff::new(entry!(
        0x00dc_e7b0,
        data_containers::hkp_save_contact_points_util_load_contact_points(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00dc_ea10, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_4_paths() {
    Diff::new(entry!(
        0x00dd_4b10,
        data_containers::initialize_count_4(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x18), Region(0, 0x20)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_5_paths() {
    Diff::new(entry!(
        0x00dd_4b40,
        data_containers::initialize_count_5(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x18), Region(0, 0x38)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_6_paths() {
    Diff::new(entry!(
        0x00dd_4c70,
        data_containers::initialize_count_6(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x25), Region(0, 0x65)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_7_paths() {
    Diff::new(entry!(
        0x00dd_5150,
        data_containers::initialize_count_7(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Set32(Global(0x0101_6248), Sample(7)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_8_paths() {
    Diff::new(entry!(
        0x00dd_5170,
        data_containers::initialize_count_8(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x18), Region(0, 0x20)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_shape_mediator_split_primitive_paths() {
    Diff::new(entry!(
        0x00dd_5260,
        data_containers::hkp_mopp_shape_mediator_split_primitive(Ptr, Ptr, u32, u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), At(5)]),
            Region(1, 0x14),
            Region(5, 0x14),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_cached_shape_mediator_split_primitive_paths() {
    Diff::new(entry!(
        0x00dd_5630,
        data_containers::hkp_mopp_cached_shape_mediator_split_primitive(
            Ptr, Ptr, u32, u32, u32, Ptr
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), At(5)]),
            Region(1, 0x14),
            Region(5, 0x14),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkfreelist_construct_paths() {
    Diff::new(entry!(0x00dd_7110, data_containers::hkfreelist_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], false)
        .run()
        .assert_same();
}

#[test]
fn hkfreelist_update_offset_paths() {
    Diff::new(entry!(
        0x00dd_7200,
        data_containers::hkfreelist_update_offset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x30),
            Answer(0x00dd_71c0, &[Sample(2), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdisplayserializeistream_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x00dd_ac00,
        data_containers::hkdisplayserializeistream_update_frame_bytes(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Answer(0x00dd_8fe0, &[Sample(2), Sample(4), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_radius_builder_build_display_geometries_paths() {
    Diff::new(entry!(
        0x00de_4420,
        data_containers::hkp_convex_radius_builder_build_display_geometries(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2)]),
            Region(2, 8),
            Answer(0x00de_3090, &[Sample(3)]),
            Answer(0x00de_3520, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_pulley_constraint_data_construct_paths() {
    Diff::new(
        entry!(0x00de_efd0, data_containers::hkp_pulley_constraint_data_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x78)]], true)
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00df_7d00,
        data_containers::initialize_offset_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x44), Region(1, 0x44)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_9_paths() {
    Diff::new(entry!(0x00df_ba10, data_containers::construct_9() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_10_paths() {
    Diff::new(entry!(0x00df_be20, data_containers::construct_10() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_11_paths() {
    Diff::new(entry!(0x00df_c400, data_containers::construct_11() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00d2_1de0, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_12_paths() {
    Diff::new(entry!(0x00df_d800, data_containers::construct_12() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0), Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_13_paths() {
    Diff::new(entry!(0x00df_d9b0, data_containers::construct_13() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_14_paths() {
    Diff::new(entry!(0x00df_e2f0, data_containers::construct_14() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00ce_5360, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_ragdoll_drawer_paths() {
    Diff::new(entry!(0x00d6_9a40, data_containers::construct_ragdoll_drawer(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x00de_4470, &[Sample(1)]),
                Answer(0x00de_5450, &[Sample(2), Sample(3), Sample(4)]),
                Answer(0x00de_4ff0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_ragdoll_drawer_paths() {
    Diff::new(entry!(
        0x00d6_9a80,
        data_containers::destruct_ragdoll_drawer(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00da_2560, &[Sample(1), Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkclassenum_query_crc_writer_construct_paths() {
    Diff::new(
        entry!(0x00db_76c0, data_containers::hkclassenum_query_crc_writer_construct(Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00db_7870, &[Sample(1)]),
            Answer(0x00db_7600, &[Sample(2)]),
            Answer(0x00db_7860, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_data_object_util_to_object_with_registry_paths() {
    Diff::new(entry!(0x00dc_32c0, data_containers::hk_data_object_util_to_object_with_registry(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x00dc_4f20, &[Sample(3)]), Answer(0x00dc_4710, &[Sample(4)]), Answer(0x00dc_43a0, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn read_float_paths() {
    Diff::new(entry!(0x00dc_5bb0, data_containers::read_float(u32) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00dd_8fe0, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tagfile_load_paths() {
    Diff::new(entry!(0x00dc_5d50, data_containers::tagfile_load(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00dc_5f30, &[Sample(4)]),
                Answer(0x00dc_6e50, &[Sample(5)]),
                Answer(0x00dc_6020, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_o_archive_invoke_archive_write_32_paths() {
    Diff::new(entry!(
        0x00dd_a6b0,
        data_containers::hk_o_archive_invoke_archive_write_32(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Answer(0x00d6_0940, &[Sample(3), Sample(5), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpcpuworldraycastjob_query_offset_paths() {
    Diff::new(
        entry!(0x00df_8d60, data_containers::hkpcpuworldraycastjob_query_offset(Ptr, Ptr, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 6),
            Region(0, 0x18),
            Answer(0x00df_8aa0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpcpuworldraycastjob_query_offset_2_paths() {
    Diff::new(
        entry!(0x00df_8db0, data_containers::hkpcpuworldraycastjob_query_offset_2(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(0, 0x10),
            Answer(0x00df_8aa0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpcpuworldraycastjob_query_offset_3_paths() {
    Diff::new(
        entry!(0x00df_8dd0, data_containers::hkpcpuworldraycastjob_query_offset_3(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x10),
            Region(0, 0xc),
            Answer(0x00df_8aa0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}
