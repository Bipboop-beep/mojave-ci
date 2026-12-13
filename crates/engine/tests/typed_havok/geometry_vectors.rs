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

use engine_typed::havok::{geometry_vectors, HAVOK};

#[test]
fn hkpswepttransformdisplayviewer_get_offset_paths() {
    Diff::new(
        entry!(0x00d6_3ff0, geometry_vectors::hkpswepttransformdisplayviewer_get_offset(Ptr, u32) -> i32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(4, 4),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Member(0, 0x30), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(4, 4),
                Region(6, 4),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x30), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 0), Bits(3)),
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
fn hka_key_frame_hierarchy_utility_initialize_paths() {
    Diff::new(entry!(
        0x00d6_b4b0,
        geometry_vectors::hka_key_frame_hierarchy_utility_initialize(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(3, 8),
                Region(4, 0x1d0),
                Region(1, 0x80),
                Region(37, 0x1d0),
                Set32(Member(0, 0), Bits(2)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(37)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_class_member_get_array_member_size_paths() {
    Diff::new(
        entry!(0x00d8_6b40, geometry_vectors::hk_class_member_get_array_member_size(Ptr) -> i32),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x00d8_6b30, &[Bits(0x18)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00d8_6b30, &[Bits(0x118), Zero, Bits(0x19)]),
                Answer(0x00d8_6910, &[Sample(4)]),
                Answer(0x00d4_70d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00d8_6b30, &[Bits(0x118), Bits(0x1f)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set16(Global(0x011b_6ac4), Sample(7)),
                Answer(
                    0x00d8_6b30,
                    &[Bits(0x118), Bits(0x41f), Bits(0x2000_0019), Bits(1)],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sub_solve_paths() {
    Diff::new(entry!(0x00d8_8340, geometry_vectors::sub_solve(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x50),
                    Region(6, 8),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 0x2c), Bits(0x0020_0000)),
                    Set32(Member(0, 0x3c), Bits(0x100)),
                    Set32(Member(0, 0x4c), At(6)),
                    Set32(Member(0, 0x48), Bits(0x3436_0006)),
                    Set32(Member(0, 0x28), Bits(0x0010_0000)),
                    Set32(Member(0, 0x38), Bits(0x400)),
                    Answer(0x00d8_aac0, &[Sample(14), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x20)]),
                    Region(0, 0x50),
                    Region(6, 8),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x3c), Zero),
                    Set32(Member(0, 0x4c), At(6)),
                    Set32(Member(0, 0x48), Bits(0x3436_0006)),
                    Set32(Member(0, 0x28), Bits(0x0010_0000)),
                    Set32(Member(0, 0x38), Bits(0x400)),
                    Answer(0x00d8_aac0, &[Sample(14), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x20)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x3c), Zero),
                    Set32(Member(0, 0x4c), Bits(0x5d10_3300)),
                    Set32(Member(0, 0x48), Bits(0x3920_3301)),
                    Set32(Member(0, 0x28), Bits(0x0010_0000)),
                    Set32(Member(0, 0x38), Bits(0x400)),
                    Answer(0x00d8_aac0, &[Sample(14), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x20)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x3c), Zero),
                    Set32(Member(0, 0x4c), Bits(0x5d10_3300)),
                    Set32(Member(0, 0x48), Bits(0x3920_3301)),
                    Set32(Member(0, 0x28), Bits(0x0010_0000)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x00d8_aac0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkkdtree_initialize_offset_paths() {
    Diff::new(entry!(
        0x00d9_7710,
        geometry_vectors::hkkdtree_initialize_offset(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0001_0000)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(0x8000_0001)),
                Set32(Member(0, 0x1c), Bits(0xdb60)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0000)]),
                Region(0, 0x24),
                Region(3, 0x20),
                Set32(Member(0, 0x20), Bits(2)),
                Set32(Member(0, 0x1c), At(3)),
                Set16(Member(3, 6), Zero),
                Set16(Member(3, 0xe), Zero),
                Set16(Member(3, 0x16), Zero),
                Set16(Member(3, 0x1e), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Region(3, 0x20),
                Set32(Member(0, 0x20), Bits(0x4000_0001)),
                Set32(Member(0, 0x1c), At(3)),
                Set16(Member(3, 6), Bits(0x4000)),
                Set16(Member(3, 0xe), Zero),
                Set16(Member(3, 0x16), Zero),
                Set16(Member(3, 0x1e), Zero),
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
        0x00d9_be50,
        geometry_vectors::hkaabbtree_update_offset(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 0x18),
                Region(2, 0x20),
                Region(4, 0x20),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00d9_a4c0, &[At(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), At(2)]),
                Region(0, 0x18),
                Region(2, 0x20),
                Region(22, 0x20),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00d9_b240, &[Sample(21)]),
                Answer(0x00d9_a4c0, &[At(22)]),
                Answer(0x00d9_afe0, &[Sample(31)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkaabbtree_update_offset_2_paths() {
    Diff::new(
        entry!(0x00d9_d110, geometry_vectors::hkaabbtree_update_offset_2(Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x20),
                Region(0, 0x1c),
                Region(13, 0x30),
                Set32(Member(0, 0x14), Bits(0x7fff_ffff)),
                Answer(0x00d9_cd80, &[Sample(11)]),
                Answer(0x00d9_a4c0, &[At(13)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x20),
                Region(0, 0x1c),
                Set32(Member(0, 0x14), Bits(0x7fff_fffd)),
                Answer(0x00d9_cd80, &[Sample(11)]),
                Answer(0x00d9_ce00, &[Sample(18)]),
                Answer(0x00d9_afe0, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkversionpatchmanager_update_array_reserve_paths() {
    Diff::new(entry!(
        0x00db_a270,
        geometry_vectors::hkversionpatchmanager_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x0801_0000),
                    Bits(0x7f90_9e69),
                    Bits(0x8000_0000),
                    Bits(0x8000_0008),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x0091_2282)),
                Set32(Member(0, 8), Bits(0x0080_8200)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x0801_0000),
                    Bits(0x7f90_9e69),
                    Bits(0x8000_0000),
                    Bits(0x8000_0008),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x0091_2282)),
                Set32(Member(0, 8), Bits(0x0880_8200)),
                Set32(Member(0, 0), Zero),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x0801_0000),
                    Bits(0x5f90_9e69),
                    Bits(0x8000_0000),
                    Bits(0x8000_0008),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x0091_2282)),
                Set32(Member(0, 8), Bits(0x0880_8200)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Bits(0x5f90_9e62), At(4), Bits(2)]),
                Region(0, 0xc),
                Region(4, 0x20),
                Region(9, 0x30),
                Set32(Member(0, 4), Bits(0x8091_2281)),
                Set32(Member(0, 8), Bits(0x0880_8200)),
                Set32(Member(0, 0), At(9)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x07a2_0000),
                    Bits(0x5f90_9e62),
                    Bits(0x0004_0000),
                    Bits(1),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x8091_2281)),
                Set32(Member(0, 8), Bits(0x0880_8200)),
                Set32(Member(0, 0), Bits(0x85e0_0000)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(0x00dd_7c40, geometry_vectors::update_offset(u32, u32, i32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Bits(1), At(3)]),
                    Region(0, 0xc),
                    Region(4, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x8000_0001), At(3)]),
                    Region(3, 4),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x10), At(3)]),
                    Region(0, 0x10),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2), At(3)]),
                    Region(0, 0xc),
                    Region(4, 4),
                    Region(11, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0), Bits(0x343b_0000)),
                    Set32(Member(11, 0), Bits(2)),
                    Answer(0x00dd_7b40, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2), At(3)]),
                    Region(0, 0x14),
                    Region(4, 4),
                    Region(11, 4),
                    Region(13, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0), Bits(0x343b_0000)),
                    Set32(Member(0, 0x10), Bits(0xd69d_0001)),
                    Set32(Member(11, 0), At(13)),
                    Answer(0x00dd_7b40, &[Zero, Bits(0x2000)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2), At(3)]),
                    Region(0, 0x14),
                    Region(11, 4),
                    Region(13, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Bits(0xd69d_0001)),
                    Set32(Member(0, 0xc), At(11)),
                    Set32(Member(11, 0), At(13)),
                    Answer(0x00dd_7b40, &[Zero, Bits(0x2000)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2), At(3)]),
                    Region(0, 0x14),
                    Region(11, 4),
                    Region(13, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Bits(0xd69d_0001)),
                    Set32(Member(0, 0xc), At(11)),
                    Set32(Member(11, 0), At(13)),
                    Answer(0x00dd_7b40, &[Bits(0x0004_0000), Bits(0x400)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hklargeblockallocator_get_offset_paths() {
    Diff::new(
        entry!(0x00dd_8310, geometry_vectors::hklargeblockallocator_get_offset(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Region(4, 0x18),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), At(4)),
                Set32(Member(4, 4), Bits(4)),
                Set32(Member(4, 0x14), Zero),
                Set32(Member(4, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Region(4, 0x18),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x14), Bits(0x3434_0000)),
                Set32(Member(4, 4), Bits(4)),
                Set32(Member(4, 0x14), Zero),
                Set32(Member(4, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hklargeblockallocator_query_in_order_paths() {
    Diff::new(
        entry!(0x00dd_8350, geometry_vectors::hklargeblockallocator_query_in_order(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Zero),
                Answer(0x00dd_7e00, &[Bits(0x1f)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Answer(0x00dd_7e00, &[Bits(0x3f)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Bits(0x4000)),
                Answer(0x00dd_7e00, &[Bits(0x8000_003f)]),
                Answer(0x00dd_8310, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x90), Zero),
                Answer(0x00dd_7e00, &[Bits(0x1e)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hklargeblockallocator_get_offset_2_paths() {
    Diff::new(
        entry!(0x00dd_8c20, geometry_vectors::hklargeblockallocator_get_offset_2(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x3430_00a4)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Region(1, 0x10),
                Region(3, 0x10),
                Set32(Member(0, 0xa8), At(1)),
                Set32(Member(1, 4), At(3)),
                Set32(Member(3, 4), Bits(0x3430_00a4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_subtract_wrapper_paths() {
    Diff::new(entry!(0x00df_9c90, geometry_vectors::update_subtract_wrapper(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Bits(0x0080_0002)),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x8080_0001)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                ],
                &[
                    Arguments(&[At(0), Zero, At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x0080_0001)),
                    Set32(Member(0, 0x48), Bits(0x8080_0001)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                ],
                &[
                    Arguments(&[At(0), Zero, At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x0080_0001)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                ],
                &[
                    Arguments(&[At(0), Zero, At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x7f80_0001)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                    Answer(0x00df_b040, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(1, 0x14),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x7f80_0001)),
                    Set32(Member(1, 0xc), Bits(0xf4ff_f3d0)),
                    Set32(Member(1, 0x10), Bits(0x74ff_f3f9)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                    Answer(0x00df_b040, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2), At(3), At(4)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(1, 0x14),
                    Region(4, 4),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x7f80_0001)),
                    Set32(Member(1, 0xc), Bits(0x74ff_f3d0)),
                    Set32(Member(1, 0x10), Bits(0x74ff_f3f9)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                    Answer(0x00df_b040, &[Zero]),
                    Answer(0x00e2_d1b0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2), At(3), Bits(0x3434_0000)]),
                    Region(3, 0x10),
                    Region(2, 0x34),
                    Region(9, 0x10),
                    Region(14, 0x10),
                    Region(19, 0x10),
                    Region(0, 0x50),
                    Region(1, 0x14),
                    Set32(Member(2, 0x10), At(9)),
                    Set32(Member(2, 0x20), At(14)),
                    Set32(Member(2, 0x30), At(19)),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Bits(0x8080_0001)),
                    Set32(Member(0, 0x48), Bits(0x7f80_0001)),
                    Set32(Member(1, 0xc), Bits(0x74ff_f3d0)),
                    Set32(Member(1, 0x10), Bits(0x74ff_f3f9)),
                    Answer(0x004b_4ab0, &[Sample(24)]),
                    Answer(0x00df_b040, &[Zero]),
                    Answer(0x00e2_d1b0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpsavecontactpointsendianutil_initialize_offset_paths() {
    Diff::new(entry!(
        0x00e0_5ef0,
        geometry_vectors::hkpsavecontactpointsendianutil_initialize_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set8(Member(0, 0x21), Bits(2)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set8(Member(0, 0x21), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultassembler_initialize_offset_paths() {
    Diff::new(entry!(
        0x00e0_6b20,
        geometry_vectors::hkpmoppdefaultassembler_initialize_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3a),
                Region(2, 0x3a),
                Set8(Member(0, 0x39), Zero),
                Set32(Member(0, 0), At(2)),
                Set8(Member(2, 0x39), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_test_triangle_vertex_0_paths() {
    Diff::new(
        entry!(0x00e1_1910, geometry_vectors::hkgpmesh_test_triangle_vertex_0(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Answer(0x00e1_1710, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x30),
                Answer(0x00e1_1710, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_get_mesh_triangle_head_paths() {
    Diff::new(entry!(0x00e1_1960, geometry_vectors::hkgpmesh_get_mesh_triangle_head(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(1, 0x34),
                    Region(3, 0x34),
                    Set32(Member(0, 0x2c), At(1)),
                    Set32(Member(1, 0x30), Bits(0x114c_ffdf)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(3, 0x30), Bits(0x2aaa_309f)),
                    Set32(Member(3, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(1, 0x34),
                    Region(3, 0x34),
                    Set32(Member(0, 0x2c), At(1)),
                    Set32(Member(1, 0x30), Bits(0x182a_b09f)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(3, 0x30), Bits(0x182a_b09f)),
                    Set32(Member(3, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn mesh_update_plane_equations_paths() {
    Diff::new(entry!(
        0x00e1_1a60,
        geometry_vectors::mesh_update_plane_equations(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x30),
                Region(11, 0x30),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Global(0x0126_7e30), Sample(2)),
                Set32(Global(0x0126_7e34), Sample(4)),
                Set32(Global(0x0126_7e38), Sample(6)),
                Set32(Global(0x0126_7e3c), Sample(8)),
                Set32(Member(1, 0), At(11)),
                Set32(Member(11, 0), Zero),
                Answer(0x00e1_1910, &[Sample(10), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_apply_transform_paths() {
    Diff::new(entry!(
        0x00e1_1a90,
        geometry_vectors::mesh_apply_transform(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00e1_1a60, &[Sample(15)]),
                Answer(0x00e1_14c0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x20),
                Region(8, 0x20),
                Set32(Member(0, 0x14), At(2)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(8, 0), Zero),
                Answer(0x00c7_f640, &[Sample(7), Sample(13)]),
                Answer(0x00e1_1a60, &[Sample(15)]),
                Answer(0x00e1_14c0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_apply_scale_paths() {
    Diff::new(entry!(
        0x00e1_1b00,
        geometry_vectors::mesh_apply_scale(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00e1_1a60, &[Sample(17)]),
                Answer(0x00e1_14c0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x18),
                Region(2, 0x20),
                Region(1, 0x10),
                Region(11, 0x20),
                Set32(Member(0, 0x14), At(2)),
                Set32(Member(2, 0), At(11)),
                Set32(Member(11, 0), Zero),
                Answer(0x00e1_1a60, &[Sample(17)]),
                Answer(0x00e1_14c0, &[Sample(18)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_initialize_mesh_vertex_head_paths() {
    Diff::new(entry!(
        0x00e1_1da0,
        geometry_vectors::hkgpmesh_initialize_mesh_vertex_head(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x48),
                Region(4, 0x48),
                Set32(Member(0, 0x14), At(2)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_install_table_and_call_paths() {
    Diff::new(
        entry!(0x00e1_21c0, geometry_vectors::hkgpmesh_install_table_and_call(Ptr, Ptr, Ptr, u32) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(1, 0x10),
                Region(2, 0x10),
                Region(3, 4),
                Answer(0x00d1_d0b0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), Zero]),
                Region(1, 0x10),
                Region(2, 0x10),
                Answer(0x00d1_d0b0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_initialize_mesh_triangle_head_paths() {
    Diff::new(entry!(
        0x00e1_2230,
        geometry_vectors::hkgpmesh_initialize_mesh_triangle_head(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x30),
                Region(3, 0x38),
                Region(5, 0x38),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0x34), Zero),
                Set32(Member(3, 0), At(5)),
                Set32(Member(5, 0x34), Zero),
                Set32(Member(5, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x30),
                Region(3, 0x38),
                Region(5, 0x38),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0x34), Bits(0x80)),
                Set32(Member(3, 0), At(5)),
                Set32(Member(5, 0x34), Zero),
                Set32(Member(5, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_fetch_positions_paths() {
    Diff::new(entry!(0x00e1_2640, geometry_vectors::mesh_fetch_positions(Ptr, Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0x14),
                    Region(1, 0xc),
                    Set32(Member(0, 0x18), Bits(0x4802_0004)),
                    Set32(Member(1, 4), Bits(0xb800_0000)),
                    Set32(Member(1, 8), Bits(0x0001_0003)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c9_08c0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0x14),
                    Region(1, 0xc),
                    Set32(Member(0, 0x18), Bits(0x4802_0004)),
                    Set32(Member(1, 4), Bits(0x3800_0000)),
                    Set32(Member(1, 8), Bits(0x0001_0003)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0x14),
                    Region(1, 0xc),
                    Set32(Member(0, 0x18), Bits(0x4fc4_0004)),
                    Set32(Member(1, 4), Bits(0xb840_0000)),
                    Set32(Member(1, 8), Bits(0x0003_0003)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c9_08c0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0x14),
                    Region(1, 0xc),
                    Region(9, 0x20),
                    Region(8, 0x30),
                    Region(18, 0x20),
                    Set32(Member(0, 0x18), Bits(0x4fff_ffff)),
                    Set32(Member(1, 4), Bits(0xb000_0001)),
                    Set32(Member(1, 8), Bits(0x0003_0003)),
                    Set32(Member(1, 0), At(8)),
                    Set32(Member(0, 0x14), At(9)),
                    Set32(Member(9, 0), At(18)),
                    Set32(Member(18, 0), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_update_frame_bytes_paths() {
    Diff::new(entry!(0x00e1_3660, geometry_vectors::hkgpmesh_update_frame_bytes(Ptr, u32, Ptr, u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), At(2), At(3)]),
                    Region(3, 4),
                    Region(2, 0x10),
                    Answer(0x00e2_2ca0, &[Sample(4)]),
                    Answer(0x00e1_3210, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                    Region(2, 0x10),
                    Answer(0x00e2_2ca0, &[Sample(4)]),
                    Answer(0x00e1_3210, &[Sample(5)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn mesh_get_volume_paths() {
    Diff::new(entry!(0x00e1_36c0, geometry_vectors::mesh_get_volume(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Global(0x0103_4208), Sample(39)),
                    Set32(Global(0x0103_420c), Sample(40)),
                    Answer(0x00e1_2920, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x00e1_2920, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(2, 0x14),
                    Region(3, 0x20),
                    Region(8, 0x20),
                    Region(13, 0x20),
                    Region(18, 4),
                    Region(20, 0x14),
                    Region(21, 0x20),
                    Region(26, 0x20),
                    Region(31, 0x20),
                    Region(36, 4),
                    Set32(Member(0, 0x2c), At(2)),
                    Set32(Member(2, 8), At(3)),
                    Set32(Member(2, 0xc), At(8)),
                    Set32(Member(2, 0x10), At(13)),
                    Set32(Member(2, 0), At(20)),
                    Set32(Member(20, 8), At(21)),
                    Set32(Member(20, 0xc), At(26)),
                    Set32(Member(20, 0x10), At(31)),
                    Set32(Member(20, 0), Zero),
                    Set32(Global(0x0103_4208), Sample(39)),
                    Set32(Global(0x0103_420c), Sample(40)),
                    Answer(0x00e1_2920, &[Bits(0x80)]),
                    Answer(0x00cd_51c0, &[At(18), At(36)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_update_mesh_triangle_head_paths() {
    Diff::new(entry!(
        0x00e1_4fe0,
        geometry_vectors::hkgpmesh_update_mesh_triangle_head(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x102),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x102),
                Region(2, 0x38),
                Region(3, 0x38),
                Set32(Member(0, 0x2c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 0x34), Bits(1)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 0x34), Zero),
                Answer(0x00e1_3f10, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_remove_part_from_classification_paths() {
    Diff::new(entry!(
        0x00e1_5020,
        geometry_vectors::mesh_remove_part_from_classification(Ptr, u32, Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2), Sample(3), Bits(1)]),
                Region(0, 0x102),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x40), Sample(2), Sample(3), Bits(1)]),
                Region(0, 0x102),
                Region(5, 0x34),
                Region(8, 0x20),
                Region(9, 0x20),
                Region(10, 0x20),
                Region(6, 0x34),
                Set32(Member(0, 0x2c), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x30), Bits(0x40)),
                Set32(Member(5, 0xc), At(8)),
                Set32(Member(5, 8), At(9)),
                Set32(Member(5, 0x10), At(10)),
                Set32(Global(0x0106_c2e0), Sample(19)),
                Set32(Member(6, 0), Zero),
                Set32(Member(6, 0x30), Zero),
                Answer(0x00c7_f640, &[Sample(24)]),
                Answer(0x00e2_2ca0, &[Sample(25)]),
                Answer(0x00e1_3210, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3), Zero]),
                Region(0, 0x102),
                Region(5, 0x34),
                Region(8, 0x20),
                Region(9, 0x20),
                Region(10, 0x20),
                Region(6, 0x34),
                Region(30, 0x20),
                Region(31, 0x20),
                Region(32, 0x20),
                Set32(Member(0, 0x2c), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x30), Zero),
                Set32(Member(5, 0xc), At(8)),
                Set32(Member(5, 8), At(9)),
                Set32(Member(5, 0x10), At(10)),
                Set32(Global(0x0106_c2e0), Sample(19)),
                Set32(Member(6, 0), Zero),
                Set32(Member(6, 0x30), Zero),
                Set32(Member(6, 0xc), At(30)),
                Set32(Member(6, 8), At(31)),
                Set32(Member(6, 0x10), At(32)),
                Answer(0x00c7_f640, &[Sample(24), Sample(45)]),
                Answer(0x00e2_2ca0, &[Sample(25), Sample(46)]),
                Answer(0x00e1_3210, &[Sample(26), Sample(47)]),
                Answer(0x00e1_3f10, &[Sample(27), Sample(48)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_mesh_internals_triangle_overlap_add_leaf_paths() {
    Diff::new(
        entry!(0x00e2_2270, geometry_vectors::hkgp_mesh_internals_triangle_overlap_add_leaf(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(2, 0x14),
                Region(3, 0x20),
                Region(8, 0x20),
                Region(13, 0x20),
                Region(0, 8),
                Set32(Member(1, 0x20), At(2)),
                Set32(Member(2, 8), At(3)),
                Set32(Member(2, 0xc), At(8)),
                Set32(Member(2, 0x10), At(13)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x00de_ab10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(2, 0x14),
                Region(3, 0x20),
                Region(8, 0x20),
                Region(13, 0x20),
                Region(0, 8),
                Set32(Member(1, 0x20), At(2)),
                Set32(Member(2, 8), At(3)),
                Set32(Member(2, 0xc), At(8)),
                Set32(Member(2, 0x10), At(13)),
                Set32(Member(0, 4), Zero),
                Answer(0x00de_ab10, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_argument_paths() {
    Diff::new(entry!(
        0x00e2_2640,
        geometry_vectors::hkgpmesh_update_argument(Ptr, u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0x8000_00c2)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xca87_495a)),
                Set32(Member(0, 8), Bits(0x0584_0210)),
                Set32(Member(0, 0), Bits(0xae86_b4c0)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0xd100_06b2)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x2f00_495a)),
                Set32(Member(0, 8), Bits(0x2000_3008)),
                Set32(Member(0, 0), Bits(0xaac0_b4c0)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0xf100_06b2)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x2f00_495a)),
                Set32(Member(0, 8), Bits(0x2000_3008)),
                Set32(Member(0, 0), Bits(0xaac0_b4c0)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Bits(2)]),
                Region(0, 0xc),
                Region(2, 0x10),
                Region(7, 0x20),
                Set32(Member(0, 4), Bits(0xa000_0002)),
                Set32(Member(0, 8), Bits(0x2005)),
                Set32(Member(0, 0), At(7)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x0400_0000), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xa000_0002)),
                Set32(Member(0, 8), Bits(0x2005)),
                Set32(Member(0, 0), Bits(0xffff_fff0)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_array_raw_triangle_append_paths() {
    Diff::new(entry!(
        0x00e2_2970,
        geometry_vectors::hk_array_raw_triangle_append(Ptr, u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0010), Bits(0x8080_0082)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x8000_0010)),
                Set32(Member(0, 8), Bits(0x0040_0050)),
                Set32(Member(0, 0), Bits(0x8000_0210)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0010), Bits(0x8080_0082)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x8000_0010)),
                Set32(Member(0, 8), Bits(0x2040_0050)),
                Set32(Member(0, 0), Bits(0x8000_0210)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0010), Bits(0x8080_0082)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xd000_0010)),
                Set32(Member(0, 8), Bits(0x2040_0050)),
                Set32(Member(0, 0), Bits(0x8000_0210)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Bits(2)]),
                Region(0, 0xc),
                Region(2, 0x60),
                Region(7, 0x70),
                Set32(Member(0, 4), Bits(0x5aaa_aaab)),
                Set32(Member(0, 8), Bits(0x2668_5958)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x007f_fff0), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x5aaa_aaab)),
                Set32(Member(0, 8), Bits(0x2668_5959)),
                Set32(Member(0, 0), Bits(0xffff_fff0)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_argument_2_paths() {
    Diff::new(entry!(
        0x00e2_29f0,
        geometry_vectors::hkgpmesh_update_argument_2(Ptr, u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0x8000_0000)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xe000_0000)),
                Set32(Member(0, 8), Bits(0x3000_0001)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0x8000_0000)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xa000_0000)),
                Set32(Member(0, 8), Bits(0x3000_0001)),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Bits(0x8000_0000)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xe000_0000)),
                Set32(Member(0, 8), Bits(0x1000_0001)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Bits(2)]),
                Region(0, 0xc),
                Region(2, 8),
                Region(7, 0x18),
                Set32(Member(0, 4), Bits(0x4000_0004)),
                Set32(Member(0, 8), Bits(0x1000_0007)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c9_08c0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_test_in_order_paths() {
    Diff::new(entry!(0x00e2_3bb0, geometry_vectors::hkgpmesh_test_in_order(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x21),
                    Region(15, 0x21),
                    Set32(Member(0, 0x34), At(1)),
                    Set8(Member(1, 0x20), Bits(0x10)),
                    Set32(Member(1, 0x14), Bits(4)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(1, 0x1c), Bits(4)),
                    Set32(Member(1, 0), At(15)),
                    Set8(Member(15, 0x20), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(0x00e2_3900, &[Zero, Zero, Zero, Zero, Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x21),
                    Region(15, 0x21),
                    Set32(Member(0, 0x34), At(1)),
                    Set8(Member(1, 0x20), Bits(0x10)),
                    Set32(Member(1, 0x14), Zero),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(1, 0x1c), Bits(4)),
                    Set32(Member(1, 0), At(15)),
                    Set8(Member(15, 0x20), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(0x00e2_3900, &[Zero, Zero, Zero, Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x21),
                    Region(15, 0x21),
                    Set32(Member(0, 0x34), At(1)),
                    Set8(Member(1, 0x20), Bits(0x10)),
                    Set32(Member(1, 0x14), Bits(0x8000_0000)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(1, 0x1c), Zero),
                    Set32(Member(1, 0), At(15)),
                    Set8(Member(15, 0x20), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(0x00e2_3900, &[Zero, Bits(0x8000_0000), Zero, Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x21),
                    Region(15, 0x21),
                    Set32(Member(0, 0x34), At(1)),
                    Set8(Member(1, 0x20), Bits(0x10)),
                    Set32(Member(1, 0x14), Bits(0x8000_0000)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(1, 0x1c), Bits(0x200)),
                    Set32(Member(1, 0), At(15)),
                    Set8(Member(15, 0x20), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(
                        0x00e2_3900,
                        &[Zero, Bits(0x8000_0000), Zero, Zero, Bits(0x8000_0000)],
                    ),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_alignment_table_paths() {
    Diff::new(entry!(
        0x00e3_1010,
        geometry_vectors::update_alignment_table(u8, i32, u32, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x7fff_ffff), Zero, Zero])],
            &[
                Arguments(&[Bits(1), Bits(0x7fff_ffff), Bits(1), At(3)]),
                Region(3, 4),
                Set32(Global(0x010e_b3bc), Sample(4)),
                Set32(Global(0x010e_b3d4), Sample(7)),
                Answer(0x00e3_0ff0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x41), Bits(0xbf0f_fffe), Bits(1), At(3)]),
                Region(3, 4),
                Set32(Global(0x010e_b3bc), Sample(4)),
            ],
            &[
                Arguments(&[Bits(0x41), Bits(1), Bits(1), At(3)]),
                Region(3, 4),
                Set32(Global(0x010e_b3bc), Sample(4)),
                Set32(Global(0x010e_b3d4), Sample(7)),
                Answer(0x00e3_0ff0, &[Sample(8), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_spline_compressed_animation_sample_individual_float_tracks_paths() {
    Diff::new(entry!(
        0x00e3_4490,
        geometry_vectors::hka_spline_compressed_animation_sample_individual_float_tracks(
            Ptr, f32, u32, u32, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Zero, Zero, Bits(0x8000_0000)]),
                Answer(0x00e2_f7c0, &[Sample(5)]),
                Answer(0x00e3_4720, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Bits(2), At(4)]),
                Region(2, 4),
                Region(0, 0x18),
                Region(4, 8),
                Set16(Member(2, 0), Zero),
                Set32(Member(0, 0x14), Bits(0xffff_8001)),
                Set16(Member(2, 2), Bits(0x8000)),
                Answer(0x00e2_f7c0, &[Sample(5)]),
                Answer(0x00e3_4720, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Bits(2), At(4)]),
                Region(2, 4),
                Region(0, 0x78),
                Region(4, 4),
                Region(12, 0x24),
                Region(23, 4),
                Set16(Member(2, 0), Bits(0x8000)),
                Set32(Member(0, 0x14), Bits(0x7fff_8009)),
                Set32(Member(0, 0x68), At(12)),
                Set16(Member(2, 2), Bits(8)),
                Answer(0x00e2_f7c0, &[Sample(5)]),
                Answer(0x00e3_4720, &[Sample(6)]),
                Answer(0x00e5_2fa0, &[Sample(22), At(23)]),
                Answer(0x00e3_3f10, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpstiffspringchaindata_update_memory_router_paths() {
    Diff::new(entry!(
        0x00e3_afb0,
        geometry_vectors::hkpstiffspringchaindata_update_memory_router(Ptr, Ptr, Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2), Sample(3)]),
                Region(0, 0x24),
                Region(4, 0x14),
                Region(1, 0x10),
                Region(9, 0x34),
                Region(2, 0x10),
                Set32(Member(0, 0x20), Bits(0x0aaa_aaab)),
                Set32(Member(0, 0x1c), Bits(0x0aaa_aaab)),
                Set32(Member(0, 0x18), At(9)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Sample(3)]),
                Region(0, 0x24),
                Region(1, 0x10),
                Region(9, 0x34),
                Region(2, 0x10),
                Set32(Member(0, 0x20), Bits(0x1aaa_aaab)),
                Set32(Member(0, 0x1c), Bits(0x0aaa_aaab)),
                Set32(Member(0, 0x18), At(9)),
                Answer(0x00c8_5750, &[Bits(0x3434_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkppoweredchaindata_update_array_reserve_more_paths() {
    Diff::new(entry!(
        0x00e3_b850,
        geometry_vectors::hkppoweredchaindata_update_array_reserve_more(
            Ptr, u32, u32, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2), At(3), Sample(4), Sample(5), Sample(6)]),
                Region(7, 0x14),
                Region(0, 0x24),
                Region(1, 0x10),
                Region(12, 0x5d),
                Region(2, 0x10),
                Region(3, 0x10),
                Set32(Member(0, 0x20), Bits(0x0ccc_cccd)),
                Set32(Member(0, 0x1c), Bits(0x0ccc_cccd)),
                Set32(Member(0, 0x18), At(12)),
                Set32(Global(0x0126_83b0), Sample(44)),
                Set32(Global(0x0126_83b4), Sample(45)),
                Set32(Global(0x0126_83b8), Sample(46)),
                Set32(Global(0x0126_83bc), Sample(47)),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00c9_0940, &[Sample(11)]),
                Answer(0x00c9_0510, &[Sample(38), Sample(40), Sample(42)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3), Sample(4), Sample(5), Sample(6)]),
                Region(7, 0x14),
                Region(0, 0x24),
                Region(1, 0x10),
                Region(12, 0x5d),
                Region(2, 0x10),
                Region(3, 0x10),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x1c), Bits(0x0ccc_cccd)),
                Set32(Member(0, 0x18), At(12)),
                Set32(Global(0x0126_83b0), Sample(44)),
                Set32(Global(0x0126_83b4), Sample(45)),
                Set32(Global(0x0126_83b8), Sample(46)),
                Set32(Global(0x0126_83bc), Sample(47)),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00c9_0510, &[Sample(38), Sample(40), Sample(42)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_array_base_hkx_attribute_splice_into_paths() {
    Diff::new(entry!(
        0x00e5_cdb0,
        geometry_vectors::hk_array_base_hkx_attribute_splice_into(Ptr, u32, i32, i32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x1000_f401),
                    Bits(0xd407_0200),
                    Bits(0xce47_37c8),
                    Bits(1),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x1101_92c4)),
                Set32(Member(0, 8), Bits(0x3a7d_5065)),
                Set32(Member(0, 0), Bits(0x7ff8_5ff8)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x1000_f401),
                    Bits(0xd407_0200),
                    Bits(0xce47_37c8),
                    Bits(1),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xe101_92c4)),
                Set32(Member(0, 8), Bits(0x0e7d_5065)),
                Set32(Member(0, 0), Bits(0x7ff8_5ff8)),
                Answer(0x00d2_cc70, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x1000_f401),
                    Bits(0xb407_0200),
                    Bits(0xce47_37c8),
                    Bits(1),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xe101_92c4)),
                Set32(Member(0, 8), Bits(0x0e7d_5065)),
                Set32(Member(0, 0), Bits(0x7ff8_5ff8)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2), Bits(2), At(4), Bits(1)]),
                Region(0, 0xc),
                Region(9, 0x20),
                Region(4, 8),
                Set32(Member(0, 4), Bits(0x4490_0006)),
                Set32(Member(0, 8), Bits(0x064c_4001)),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0x14), Zero),
                Set32(Member(9, 0x1c), Bits(1)),
                Set32(Member(4, 4), Bits(1)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00cb_0c00, &[Sample(12), Sample(15)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
                Answer(0x00cb_0bd0, &[Sample(17)]),
                Answer(0x00c9_0510, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2), Bits(2), Bits(0x3434_0008), Zero]),
                Region(0, 0xc),
                Region(9, 0x20),
                Set32(Member(0, 4), Bits(0x4490_0007)),
                Set32(Member(0, 8), Bits(0x064c_4001)),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0x14), Zero),
                Set32(Member(9, 0x1c), Bits(1)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00cb_0c00, &[Sample(12), Sample(15)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2), Zero, At(4), Bits(2)]),
                Region(0, 0xc),
                Region(4, 0x10),
                Region(9, 0x20),
                Set32(Member(0, 4), Bits(0x6090_0083)),
                Set32(Member(0, 8), Bits(0x024c_4001)),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0x14), Zero),
                Set32(Member(9, 0x1c), Bits(1)),
                Set32(Member(4, 4), Bits(1)),
                Set32(Member(4, 0xc), Bits(1)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
                Answer(0x00cb_0bd0, &[Sample(17), Sample(20)]),
                Answer(0x00c9_0510, &[Sample(19), Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2), Zero, At(4), Bits(2)]),
                Region(0, 0xc),
                Region(4, 0x10),
                Region(9, 0x20),
                Set32(Member(0, 4), Bits(0x6090_0083)),
                Set32(Member(0, 8), Bits(0x024c_4001)),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0x14), Zero),
                Set32(Member(9, 0x1c), Bits(1)),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0xc), Bits(1)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(16)]),
                Answer(0x00cb_0bd0, &[Sample(17), Sample(20)]),
                Answer(0x00c9_0510, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_dashpot_action_clone_paths() {
    Diff::new(
        entry!(0x00d4_d9d0, geometry_vectors::hkp_dashpot_action_clone(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), Zero]),
                Region(1, 8),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[Zero, At(1), At(2)]),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(1, 4), Bits(2)),
                Set32(Member(2, 4), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 8),
                Region(2, 8),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 0x60),
                Region(9, 8),
                Region(0, 0x60),
                Set32(Member(1, 4), Bits(2)),
                Set32(Member(2, 4), Zero),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(1, 0), At(9)),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00d4_d980, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_angular_dashpot_action_clone_paths() {
    Diff::new(entry!(0x00d4_dc30, geometry_vectors::hkp_angular_dashpot_action_clone(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1), Zero]),
                    Region(1, 8),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[Zero, At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(5, 0x14),
                    Region(6, 4),
                    Region(7, 0x38),
                    Region(9, 8),
                    Region(0, 0x38),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(5, 0x10), At(6)),
                    Set32(Member(1, 0), At(9)),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[At(7)]),
                    Answer(0x00d4_dbe0, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_shift_paths() {
    Diff::new(entry!(
        0x00d5_e100,
        geometry_vectors::initialize_shift(Ptr, Ptr, i32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Bits(0x8000_0000),
                Zero,
                Bits(0x8000_0000),
            ])],
            &[
                Arguments(&[At(0), At(1), Bits(2), At(3)]),
                Region(1, 4),
                Region(0, 0x48),
                Region(5, 0x24),
                Region(6, 4),
                Region(3, 0x20),
                Region(10, 4),
                Set16(Member(1, 0), Bits(0x400)),
                Set32(Member(0, 0x44), At(5)),
                Set32(Member(5, 0x10), At(6)),
                Set16(Member(1, 2), Bits(0x800)),
                Set32(Member(5, 0x20), At(10)),
                Slot(6, 0x3c, &[Sample(7)]),
                Slot(10, 0x3c, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpcontinuousgsk_update_memory_router_paths() {
    Diff::new(entry!(
        0x00db_53f0,
        geometry_vectors::hkpcontinuousgsk_update_memory_router(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x80),
            Region(2, 0xc),
            Region(3, 0xc),
            Region(1, 0x80),
            Region(6, 0x14),
            Region(4, 0x14),
            Region(26, 4),
            Region(7, 0xa4),
            Region(5, 0xa4),
            Set32(Member(0, 0), At(2)),
            Set32(Member(0, 4), At(3)),
            Set32(Member(2, 0), At(4)),
            Set32(Member(2, 8), At(5)),
            Set32(Member(3, 0), At(6)),
            Set32(Member(3, 8), At(7)),
            Set32(Global(0x010c_9300), Sample(35)),
            Set32(Global(0x010c_9304), Sample(36)),
            Slot(4, 0x2c, &[Sample(23)]),
            Answer(0x00c8_5750, &[At(26)]),
            Slot(4, 0x30, &[Sample(29)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_data_class_native_is_super_class_paths() {
    Diff::new(
        entry!(0x00db_b970, geometry_vectors::hk_data_class_native_is_super_class(Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, At(1), Zero]), Region(1, 4)],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 4),
                Region(2, 4),
                Region(7, 4),
                Region(1, 4),
                Slot(0, 8, &[Sample(3), Sample(8)]),
                Slot(2, 8, &[Sample(4)]),
                Answer(0x00cb_0fa0, &[Bits(2), Zero]),
                Slot(2, 0x10, &[At(7)]),
                Slot(7, 8, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_shape_mediator_get_primitives_paths() {
    Diff::new(entry!(
        0x00dd_5210,
        geometry_vectors::hkp_mopp_shape_mediator_get_primitives(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0010)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0010)),
                Slot(2, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 0x1c),
                Set32(Member(0, 8), At(2)),
                Set32(Member(0, 0xc), Bits(2)),
                Slot(2, 8, &[Sample(4)]),
                Slot(2, 0xc, &[Sample(7), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_cached_shape_mediator_get_primitives_paths() {
    Diff::new(entry!(
        0x00dd_55f0,
        geometry_vectors::hkp_mopp_cached_shape_mediator_get_primitives(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x810)]),
                Region(0, 0x1c),
                Region(2, 4),
                Set32(Member(0, 0x14), At(2)),
                Set32(Member(0, 0x18), Bits(0x8000_0003)),
                Slot(2, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c),
                Region(2, 4),
                Region(1, 0x1c),
                Set32(Member(0, 0x14), At(2)),
                Set32(Member(0, 0x18), Bits(2)),
                Slot(2, 8, &[Sample(4)]),
                Slot(2, 0xc, &[Sample(7), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_free_blocks_paths() {
    Diff::new(entry!(0x00dd_71c0, geometry_vectors::hk_free_list_free_blocks(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x10),
                    Region(0, 0x34),
                    Region(5, 4),
                    Region(6, 0x10),
                    Set32(Member(0, 0x30), At(5)),
                    Set32(Member(1, 0), At(6)),
                    Set32(Member(6, 0), Zero),
                    Slot(5, 8, &[Sample(7), Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkfreelist_get_offset_paths() {
    Diff::new(entry!(0x00dd_72a0, geometry_vectors::hkfreelist_get_offset(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x34),
                    Region(1, 8),
                    Region(2, 4),
                    Region(5, 8),
                    Set32(Member(0, 0x30), At(2)),
                    Set32(Member(1, 0), At(5)),
                    Set32(Member(5, 0), Zero),
                    Slot(2, 0x10, &[Sample(4), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkfreelist_initialize_offset_paths() {
    Diff::new(entry!(
        0x00dd_7380,
        geometry_vectors::hkfreelist_initialize_offset(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x7680_0000)]),
                Region(0, 0x34),
                Region(2, 8),
                Region(4, 0x10),
                Region(8, 4),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 4), Bits(0x7680_0001)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(0, 0x30), At(8)),
                Set32(Member(4, 4), Bits(0x7600_0001)),
                Set32(Member(4, 0), Zero),
                Slot(8, 8, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hklocalframe_initialize_frame_bytes_paths() {
    Diff::new(entry!(
        0x00df_6770,
        geometry_vectors::hklocalframe_initialize_frame_bytes(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 4),
            Region(1, 0x10),
            Slot(0, 0xc, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpcpuworldraycastjob_install_table_paths() {
    Diff::new(
        entry!(0x00df_89b0, geometry_vectors::hkpcpuworldraycastjob_install_table(u32, Ptr, Ptr, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x3d),
                Region(2, 0x64),
                Region(3, 0x1c),
                Region(11, 0x54),
                Region(0, 4),
                Set32(Member(1, 0x30), At(11)),
                Set32(Member(2, 0x10), Zero),
                Set8(Member(1, 0x20), Bits(1)),
                Set8(Member(1, 0x3c), Bits(2)),
                Set32(Global(0x0126_ec04), Sample(20)),
                Slot(0, 0x5c, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x3d),
                Region(2, 0x64),
                Region(3, 0x1c),
                Region(11, 0x54),
                Region(0, 4),
                Set32(Member(1, 0x30), At(11)),
                Set8(Member(1, 0x20), Zero),
                Set8(Member(1, 0x3c), Bits(2)),
                Set32(Global(0x0126_ec04), Sample(20)),
                Slot(0, 0x5c, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x3d),
                Region(2, 0x64),
                Region(3, 0x1c),
                Region(11, 0x54),
                Region(0, 4),
                Set32(Member(1, 0x30), At(11)),
                Set32(Member(2, 0x10), Bits(0x4000_0000)),
                Set8(Member(1, 0x20), Bits(1)),
                Set8(Member(1, 0x3c), Bits(2)),
                Set32(Global(0x0126_ec04), Sample(20)),
                Slot(0, 0x5c, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x3433_0000)]),
                Region(1, 0x3d),
                Region(2, 0x64),
                Region(11, 0x54),
                Region(0, 4),
                Set32(Member(1, 0x30), At(11)),
                Set8(Member(1, 0x20), Zero),
                Set8(Member(1, 0x3c), Zero),
                Slot(0, 0x5c, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Zero]),
                Region(1, 0x3d),
                Region(2, 0x64),
                Region(11, 0x54),
                Region(0, 4),
                Set32(Member(1, 0x30), At(11)),
                Set8(Member(1, 0x20), Zero),
                Set8(Member(1, 0x3c), Bits(1)),
                Set32(Global(0x0126_ec04), Sample(20)),
                Slot(0, 0x5c, &[Sample(34)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_attribute_group_destructor_paths() {
    Diff::new(entry!(
        0x00df_d840,
        geometry_vectors::hkx_attribute_group_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x10),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(0x0008_7fc0)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x10),
                Region(4, 0x10),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(4, 0xc), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(7), Sample(10), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x10),
                Region(4, 0x10),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(4, 0xc), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(7), Sample(10), Sample(13)]),
                Slot(2, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_packfile_data_get_contents_pointer_paths() {
    Diff::new(
        entry!(0x00e0_55f0, geometry_vectors::hkp_packfile_data_get_contents_pointer(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x1000_0000), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0000), Zero]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Zero),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Answer(0x00e0_5240, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), Zero]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), Zero]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), Bits(0x1000_0000)]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
                Answer(0x00e0_5950, &[Bits(0x3c01)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), At(2)]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Region(13, 0x24),
                Region(2, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Set32(Member(0, 0x18), Bits(0x2000_0004)),
                Set32(Member(0, 0x10), At(13)),
                Set32(Member(13, 0x18), Bits(u32::MAX)),
                Set32(Member(13, 0x20), Bits(u32::MAX)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
                Answer(0x00e0_5950, &[Bits(0x2000_0002)]),
                Slot(2, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), At(2)]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Region(13, 0x24),
                Region(2, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Set32(Member(0, 0x18), Bits(0x2000_0004)),
                Set32(Member(0, 0x10), At(13)),
                Set32(Member(13, 0x18), Bits(u32::MAX)),
                Set32(Member(13, 0x20), Bits(u32::MAX)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
                Answer(0x00e0_5950, &[Bits(0x2000_0002)]),
                Slot(2, 0x10, &[Bits(0x8000_0000)]),
                Answer(0x00d8_74d0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), At(2)]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Region(13, 0x18),
                Region(2, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x10), At(13)),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
                Answer(0x00e0_5950, &[Bits(2)]),
                Slot(2, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000), At(2)]),
                Region(0, 0x30),
                Region(5, 4),
                Region(8, 4),
                Region(13, 0x28),
                Region(2, 4),
                Set32(Member(0, 8), Bits(0x0040_0000)),
                Set32(Member(0, 0x2c), At(5)),
                Set8(Member(8, 0), Bits(0x80)),
                Set32(Member(0, 0x18), Bits(4)),
                Set32(Member(0, 0x10), At(13)),
                Set32(Member(13, 0x18), Bits(u32::MAX)),
                Set32(Member(13, 0x20), Zero),
                Answer(0x00cb_1930, &[Sample(4)]),
                Slot(5, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
                Answer(0x00e0_5240, &[Zero]),
                Answer(0x00e0_5950, &[Bits(2)]),
                Slot(2, 0x10, &[Zero, Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkmonitorstreamanalyzer_update_argument_paths() {
    Diff::new(entry!(
        0x00e0_f710,
        geometry_vectors::hkmonitorstreamanalyzer_update_argument(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Zero]),
                Region(3, 0x14),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(0x0800_0041)),
                Set32(Member(0, 4), Bits(0xa000_0000)),
                Set32(Member(0, 0), Bits(0x2200_1000)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Zero]),
                Region(3, 0x14),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(0x2800_0041)),
                Set32(Member(0, 4), Bits(0xa000_0000)),
                Set32(Member(0, 0), Bits(0x2200_1000)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Zero]),
                Region(3, 0x14),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(0x1800_0041)),
                Set32(Member(0, 4), Bits(0xa000_0000)),
                Set32(Member(0, 0), Bits(0x2200_1000)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xeaaa_aaae), Bits(0x7fff_fffe)]),
                Region(3, 0x14),
                Region(0, 0x20),
                Region(9, 0x14),
                Region(8, 0x28),
                Region(15, 0x14),
                Set32(Member(0, 8), Bits(0x3aa6_2587)),
                Set32(Member(0, 4), Bits(0x6aaa_aaae)),
                Set32(Member(0, 0), At(8)),
                Set32(Member(9, 0x10), Zero),
                Set32(Member(8, 0x18), Bits(0x8000_0000)),
                Set32(Member(15, 0x10), Bits(0x3440_0000)),
                Set32(Member(8, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xeaaa_aaae), Bits(0x7fff_fffe)]),
                Region(3, 0x14),
                Region(0, 0x20),
                Region(9, 0x14),
                Region(8, 0x28),
                Region(10, 4),
                Region(15, 0x14),
                Set32(Member(0, 8), Bits(0x3aa6_2587)),
                Set32(Member(0, 4), Bits(0x6aaa_aaae)),
                Set32(Member(0, 0), At(8)),
                Set32(Member(9, 0x10), At(10)),
                Set32(Member(8, 0x18), Zero),
                Set32(Member(15, 0x10), Bits(0x3440_0000)),
                Set32(Member(8, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Slot(10, 0x10, &[Sample(14)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x380e_32c1), Bits(0x0994_f681)]),
                Region(3, 0x14),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(0x31a1_a8c1)),
                Set32(Member(0, 4), Bits(0x41a3_2942)),
                Set32(Member(0, 0), Bits(0x2000_8104)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x5555_555a)]),
                Region(3, 0x14),
                Region(0, 0x20),
                Region(8, 0x38),
                Set32(Member(0, 8), Bits(0x1925_24c1)),
                Set32(Member(0, 4), Bits(0x5555_5558)),
                Set32(Member(0, 0), At(8)),
                Set32(Member(8, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x5555_5559)]),
                Region(3, 0x14),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(0x1925_24c1)),
                Set32(Member(0, 4), Bits(0x5555_5558)),
                Set32(Member(0, 0), Bits(0xffff_ffe0)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00e0_ccf0, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn shape_bridge_convert_vertex_ids_to_vertices_paths() {
    Diff::new(entry!(0x00e2_2480, geometry_vectors::shape_bridge_convert_vertex_ids_to_vertices(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,4), Set32(Global(0x0101_2068),Sample(4)), Set32(Global(0x0101_1d78),Sample(5)), Slot(0,4, &[Sample(6)])]], true).run().assert_same();
}

#[test]
fn hkgpmesh_initialize_paths() {
    Diff::new(entry!(0x00e2_3a60, geometry_vectors::hkgpmesh_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(1, 8),
                    Region(3, 4),
                    Region(10, 8),
                    Region(8, 8),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), At(10)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0xc, &[At(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(1, 8),
                    Region(10, 8),
                    Region(8, 8),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 8), Bits(0xa000_0000)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(0, 0), Bits(0x3438_0000)),
                    Set32(Member(1, 0), At(10)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(1, 8),
                    Region(3, 4),
                    Region(10, 8),
                    Region(8, 8),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(0, 0), Bits(0x3438_0000)),
                    Set32(Member(1, 0), At(10)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                    Slot(3, 0xc, &[At(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(1, 8),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 4), Bits(0x8000_0002)),
                    Set32(Member(0, 0), Bits(0x3438_0000)),
                    Set32(Member(1, 0), Bits(0x343a_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn per_track_compression_params_destructor_paths() {
    Diff::new(entry!(
        0x00e3_2cf0,
        geometry_vectors::per_track_compression_params_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_spline_compressed_animation_destructor_paths() {
    Diff::new(entry!(
        0x00e3_45a0,
        geometry_vectors::hka_spline_compressed_animation_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x80),
            Region(2, 0x14),
            Region(3, 4),
            Region(8, 0x14),
            Region(14, 0x14),
            Region(20, 0x14),
            Region(26, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x7c), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x70), Bits(0x8000_0000)),
            Set32(Member(14, 0x10), Zero),
            Set32(Member(0, 0x64), Bits(0x8000_0000)),
            Set32(Member(20, 0x10), Zero),
            Set32(Member(0, 0x58), Bits(0x8000_0000)),
            Set32(Member(26, 0x10), Zero),
            Set32(Member(0, 0x4c), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(2), At(8), At(14), At(20), At(26)]),
            Slot(3, 0x10, &[Sample(7)]),
            Answer(0x00df_b720, &[Sample(32)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_gun_construct_paths() {
    Diff::new(entry!(0x00e4_6f90, geometry_vectors::hkp_ball_gun_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x54),
                    Region(18, 0x14),
                    Region(19, 4),
                    Set32(Global(0x0101_df44), Sample(3)),
                    Set32(Global(0x0104_ef80), Sample(5)),
                    Set32(Global(0x0101_b268), Sample(7)),
                    Set32(Member(18, 0x10), At(19)),
                    Answer(0x00e4_6660, &[Sample(2)]),
                    Answer(0x00cb_0c10, &[Sample(17)]),
                    Answer(0x00c8_5750, &[At(18)]),
                    Slot(19, 4, &[Bits(1)]),
                    Answer(0x00e4_6e80, &[Sample(21)]),
                    Answer(0x00e4_5460, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x54),
                    Region(18, 0x14),
                    Region(19, 4),
                    Set32(Global(0x0101_df44), Sample(3)),
                    Set32(Global(0x0104_ef80), Sample(5)),
                    Set32(Global(0x0101_b268), Sample(7)),
                    Set32(Member(18, 0x10), At(19)),
                    Answer(0x00e4_6660, &[Sample(2)]),
                    Answer(0x00cb_0c10, &[Sample(17)]),
                    Answer(0x00c8_5750, &[At(18)]),
                    Slot(19, 4, &[Zero]),
                    Answer(0x00e4_5460, &[Sample(23)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_ostream_update_find_attribute_paths() {
    Diff::new(
        entry!(0x00e5_ca80, geometry_vectors::hk_ostream_update_find_attribute(Ptr, u32, u8, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), At(3)]),
                Region(4, 0xc),
                Region(5, 0x10),
                Region(3, 0x10),
                Set32(Member(4, 8), At(5)),
                Answer(0x00e5_c650, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Bits(0x3433_0000)]),
                Region(20, 4),
                Set32(Global(0x0126_8360), At(20)),
                Answer(0x00e5_c650, &[Zero]),
                Answer(0x00cb_1600, &[Sample(14)]),
                Answer(
                    0x00cc_01c0,
                    &[Sample(15), Sample(16), Sample(17), Sample(19)],
                ),
                Answer(0x00cc_05a0, &[Sample(18)]),
                Slot(20, 0xc, &[Sample(21)]),
                Answer(0x00cc_00e0, &[Sample(22)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Bits(0x3433_0000)]),
                Answer(0x00e5_c650, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_angular_dashpot_action_construct_paths() {
    Diff::new(
        entry!(0x00d4_dbe0, geometry_vectors::hkp_angular_dashpot_action_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x38),
            Set32(Global(0x0101_e2bc), Sample(5)),
            Set32(Global(0x0101_3ea4), Sample(8)),
            Set32(Global(0x010c_71b0), Sample(10)),
            Set32(Global(0x010c_71b4), Sample(12)),
            Set32(Global(0x010c_71b8), Sample(14)),
            Set32(Global(0x010c_71bc), Sample(16)),
            Answer(0x00cf_4d80, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_wheel_constraint_data_constructor_paths() {
    Diff::new(
        entry!(0x00d4_edc0, geometry_vectors::hkp_wheel_constraint_data_constructor(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x133),
            Set32(Global(0x0102_295c), Sample(5)),
            Set32(Global(0x0101_6248), Sample(8)),
            Answer(0x00d4_f000, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn prismatic_constructor_paths() {
    Diff::new(entry!(0x00d4_fe80, geometry_vectors::prismatic_constructor(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Set32(Global(0x0104_e148), Sample(38)),
                Set32(Global(0x0104_da48), Sample(41)),
                Answer(0x00d4_ff60, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpgenericconstraintdata_update_linear_bilateral_paths() {
    Diff::new(entry!(
        0x00d5_03c0,
        geometry_vectors::hkpgenericconstraintdata_update_linear_bilateral(
            Ptr, Ptr, Ptr, Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3), Sample(4), Sample(5)]),
            Region(3, 0xbc),
            Answer(0x00dc_f280, &[Sample(14), Sample(15), Sample(16)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_constraint_info_paths() {
    Diff::new(entry!(
        0x00d5_0520,
        geometry_vectors::get_constraint_info(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x18), Region(0, 0x28)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpgenericconstraintdata_update_angular_bilateral_paths() {
    Diff::new(entry!(
        0x00d5_0e10,
        geometry_vectors::hkpgenericconstraintdata_update_angular_bilateral(
            Ptr, Ptr, Ptr, Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3), Sample(4), Sample(5)]),
            Region(3, 0xbc),
            Answer(0x00dc_ee80, &[Sample(18), Sample(27), Sample(32)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_and_socket_constraint_data_set_in_body_space_paths() {
    Diff::new(entry!(
        0x00d5_41b0,
        geometry_vectors::hkp_ball_and_socket_constraint_data_set_in_body_space(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x10),
            Region(0, 0x40),
            Region(2, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_cylinder_shape_get_centre_impl_paths() {
    Diff::new(entry!(
        0x00d5_7830,
        geometry_vectors::hkp_cylinder_shape_get_centre_impl(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x40),
            Region(1, 0x10),
            Set32(Global(0x0101_6248), Sample(10)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_cylinder_shape_get_first_vertex_paths() {
    Diff::new(entry!(
        0x00d5_7870,
        geometry_vectors::hkp_cylinder_shape_get_first_vertex(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x40), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_vertices_shape_get_centre_impl_paths() {
    Diff::new(entry!(
        0x00d5_8d20,
        geometry_vectors::hkp_convex_vertices_shape_get_centre_impl(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x40), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvextransformshape_initialize_count_paths() {
    Diff::new(entry!(
        0x00d5_d770,
        geometry_vectors::hkpconvextransformshape_initialize_count(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x40), Region(0, 0x60)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_transform_shape_constructor_paths() {
    Diff::new(entry!(0x00d5_d7a0, geometry_vectors::hkp_convex_transform_shape_constructor(Ptr, Ptr, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), At(1), At(2), Sample(3)]), Region(1,0x14), Region(0,0x60), Region(2,0x40), Answer(0x00c9_e340, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn hkpbuildjacobianfromatoms_initialize_offset_paths() {
    Diff::new(
        entry!(0x00d7_1f90, geometry_vectors::hkpbuildjacobianfromatoms_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x80), Region(0, 0x80)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpconvexhull_update_offset_paths() {
    Diff::new(entry!(0x00d7_69c0, geometry_vectors::hkgpconvexhull_update_offset(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Global(0x0101_1d78), Sample(5)),
                Answer(0x00d7_68b0, &[Sample(6)]),
                Answer(0x00d7_6840, &[Sample(7)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpconvexhull_update_paths() {
    Diff::new(entry!(0x00d7_7320, geometry_vectors::hkgpconvexhull_update(Ptr, Ptr, i32, Ptr, Ptr) -> i32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), At(4)]),
                Region(0, 0xc),
                Region(4, 0x10),
                Region(5, 0xf0),
                Region(3, 0x10),
                Set32(Member(0, 8), At(5)),
                Answer(0x00d8_1510, &[Sample(22)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(0x00d9_a4e0, geometry_vectors::initialize_offset_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x28), Region(0, 0x28)]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_shape_display_builder_build_display_geometries_paths() {
    Diff::new(entry!(
        0x00de_0f90,
        geometry_vectors::hkp_shape_display_builder_build_display_geometries(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2)]),
            Region(2, 8),
            Answer(0x00dd_fbb0, &[Sample(3)]),
            Answer(0x00dd_fd10, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_step_paths() {
    Diff::new(entry!(
        0x00de_4950,
        geometry_vectors::initialize_step(Ptr, f32, f32, f32, u32, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[
                At(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                At(5),
                At(6),
                At(7),
            ]),
            Region(5, 0x10),
            Region(0, 0xa0),
            Region(6, 0x10),
            Region(7, 0x10),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdisplayplane_initialize_offset_paths() {
    Diff::new(entry!(
        0x00de_4ee0,
        geometry_vectors::hkdisplayplane_initialize_offset(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), At(3), At(4)]),
            Region(1, 0x10),
            Region(0, 0xa0),
            Region(3, 0x10),
            Region(2, 0x10),
            Region(4, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_step_2_paths() {
    Diff::new(entry!(
        0x00de_5370,
        geometry_vectors::initialize_step_2(Ptr, f32, f32, u32, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), At(4), At(5)]),
            Region(0, 0x8c),
            Region(5, 0x10),
            Region(4, 0x10),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix4_update_paths() {
    Diff::new(entry!(0x00de_8c50, geometry_vectors::hk_matrix4_update(Ptr, Ptr, f32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x40),
                Region(0, 0x40),
                Answer(0x00de_8910, &[Sample(35)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_paths() {
    Diff::new(entry!(0x00de_8e50, geometry_vectors::update(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Answer(0x00de_8da0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(
        0x00de_90f0,
        geometry_vectors::initialize_count(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x40), Region(0, 0x40)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn point_to_path_construct_paths() {
    Diff::new(entry!(0x00de_e750, geometry_vectors::point_to_path_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb0),
                Answer(0x00d2_1ce0, &[Sample(40)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_simple_localframe_set_local_transform_paths() {
    Diff::new(entry!(
        0x00df_6580,
        geometry_vectors::hk_simple_localframe_set_local_transform(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x40), Region(0, 0x50)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_simple_localframe_get_local_position_paths() {
    Diff::new(entry!(
        0x00df_65b0,
        geometry_vectors::hk_simple_localframe_get_local_position(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x50), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_simple_localframe_get_local_transform_paths() {
    Diff::new(entry!(
        0x00df_67a0,
        geometry_vectors::hk_simple_localframe_get_local_transform(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x50), Region(1, 0x40)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultassembler_initialize_count_paths() {
    Diff::new(entry!(
        0x00e0_7d60,
        geometry_vectors::hkpmoppdefaultassembler_initialize_count(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x25), Region(0, 0x75)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_initialize_triangle_vertex_0_paths() {
    Diff::new(entry!(
        0x00e1_1630,
        geometry_vectors::hkgpmesh_initialize_triangle_vertex_0(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x14),
            Region(2, 0x20),
            Region(3, 0x20),
            Region(4, 0x20),
            Region(0, 0x10),
            Set32(Member(1, 8), At(2)),
            Set32(Member(1, 0xc), At(3)),
            Set32(Member(1, 0x10), At(4)),
            Set32(Global(0x0106_c2e0), Sample(13)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_paths() {
    Diff::new(entry!(
        0x00e1_1b40,
        geometry_vectors::hkgpmesh_update(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x30),
            Set32(Global(0x0126_83a0), Sample(2)),
            Set32(Global(0x0126_83a4), Sample(3)),
            Set32(Global(0x0126_83a8), Sample(4)),
            Set32(Global(0x0126_83ac), Sample(5)),
            Answer(0x00e1_1a90, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_2_paths() {
    Diff::new(entry!(
        0x00e1_1ca0,
        geometry_vectors::hkgpmesh_update_2(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x10),
            Set32(Global(0x0126_8370), Sample(2)),
            Set32(Global(0x0126_8374), Sample(3)),
            Set32(Global(0x0126_8378), Sample(4)),
            Set32(Global(0x0126_837c), Sample(5)),
            Set32(Global(0x0126_8380), Sample(6)),
            Set32(Global(0x0126_8384), Sample(7)),
            Set32(Global(0x0126_8388), Sample(8)),
            Set32(Global(0x0126_838c), Sample(9)),
            Set32(Global(0x0126_8390), Sample(10)),
            Set32(Global(0x0126_8394), Sample(11)),
            Set32(Global(0x0126_8398), Sample(12)),
            Set32(Global(0x0126_839c), Sample(13)),
            Answer(0x00e1_1a90, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_check_triangle_overlap_paths() {
    Diff::new(entry!(0x00e1_2260, geometry_vectors::mesh_check_triangle_overlap(Ptr, Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(1, 0x10),
                Region(2, 0x10),
                Region(3, 0x10),
                Answer(0x00cb_eb70, &[Sample(16)]),
                Answer(0x00d1_d570, &[Sample(17)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn mesh_reset_paths() {
    Diff::new(entry!(0x00e1_57f0, geometry_vectors::mesh_reset(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x102),
                Set32(Global(0x0126_7e30), Sample(2)),
                Set32(Global(0x0126_7e34), Sample(4)),
                Set32(Global(0x0126_7e38), Sample(6)),
                Set32(Global(0x0126_7e3c), Sample(8)),
                Answer(0x00e1_14c0, &[Sample(1)]),
                Answer(0x00e2_34e0, &[Sample(10), Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgp_mesh_triangle_shape_get_bounding_box_paths() {
    Diff::new(
        entry!(0x00e2_1fc0, geometry_vectors::hkgp_mesh_triangle_shape_get_bounding_box(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Region(2, 0x14),
            Region(3, 0x20),
            Region(8, 0x20),
            Region(13, 0x20),
            Set32(Member(0, 4), At(2)),
            Set32(Member(2, 8), At(3)),
            Set32(Member(2, 0xc), At(8)),
            Set32(Member(2, 0x10), At(13)),
            Answer(0x00cb_eb70, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_frame_bytes_2_paths() {
    Diff::new(entry!(
        0x00e2_7c90,
        geometry_vectors::hkgpmesh_update_frame_bytes_2(Ptr, Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0101_1d78), Sample(5)),
            Set32(Global(0x0101_2068), Sample(6)),
            Set32(Global(0x0126_8370), Sample(8)),
            Set32(Global(0x0126_8374), Sample(9)),
            Set32(Global(0x0126_8378), Sample(10)),
            Set32(Global(0x0126_837c), Sample(11)),
            Set32(Global(0x0126_8380), Sample(12)),
            Set32(Global(0x0126_8384), Sample(13)),
            Set32(Global(0x0126_8388), Sample(14)),
            Set32(Global(0x0126_838c), Sample(15)),
            Set32(Global(0x0126_8390), Sample(16)),
            Set32(Global(0x0126_8394), Sample(17)),
            Set32(Global(0x0126_8398), Sample(18)),
            Set32(Global(0x0126_839c), Sample(19)),
            Set32(Global(0x0126_83a0), Sample(20)),
            Set32(Global(0x0126_83a4), Sample(21)),
            Set32(Global(0x0126_83a8), Sample(22)),
            Set32(Global(0x0126_83ac), Sample(23)),
            Answer(0x00cd_9d10, &[Sample(7)]),
            Answer(0x00cb_2d90, &[Sample(24)]),
            Answer(0x00de_90f0, &[Sample(25)]),
            Answer(0x00e2_7850, &[Sample(26)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn center_wheel_contact_point_paths() {
    Diff::new(entry!(
        0x00e3_6900,
        geometry_vectors::center_wheel_contact_point(Ptr, u32, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0x14),
            Region(3, 0x10),
            Answer(0x00c7_f690, &[Sample(5)]),
            Answer(0x00c7_f640, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpvehicleinstance_construct_paths() {
    Diff::new(entry!(
        0x00e3_70b0,
        geometry_vectors::hkpvehicleinstance_construct(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xd8),
            Set32(Global(0x0126_7e30), Sample(1)),
            Set32(Global(0x0126_7e34), Sample(3)),
            Set32(Global(0x0126_7e38), Sample(5)),
            Set32(Global(0x0126_7e3c), Sample(7)),
            Set32(Global(0x010c_7190), Sample(9)),
            Set32(Global(0x010c_7194), Sample(11)),
            Set32(Global(0x010c_7198), Sample(13)),
            Set32(Global(0x010c_719c), Sample(15)),
            Set32(Global(0x0101_2068), Sample(35)),
            Set32(Global(0x0101_1d78), Sample(36)),
            Set32(Global(0x010c_71b0), Sample(43)),
            Set32(Global(0x010c_71b4), Sample(45)),
            Set32(Global(0x010c_71b8), Sample(47)),
            Set32(Global(0x010c_71bc), Sample(49)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_handle_fixed_ground_accum_paths() {
    Diff::new(entry!(
        0x00e3_7160,
        geometry_vectors::hkp_vehicle_instance_handle_fixed_ground_accum(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2, 0x80)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_step_3_paths() {
    Diff::new(entry!(
        0x00e3_c9e0,
        geometry_vectors::initialize_step_3(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0xf0)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel_paths() {
    Diff::new(entry!(
        0x00e4_1eb0,
        geometry_vectors::hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x70),
            Region(0, 0x14),
            Answer(0x00cf_26b0, &[Sample(13)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkplinearparametriccurve_construct_paths() {
    Diff::new(
        entry!(0x00e4_8030, geometry_vectors::hkplinearparametriccurve_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x38),
            Set32(Global(0x0101_1d78), Sample(1)),
            Set32(Global(0x0101_3ea4), Sample(2)),
            Set32(Global(0x0101_2068), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_array_construct_paths() {
    Diff::new(entry!(0x00e4_87a0, geometry_vectors::hk_array_construct(Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Set32(Global(0x010e_a628), Sample(3)),
                Set32(Global(0x010e_c1b0), Sample(9)),
                Answer(0x00e5_d040, &[Sample(13)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpbuildjacobianfromatoms_invoke_offset_paths() {
    Diff::new(entry!(
        0x00d6_ced0,
        geometry_vectors::hkpbuildjacobianfromatoms_invoke_offset(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 8),
            Set8(Member(0, 3), Bits(1)),
            Set32(Global(0x010c_794c), Sample(7)),
            Answer(0x00d6_c630, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpsolver_get_byte_table_paths() {
    Diff::new(entry!(0x00d9_21d0, geometry_vectors::hkpsolver_get_byte_table(u32) -> u8))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set8(Member(0, 0), Bits(1)),
                Set8(Global(0x011b_9435), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}
