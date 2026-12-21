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

use engine_typed::ai::{combat_groups, AI};

#[test]
fn combatgroup_update_game_time_now_paths() {
    Diff::new(entry!(
        0x0098_62e0,
        combat_groups::combatgroup_update_game_time_now(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero]), Region(0, 0x2d)],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x48),
                Region(1, 8),
                Answer(0x0099_0320, &[Sample(4)]),
                Answer(0x0098_a3c0, &[Sample(5)]),
                Slot(1, 4, &[Sample(6)]),
                Answer(0x0043_5dd0, &[Sample(9)]),
                Answer(0x0043_5de0, &[Sample(10)]),
                Answer(0x0098_63b0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_invoke_member_count_paths() {
    Diff::new(entry!(
        0x0098_6b70,
        combat_groups::combatgroup_invoke_member_count(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0099_0890, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(4, 4),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(2), At(4)]),
                Slot(2, 0x3fc, &[Sample(3)]),
                Slot(4, 0x3fc, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_update_counts_paths() {
    Diff::new(entry!(
        0x0098_ce80,
        combat_groups::combat_group_update_counts(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x154),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x154),
                Region(5, 4),
                Region(9, 4),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(5), At(9)]),
                Slot(5, 0x428, &[Zero]),
                Slot(9, 0x428, &[Bits(1)]),
                Answer(0x0040_13e0, &[Bits(1)]),
                Answer(0x0098_1990, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x154),
                Region(5, 4),
                Region(9, 4),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(5), At(9)]),
                Slot(5, 0x428, &[Bits(0x8000_0000)]),
                Answer(0x0040_13e0, &[Zero, Bits(1)]),
                Answer(0x0098_1990, &[Bits(1), Zero]),
                Slot(9, 0x428, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_update_target_count_paths() {
    Diff::new(entry!(
        0x0098_cf70,
        combat_groups::combatgroup_update_target_count(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x005a_4320, &[Zero]),
                Answer(0x0099_0890, &[Bits(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 0x4c),
                Region(11, 0x4c),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0099_0890, &[Zero]),
                Answer(0x0098_71c0, &[At(4), At(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 0x4c),
                Region(6, 4),
                Region(11, 0x4c),
                Region(13, 4),
                Region(16, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(4, 0), Zero),
                Set32(Member(11, 0), Bits(1)),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_71c0, &[At(4), At(11)]),
                Answer(0x0090_3600, &[At(6), Bits(1), At(13), At(16)]),
                Slot(6, 0x42c, &[Zero]),
                Slot(13, 0x42c, &[Zero]),
                Slot(16, 0x42c, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_invoke_member_count_2_paths() {
    Diff::new(entry!(
        0x0098_eb30,
        combat_groups::combatgroup_invoke_member_count_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0098_cf70, &[Sample(2)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(10, 4),
                Set32(Global(0x011d_ea3c), Bits(0xb420_0000)),
                Answer(0x0098_cf70, &[Sample(2)]),
                Answer(0x0099_0890, &[Bits(2), Bits(0xb), Bits(1)]),
                Answer(0x0090_3600, &[Bits(0xb420_0000), At(10)]),
                Slot(10, 0x428, &[Bits(1)]),
                Answer(0x004f_b070, &[Bits(0x0001_0000)]),
                Answer(0x0098_69a0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(10, 4),
                Set32(Global(0x011d_ea3c), Bits(0xb420_0000)),
                Answer(0x0098_cf70, &[Sample(2)]),
                Answer(0x0099_0890, &[Bits(2), Bits(0xb), Bits(1)]),
                Answer(0x0090_3600, &[Bits(0xb420_0000), At(10)]),
                Slot(10, 0x428, &[Zero]),
                Answer(0x0098_69a0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(4, 4),
                Region(10, 4),
                Set32(Global(0x011d_ea3c), Bits(0xb420_0000)),
                Answer(0x0098_cf70, &[Sample(2)]),
                Answer(0x0099_0890, &[Bits(2), Bits(0xb), Bits(1)]),
                Answer(0x0090_3600, &[At(4), At(10)]),
                Slot(4, 0x428, &[Bits(1)]),
                Answer(0x004f_b070, &[Zero]),
                Slot(10, 0x428, &[Zero]),
                Answer(0x0098_69a0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroupstrategy_construct_paths() {
    Diff::new(entry!(0x0099_0320, combat_groups::combatgroupstrategy_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Answer(0x0099_0ef0, &[Sample(8), Sample(9)]),
                    Answer(0x0099_0890, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(11, 4),
                    Region(18, 4),
                    Answer(0x0099_0ef0, &[Sample(8), Sample(9)]),
                    Answer(0x0099_0890, &[Bits(2)]),
                    Answer(0x0090_3600, &[At(11), At(18)]),
                    Slot(11, 0x428, &[Sample(12)]),
                    Answer(0x0058_6150, &[Sample(13), Sample(20)]),
                    Answer(0x009b_73b0, &[Zero, Bits(1)]),
                    Answer(0x0099_0480, &[Bits(0x20)]),
                    Answer(0x004b_0680, &[Sample(16)]),
                    Answer(0x006d_b840, &[Sample(17)]),
                    Slot(18, 0x428, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(11, 4),
                    Region(18, 4),
                    Answer(0x0099_0ef0, &[Sample(8), Sample(9)]),
                    Answer(0x0099_0890, &[Bits(2)]),
                    Answer(0x0090_3600, &[At(11), At(18)]),
                    Slot(11, 0x428, &[Sample(12)]),
                    Answer(0x0058_6150, &[Sample(13), Sample(20)]),
                    Answer(0x009b_73b0, &[Zero, Bits(1)]),
                    Answer(0x0099_0480, &[Zero]),
                    Answer(0x004b_0680, &[Sample(16)]),
                    Answer(0x006d_b840, &[Sample(17)]),
                    Slot(18, 0x428, &[Sample(19)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroupstrategy_update_group_member_actor_paths() {
    Diff::new(entry!(
        0x0099_05a0,
        combat_groups::combatgroupstrategy_update_group_member_actor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0xc), Bits(9)),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(3), At(9)]),
                Slot(3, 0x428, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(5)]),
                Answer(0x005e_3fa0, &[Bits(1)]),
                Slot(9, 0x428, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0xc), Bits(9)),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(3), At(9)]),
                Slot(3, 0x428, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(5), Sample(11)]),
                Answer(0x005e_3fa0, &[Bits(1), Bits(0x0010_0000)]),
                Slot(9, 0x428, &[Bits(0x0400_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_manager_get_want_to_help_group_paths() {
    Diff::new(
        entry!(0x0099_2530, combat_groups::combat_manager_get_want_to_help_group(Ptr, Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1)]),
                Answer(0x008b_0970, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Zero]),
                Answer(0x008b_0970, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Zero]),
                Answer(0x008b_0970, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80), Bits(1)]),
                Slot(2, 0x3f8, &[Bits(1)]),
                Answer(0x005a_4320, &[Bits(1)]),
                Answer(0x0096_8630, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80)]),
                Slot(2, 0x3f8, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80)]),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Zero]),
                Answer(0x0099_0890, &[Bits(1)]),
                Answer(0x0090_3600, &[Sample(11)]),
                Answer(0x008b_06d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80), Zero, Zero]),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Sample(6), Sample(8)]),
                Answer(0x0099_0890, &[Bits(1)]),
                Answer(0x0090_3600, &[Sample(11)]),
                Answer(0x008b_06d0, &[Bits(4)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80), Zero, Zero]),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Sample(6), Sample(8)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x80), At(2)]),
                Region(2, 4),
                Answer(0x008b_0970, &[Bits(0x80), Zero, Zero]),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Sample(6), Sample(8)]),
                Answer(0x0099_0890, &[Bits(0x8000_0000)]),
                Answer(0x0090_3600, &[Sample(11), Sample(13)]),
                Answer(0x008b_06d0, &[Zero, Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatmanager_test_group_target_count_paths() {
    Diff::new(
        entry!(0x0099_2640, combat_groups::combatmanager_test_group_target_count(Ptr, Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x3f8, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(1)]),
                Answer(0x0096_8630, &[Sample(5)]),
                Answer(0x0099_2530, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x3f8, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(0x8000_0000)]),
                Answer(0x0096_8630, &[Sample(5), Sample(7)]),
                Answer(0x0099_2530, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_cover_search_info_save_game_paths() {
    Diff::new(entry!(
        0x009a_2f50,
        combat_groups::combat_cover_search_info_save_game(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffe0), Sample(1)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                    ],
                ),
                Answer(0x009a_5f90, &[Sample(8)]),
                Answer(0x0086_5f60, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Region(11, 4),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                    ],
                ),
                Answer(0x009a_5f90, &[Sample(8)]),
                Answer(0x0086_5f60, &[Sample(10)]),
                Answer(0x009a_3280, &[At(11)]),
                Slot(11, 0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Region(11, 4),
                Region(13, 4),
                Set32(Member(0, 0x28), Bits(2)),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                    ],
                ),
                Answer(0x009a_5f90, &[Sample(8)]),
                Answer(0x0086_5f60, &[Sample(10)]),
                Answer(0x009a_3280, &[At(11), At(13)]),
                Slot(11, 0, &[Sample(12)]),
                Slot(13, 0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_cover_search_info_load_game_paths() {
    Diff::new(entry!(
        0x009a_3050,
        combat_groups::combat_cover_search_info_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                    ],
                ),
                Answer(0x009a_5ff0, &[Sample(8)]),
                Answer(0x0086_4a60, &[Zero]),
                Answer(0x009a_32a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(11, 4),
                Region(13, 4),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                    ],
                ),
                Answer(0x009a_5ff0, &[Sample(8)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x009a_32a0, &[Sample(10)]),
                Answer(0x009a_3280, &[At(11), At(13)]),
                Slot(11, 4, &[Sample(12)]),
                Slot(13, 4, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_move_items_paths() {
    Diff::new(entry!(
        0x009a_3c50,
        combat_groups::update_move_items(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Slot(0, 4, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(7)]),
                Answer(0x009a_3b20, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_update_offset_paths() {
    Diff::new(entry!(
        0x009b_25b0,
        combat_groups::explosion_update_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(9, 0x24),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(0, 0xcc), Bits(1)),
                Set32(Member(0, 0xdc), At(9)),
                Set32(Member(9, 0x18), Zero),
                Set32(Member(9, 0x1c), Zero),
                Set32(Member(9, 0x20), Zero),
                Answer(0x0093_2b70, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Sample(8)]),
                Answer(0x009a_d5f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xdc), Zero),
                Answer(0x0093_2b70, &[Sample(2)]),
                Answer(0x009a_d5f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(9, 0x24),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xdc), At(9)),
                Set32(Member(9, 0x18), Bits(0x4000_0000)),
                Set32(Member(9, 0x1c), Bits(4)),
                Set32(Member(9, 0x20), Bits(2)),
                Answer(0x0093_2b70, &[Sample(2)]),
                Answer(0x0040_a250, &[Sample(11)]),
                Answer(0x0082_5550, &[Sample(13)]),
                Answer(0x0048_39c0, &[Sample(15)]),
                Answer(0x00ec_43fb, &[Sample(16)]),
                Answer(0x009a_d5f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(9, 0x24),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xdc), At(9)),
                Set32(Member(9, 0x18), Bits(0x4000_0000)),
                Set32(Member(9, 0x1c), Bits(4)),
                Set32(Member(9, 0x20), Bits(2)),
                Answer(0x0093_2b70, &[Sample(2)]),
                Answer(0x0040_a250, &[Sample(11)]),
                Answer(0x0082_5550, &[Sample(13)]),
                Answer(0x0048_39c0, &[Sample(15)]),
                Answer(0x00ec_43fb, &[Sample(16)]),
                Answer(0x009a_d5f0, &[Bits(1)]),
                Slot(0, 0x304, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackmelee_invoke_get_attacker_paths() {
    Diff::new(entry!(
        0x009c_df00,
        combat_groups::combatprocedureattackmelee_invoke_get_attacker(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(3, 4),
            Answer(0x009c_f660, &[Sample(1)]),
            Answer(0x0099_6de0, &[Sample(2)]),
            Answer(0x0099_6e00, &[At(3)]),
            Answer(0x0099_6e20, &[Sample(4)]),
            Answer(0x009c_e560, &[Sample(5)]),
            Slot(3, 0x1f4, &[Sample(6)]),
            Answer(0x009a_68b0, &[Sample(7)]),
            Answer(0x009c_e5b0, &[Sample(8)]),
            Answer(0x009c_df80, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn load_game_paths() {
    Diff::new(entry!(0x009d_23a0, combat_groups::load_game(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(0x0086_4980, &[Sample(3), Sample(4)]),
                    Answer(
                        0x009a_5f20,
                        &[Sample(5), Sample(6), Sample(7), Sample(8), Sample(10)],
                    ),
                    Slot(1, 0, &[Bits(0x10)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(0x0086_4980, &[Sample(3), Sample(4)]),
                    Answer(0x009a_5f20, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
                    Slot(1, 0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn load_game_2_paths() {
    Diff::new(entry!(0x009d_5990, combat_groups::load_game_2(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(4),
                            Sample(5),
                            Sample(7),
                            Sample(12),
                            Sample(13),
                            Sample(14),
                            Sample(15),
                        ],
                    ),
                    Slot(1, 0, &[Bits(0x10), Zero]),
                    Answer(0x009a_5f20, &[Sample(10), Sample(11)]),
                    Answer(0x0052_7ba0, &[Sample(16), Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x20),
                    Set32(Global(0x0102_2958), Sample(8)),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(4),
                            Sample(5),
                            Sample(12),
                            Sample(13),
                            Sample(14),
                            Sample(15),
                        ],
                    ),
                    Slot(1, 0, &[Zero, Zero]),
                    Answer(0x009a_5f20, &[Sample(10), Sample(11)]),
                    Answer(0x0052_7ba0, &[Sample(16), Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x20),
                    Set32(Global(0x0102_2958), Sample(8)),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(4),
                            Sample(5),
                            Sample(12),
                            Sample(13),
                            Sample(14),
                            Sample(15),
                            Sample(19),
                        ],
                    ),
                    Slot(1, 0, &[Zero, Bits(0x10)]),
                    Answer(0x009a_5f20, &[Sample(10), Sample(11)]),
                    Answer(0x0052_7ba0, &[Sample(16), Sample(17)]),
                    Answer(0x009a_5ff0, &[Sample(20)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_procedure_use_combat_item_display_debug_text_paths() {
    Diff::new(entry!(
        0x009d_abd0,
        combat_groups::combat_procedure_use_combat_item_display_debug_text(Ptr, Ptr, u32, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x15),
                Region(1, 4),
                Set8(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Slot(1, 0x14, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Sample(2), Sample(3)]),
                Region(0, 0x15),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x15),
                Region(6, 0x10),
                Region(1, 4),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), At(6)),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(6, 0x130, &[Sample(8)]),
                Slot(1, 0x14, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x15),
                Region(6, 0x10),
                Region(1, 4),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), At(6)),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x0048_2720, &[Sample(9)]),
                Slot(1, 0x14, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_move_elements_paths() {
    Diff::new(entry!(
        0x009f_6540,
        combat_groups::update_move_elements(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Slot(0, 4, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(7)]),
                Answer(0x006c_8bd0, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_world_location_set_location_paths() {
    Diff::new(entry!(
        0x0098_9010,
        combat_groups::bgs_world_location_set_location(Ptr, Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0xc),
            Region(0, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_update_time_stamp_zero_paths() {
    Diff::new(
        entry!(0x0098_9040, combat_groups::combatgroup_update_time_stamp_zero(Ptr, Ptr) -> i32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0043_00a0, &[Sample(2)]),
            Answer(0x0098_87b0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroupstrategy_initialize_globals_paths() {
    Diff::new(entry!(
        0x0099_0070,
        combat_groups::combatgroupstrategy_initialize_globals()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_18b4), Sample(1)),
            Set32(Global(0x011f_18b8), Sample(3)),
            Set32(Global(0x011f_18bc), Sample(5)),
            Set32(Global(0x011f_18c0), Sample(7)),
            Answer(0x0098_fdf0, &[Sample(0), Sample(2), Sample(4), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatplanner_clear_paths() {
    Diff::new(entry!(0x0099_58b0, combat_groups::combatplanner_clear(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_3d30, &[Sample(2), Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn continuousbeamprojectile_initialize_count_paths() {
    Diff::new(
        entry!(0x009a_b970, combat_groups::continuousbeamprojectile_initialize_count(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xd3c), Region(1, 0xc)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_ctor_paths() {
    Diff::new(entry!(0x009a_bf30, combat_groups::explosion_ctor(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x104),
                Set32(Global(0x011f_426c), Sample(31)),
                Set32(Global(0x011f_4270), Sample(33)),
                Set32(Global(0x011f_4274), Sample(35)),
                Set32(Global(0x0101_2054), Sample(40)),
                Answer(0x0092_eb50, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(4), Sample(8)]),
                Answer(0x0096_a2d0, &[Sample(5)]),
                Answer(0x0041_a250, &[Sample(6), Sample(7)]),
                Answer(0x0042_f730, &[Sample(9)]),
                Answer(0x0066_b0d0, &[Sample(18), Sample(19)]),
                Answer(0x0042_f780, &[Sample(20)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_liquid_action_ctor_paths() {
    Diff::new(entry!(0x009a_e140, combat_groups::bhk_liquid_action_ctor(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3d),
                Set32(Global(0x011f_426c), Sample(9)),
                Set32(Global(0x011f_4270), Sample(11)),
                Set32(Global(0x011f_4274), Sample(13)),
                Set32(Global(0x0126_841c), Sample(20)),
                Answer(0x004b_50c0, &[Sample(2)]),
                Answer(0x00cb_d520, &[Sample(19)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_initialize_paths() {
    Diff::new(entry!(0x009b_0f40, combat_groups::explosion_initialize(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 7),
                Answer(0x0096_a2d0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hitdata_initialize_count_paths() {
    Diff::new(entry!(0x009b_7010, combat_groups::hitdata_initialize_count(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x110), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hitdata_update_offset_paths() {
    Diff::new(entry!(
        0x009b_7990,
        combat_groups::hitdata_update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x24),
            Answer(0x007c_b2e0, &[Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hitdata_test_frame_bytes_paths() {
    Diff::new(entry!(0x009b_79d0, combat_groups::hitdata_test_frame_bytes(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0099_62f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn vats_update_list_append_paths() {
    Diff::new(entry!(
        0x009c_71a0,
        combat_groups::vats_update_list_append(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0090_5820, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackmelee_construct_paths() {
    Diff::new(entry!(0x009c_ff10, combat_groups::combatprocedureattackmelee_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011f_426c), Sample(9)),
                Set32(Global(0x011f_4270), Sample(11)),
                Set32(Global(0x011f_4274), Sample(13)),
                Answer(0x0090_6f60, &[Sample(15)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_4_paths() {
    Diff::new(entry!(0x009d_2440, combat_groups::construct_4(Ptr, u32) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x009c_a680, &[Sample(2)]),
                Answer(
                    0x0090_6f60,
                    &[
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatproceduremove_update_time_stamp_set_paths() {
    Diff::new(entry!(
        0x009d_8410,
        combat_groups::combatproceduremove_update_time_stamp_set(u32, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xc4),
            Answer(0x0043_5de0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn save_game_3_paths() {
    Diff::new(entry!(0x009d_8880, combat_groups::save_game_3(Ptr, u32)))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5d),
                Answer(0x0099_6ed0, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(3),
                        Sample(6),
                        Sample(9),
                        Sample(10),
                        Sample(15),
                        Sample(16),
                        Sample(19),
                    ],
                ),
                Answer(0x0052_7b70, &[Sample(4), Sample(5)]),
                Answer(0x0086_5df0, &[Sample(8)]),
                Answer(
                    0x009a_5eb0,
                    &[Sample(11), Sample(12), Sample(13), Sample(14)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatproceduresearch_initialize_offset_paths() {
    Diff::new(
        entry!(0x009d_9f60, combat_groups::combatproceduresearch_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x100),
            Region(1, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn detailedactorpathhandler_update_sin_cos_paths() {
    Diff::new(entry!(
        0x009e_1640,
        combat_groups::detailedactorpathhandler_update_sin_cos(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x24),
            Answer(0x0063_9730, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn detailedactorpathhandler_test_array_find_paths() {
    Diff::new(
        entry!(0x009e_2660, combat_groups::detailedactorpathhandler_test_array_find(Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0071_9b20, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_mover_construct_paths() {
    Diff::new(entry!(0x009e_9d00, combat_groups::actor_mover_construct(Ptr, u32) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa0),
                Set32(Global(0x011f_426c), Sample(4)),
                Set32(Global(0x011f_4270), Sample(6)),
                Set32(Global(0x011f_4274), Sample(8)),
                Set32(Global(0x0101_2054), Sample(11)),
                Answer(0x009d_ad00, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn virtual_actor_path_handler_get_move_delta_paths() {
    Diff::new(
        entry!(0x009e_a710, combat_groups::virtual_actor_path_handler_get_move_delta(Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Set32(Global(0x011f_426c), Sample(2)),
            Set32(Global(0x011f_4270), Sample(4)),
            Set32(Global(0x011f_4274), Sample(6)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn escortpackage_update_list_remove_paths() {
    Diff::new(entry!(
        0x009f_0a60,
        combat_groups::escortpackage_update_list_remove(Ptr, Ptr)
    ))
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
fn sand_box_actor_package_data_construct_paths() {
    Diff::new(
        entry!(0x009f_3900, combat_groups::sand_box_actor_package_data_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x62),
            Answer(0x0067_d920, &[Sample(1)]),
            Answer(0x009f_61b0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_member_save_game_paths() {
    Diff::new(entry!(
        0x0098_59c0,
        combat_groups::combat_member_save_game(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(0x0086_5e50, &[Sample(5), Sample(6), Sample(7), Sample(10)]),
                Answer(0x0098_de30, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(0x0086_5e50, &[Sample(5), Sample(6), Sample(7), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_can_add_target_paths() {
    Diff::new(entry!(0x0098_66d0, combat_groups::combat_group_can_add_target(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0099_0890, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0099_0890, &[Bits(2)]),
                    Answer(0x0090_3600, &[Bits(1), Bits(1)]),
                    Answer(0x008b_0670, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0099_0890, &[Bits(2)]),
                    Answer(0x0090_3600, &[Zero, Bits(1)]),
                    Answer(0x008b_0670, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0099_0890, &[Bits(0x8000_0000)]),
                    Answer(0x0090_3600, &[Zero, Bits(1)]),
                    Answer(0x008b_0670, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_group_can_add_member_paths() {
    Diff::new(entry!(0x0098_6aa0, combat_groups::combat_group_can_add_member(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x005a_4320, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x005a_4320, &[Bits(0x8000_0000)]),
                    Answer(0x0096_8630, &[Sample(3), Sample(5)]),
                    Answer(0x008b_0670, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_group_find_member_with_strategy_assignment_paths() {
    Diff::new(entry!(0x0098_a410, combat_groups::combat_group_find_member_with_strategy_assignment(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_0890, &[Zero])], &[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0098_a340, &[Zero, Zero])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0098_a340, &[Bits(2), Zero]), Answer(0x0090_3600, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn combatgroup_construct_paths() {
    Diff::new(entry!(0x0098_f5f0, combat_groups::combatgroup_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                    Region(0, 0x14),
                    Answer(0x006c_f180, &[Sample(4)]),
                    Answer(0x0040_1020, &[Sample(6)]),
                    Answer(0x00aa_42e0, &[Sample(7)]),
                    Answer(0x006d_0140, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]),
                    Region(0, 0x14),
                    Answer(0x006c_f180, &[Sample(4)]),
                    Answer(0x006d_0140, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_placement_new_paths() {
    Diff::new(entry!(
        0x0098_f840,
        combat_groups::invoke_placement_new(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x0098_f8e0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0098_f8e0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_3_paths() {
    Diff::new(entry!(
        0x0098_fb40,
        combat_groups::construct_3(Ptr, u32, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_stride_paths() {
    Diff::new(entry!(
        0x0098_fc70,
        combat_groups::invoke_stride(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x0098_fda0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0098_fda0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_flank_update_paths() {
    Diff::new(
        entry!(0x0099_0ac0, combat_groups::combat_group_strategy_flank_update(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0105_0b98), Sample(5)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_a340, &[Bits(1), Zero]),
                Answer(0x0090_3600, &[Sample(4)]),
                Answer(0x0057_5650, &[Sample(6)]),
                Answer(0x0098_9700, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0105_0b98), Sample(5)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_a340, &[Bits(1), Bits(1)]),
                Answer(0x0090_3600, &[Sample(4), Sample(10)]),
                Answer(0x0057_5650, &[Sample(6), Sample(11)]),
                Answer(0x0098_9700, &[Zero, Bits(1)]),
                Answer(0x0098_a390, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_fall_back_execute_paths() {
    Diff::new(entry!(
        0x0099_0bd0,
        combat_groups::combat_group_strategy_fall_back_execute(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Bits(0x8000_0000), Bits(5), Bits(1)]),
                Answer(0x0098_a390, &[Sample(4), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_ambush_execute_paths() {
    Diff::new(entry!(
        0x0099_0cb0,
        combat_groups::combat_group_strategy_ambush_execute(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Bits(4), Bits(3), Bits(3)]),
                Answer(0x0098_a390, &[Sample(4), Sample(5), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Bits(4), Bits(3), Bits(0x8000_0003), Bits(2)]),
                Answer(0x0098_a390, &[Sample(4), Sample(5), Sample(7), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_advance_execute_paths() {
    Diff::new(entry!(
        0x0099_0e70,
        combat_groups::combat_group_strategy_advance_execute(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0099_0890, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 8),
                Region(8, 8),
                Answer(0x0099_0890, &[Bits(1), Bits(3), Bits(0x8000_0003)]),
                Answer(0x0099_0aa0, &[At(4), At(8)]),
                Answer(0x0098_a390, &[Sample(6), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatmanager_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0099_29e0,
        combat_groups::combatmanager_invoke_frame_bytes(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0099_3a00, &[Zero]),
                Answer(0x0084_4310, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0099_3a00, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatplanner_invoke_object_pointer_paths() {
    Diff::new(entry!(
        0x0099_5830,
        combat_groups::combatplanner_invoke_object_pointer(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_1958), Sample(1)),
            Answer(0x0096_11e0, &[Sample(2), Sample(4), Sample(6)]),
            Answer(0x0099_5870, &[Bits(1), Zero]),
            Answer(0x0099_5890, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_invoke_p_cover_location_paths() {
    Diff::new(entry!(
        0x0099_a8d0,
        combat_groups::combatstate_invoke_p_cover_location(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0xe4), Bits(8)),
                Set32(Member(0, 0x18c), Zero),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x18c), Zero),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0xe4), Bits(0x10)),
                Set32(Member(0, 0x18c), Zero),
                Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                Answer(0x005c_3420, &[Sample(4)]),
                Answer(0x0099_ccd0, &[Bits(1)]),
                Answer(0x0097_fb20, &[Bits(1)]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0xe4), Bits(0x10)),
                Set32(Member(0, 0x18c), Zero),
                Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                Answer(0x005c_3420, &[Sample(4)]),
                Answer(0x0099_ccd0, &[Zero]),
                Answer(0x0054_07b0, &[Sample(7)]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(8, 0x18),
                Set32(Member(0, 0xe4), Bits(0x10)),
                Set32(Member(0, 0x18c), At(8)),
                Set32(Member(8, 0x14), Bits(1)),
                Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                Answer(0x005c_3420, &[Sample(4)]),
                Answer(0x0099_ccd0, &[Zero]),
                Answer(0x0054_07b0, &[Sample(7)]),
                Answer(0x009a_0680, &[Sample(10)]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(8, 0x18),
                Set32(Member(0, 0xe4), Bits(0x10)),
                Set32(Member(0, 0x18c), At(8)),
                Set32(Member(8, 0x14), Zero),
                Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                Answer(0x005c_3420, &[Sample(4)]),
                Answer(0x0099_ccd0, &[Zero]),
                Answer(0x0054_07b0, &[Sample(7)]),
                Answer(0x009a_0680, &[Sample(10)]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(8, 0x18),
                Set32(Member(0, 0xe4), Bits(0x10)),
                Set32(Member(0, 0x18c), At(8)),
                Set32(Member(8, 0x14), Bits(8)),
                Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                Answer(0x005c_3420, &[Sample(4)]),
                Answer(0x0099_ccd0, &[Zero]),
                Answer(0x0054_07b0, &[Sample(7)]),
                Answer(0x0099_9100, &[Sample(11)]),
                Answer(0x0099_93c0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x0099_ccd0])
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_invoke_element_target_paths() {
    Diff::new(entry!(
        0x009a_3780,
        combat_groups::pathing_cover_location_invoke_element_target(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x009a_32a0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x009a_32a0, &[Sample(3)]),
                Answer(0x0090_52c0, &[Sample(5), Sample(7)]),
                Answer(0x006e_4430, &[Sample(6), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_place_block_paths() {
    Diff::new(entry!(
        0x009a_3950,
        combat_groups::invoke_place_block(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x009a_3d90, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_place_block_2_paths() {
    Diff::new(entry!(
        0x009a_3a80,
        combat_groups::invoke_place_block_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x0098_fda0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0098_fda0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_target_map_add_target_attacker_paths() {
    Diff::new(entry!(
        0x009a_3fe0,
        combat_groups::combat_target_map_add_target_attacker(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0084_4700, &[Sample(7)]),
                Answer(0x007c_b2e0, &[Sample(8)]),
                Answer(0x0040_4ee0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0085_3130, &[Bits(1)]),
                Answer(0x007c_b2e0, &[Sample(8)]),
                Answer(0x0040_4ee0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009a_40c0, &[Sample(6)]),
                Answer(0x0084_4700, &[Sample(7)]),
                Answer(0x007c_b2e0, &[Sample(8)]),
                Answer(0x0040_4ee0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_operator_new_paths() {
    Diff::new(entry!(
        0x009a_a2b0,
        combat_groups::update_operator_new(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x004b_0680, &[Sample(4)]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_initialize_offset_paths() {
    Diff::new(entry!(0x009a_e540, combat_groups::explosion_initialize_offset(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x10),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(1, 4), Bits(0x7f80_0000)),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x10),
                    Set32(Member(1, 0), Bits(0x7f80_0001)),
                    Set32(Member(1, 4), Bits(0x7f80_0001)),
                    Set32(Member(1, 8), Bits(0x7f80_0002)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_stop_sounds_paths() {
    Diff::new(entry!(
        0x009b_11c0,
        combat_groups::explosion_stop_sounds(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00ad_8ce0, &[Bits(1), Bits(1), Bits(1), Zero]),
                Answer(0x00ad_88f0, &[Sample(2), Sample(6)]),
                Answer(0x00ad_8d10, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00ad_8ce0, &[Bits(2), Bits(1), Zero]),
                Answer(0x00ad_88f0, &[Sample(2)]),
                Answer(0x00ad_8d10, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_release_paths() {
    Diff::new(entry!(0x009b_2d30, combat_groups::explosion_release(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Answer(0x009b_2dd0, &[Sample(1)]),
                    Answer(0x0056_09f0, &[Zero]),
                    Answer(0x0062_6870, &[Sample(3)]),
                    Answer(0x005e_0b60, &[Sample(5)]),
                    Answer(0x0062_1b60, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Answer(0x009b_2dd0, &[Sample(1)]),
                    Answer(0x0056_09f0, &[Bits(1)]),
                    Answer(0x005e_0b60, &[Sample(5)]),
                    Answer(0x0062_1b60, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_invoke_paths() {
    Diff::new(entry!(
        0x009b_2e90,
        combat_groups::explosion_invoke(Ptr, i32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x200), Sample(2)]),
                Answer(0x009b_2ed0, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Bits(0x8000_0200), Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hitdata_update_frame_bytes_paths() {
    Diff::new(entry!(0x009b_4fe0, combat_groups::hitdata_update_frame_bytes(Ptr) -> f32))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Answer(0x009b_4d90, &[Sample(1)]),
                    Answer(0x0040_7e00, &[Sample(2), Sample(3)]),
                    Answer(0x009b_5050, &[Sample(5)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn vats_evaluate_command_paths() {
    Diff::new(entry!(
        0x009c_8e00,
        combat_groups::vats_evaluate_command(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0066_dde0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Bits(1)),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(1, 0x14), Zero),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Zero),
                Set32(Member(1, 0x14), Zero),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Bits(0x80)),
                Set32(Member(1, 0xc), Bits(0x8000_0000)),
                Set32(Member(1, 0x14), Zero),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009c_8ea0, &[Bits(0x80)]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Bits(0x80)),
                Set32(Member(1, 0xc), Bits(0x8000_0000)),
                Set32(Global(0x011f_21f0), Sample(7)),
                Set32(Member(1, 0x14), Zero),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009c_8ea0, &[Zero]),
                Answer(0x0088_b880, &[Zero]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Bits(0x80)),
                Set32(Member(1, 0xc), Bits(0x8000_0000)),
                Set32(Global(0x011f_21f0), Sample(7)),
                Set32(Member(1, 0x14), Zero),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009c_8ea0, &[Zero]),
                Answer(0x0088_b880, &[Bits(0x80)]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set8(Member(1, 4), Bits(0x80)),
                Set32(Member(1, 0xc), Bits(0x8000_0000)),
                Set32(Global(0x011f_21f0), Sample(7)),
                Set32(Member(1, 0x14), Bits(0x0400_0000)),
                Answer(0x0066_dde0, &[Bits(0x80)]),
                Answer(0x009c_8ea0, &[Zero]),
                Answer(0x0088_b880, &[Zero]),
                Answer(0x009b_4dc0, &[Sample(10)]),
                Answer(0x009b_5050, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_procedure_activate_object_init_load_game_paths() {
    Diff::new(entry!(
        0x009c_ad70,
        combat_groups::combat_procedure_activate_object_init_load_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_check_explosion_paths() {
    Diff::new(entry!(0x009c_b380, combat_groups::combat_procedure_attack_grenade_check_explosion(Ptr, Ptr, Ptr, f32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,8), Set32(Global(0x011f_1958),Sample(7)), Answer(0x0097_ae90, &[Sample(5)]), Answer(0x0058_6150, &[Sample(6)]), Answer(0x0099_2720, &[Bits(1)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x15), Set32(Global(0x011f_1958),Sample(7)), Set8(Member(0,0x14),Zero), Answer(0x0097_ae90, &[Sample(5)]), Answer(0x0058_6150, &[Sample(6)]), Answer(0x0099_2720, &[Zero]), Answer(0x0097_fa50, &[Bits(1)]), Answer(0x008d_7f80, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x15), Region(10,4), Set32(Global(0x011f_1958),Sample(7)), Set8(Member(0,0x14),Zero), Answer(0x0097_ae90, &[Sample(5)]), Answer(0x0058_6150, &[Sample(6)]), Answer(0x0099_2720, &[Zero]), Answer(0x0097_fa50, &[Zero]), Answer(0x0040_3e20, &[At(10)]), Answer(0x008d_7f40, &[Sample(12)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x15), Set32(Global(0x011f_1958),Sample(7)), Set8(Member(0,0x14),Zero), Answer(0x0097_ae90, &[Sample(5)]), Answer(0x0058_6150, &[Sample(6)]), Answer(0x0099_2720, &[Zero]), Answer(0x0097_fa50, &[Bits(0x80)]), Answer(0x008d_7f80, &[Bits(1)]), Answer(0x0044_2a80, &[Sample(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x15), Set32(Global(0x011f_1958),Sample(7)), Set8(Member(0,0x14),Bits(1)), Answer(0x0097_ae90, &[Sample(5)]), Answer(0x0058_6150, &[Sample(6)]), Answer(0x0099_2720, &[Zero]), Answer(0x0097_fa50, &[Bits(0x80)]), Answer(0x008d_7f80, &[Zero]), Answer(0x009c_b440, &[Sample(16)]), Answer(0x009c_aae0, &[Sample(17)])]], true).run().assert_same();
}

#[test]
fn combat_movement_restrictions_update_timer_expired_paths() {
    Diff::new(entry!(
        0x009d_0610,
        combat_groups::combat_movement_restrictions_update_timer_expired(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x1a06_3b4c)),
                Answer(0x008d_7f80, &[Bits(0x20)]),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x009c_ff90, &[Bits(0xe5f9_c4b4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x1a06_3b4c)),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x009c_ff90, &[Bits(0xe5f9_c4b4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x008d_7f80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(7, 4),
                Set32(Member(0, 4), Bits(9)),
                Answer(0x008d_7f80, &[Bits(0x20)]),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x009c_ff90, &[Bits(1)]),
                Answer(0x0040_3e20, &[At(7)]),
                Answer(0x008d_7f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(7, 4),
                Set32(Member(0, 4), Bits(3)),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x009c_ff90, &[Bits(1)]),
                Answer(0x0040_3e20, &[At(7)]),
                Answer(0x008d_7f40, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn shutdown_paths() {
    Diff::new(entry!(0x009d_6c00, combat_groups::shutdown(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 0x54), Zero),
                    Answer(0x0097_ae90, &[Sample(2)]),
                    Answer(0x0066_6f00, &[Zero]),
                    Answer(0x008b_3ab0, &[Sample(5)]),
                    Answer(0x0099_6e40, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Zero),
                    Set8(Member(0, 0x54), Zero),
                    Answer(0x0097_ae90, &[Sample(2)]),
                    Answer(0x0099_6e40, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 0x54), Zero),
                    Answer(0x0097_ae90, &[Sample(2)]),
                    Answer(0x0066_6f00, &[Bits(1)]),
                    Answer(0x0099_6e40, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Bits(3)),
                    Set8(Member(0, 0x54), Zero),
                    Answer(0x0097_ae90, &[Sample(2)]),
                    Answer(0x0099_6ea0, &[Sample(6)]),
                    Answer(0x0099_6e40, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Zero),
                    Set8(Member(0, 0x54), Bits(1)),
                    Answer(0x0097_ae90, &[Sample(2)]),
                    Answer(0x0099_6e40, &[Sample(7)]),
                    Answer(0x0058_6150, &[Sample(9)]),
                    Answer(0x009d_6c80, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn started_planning_paths() {
    Diff::new(entry!(0x009d_84b0, combat_groups::started_planning(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set8(Member(0, 0x54), Bits(1)),
                    Answer(0x0058_6150, &[Sample(3)]),
                    Answer(0x009d_6c80, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set8(Member(0, 0x54), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn finished_planning_paths() {
    Diff::new(entry!(0x009d_84e0, combat_groups::finished_planning(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x55),
                    Set32(Member(0, 0x10), Bits(2)),
                    Answer(0x0058_6150, &[Sample(3)]),
                    Answer(0x009d_7c20, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn init_load_game_paths() {
    Diff::new(entry!(0x009d_8ad0, combat_groups::init_load_game(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x5d),
                    Set32(Member(0, 0x38), Zero),
                    Set8(Member(0, 0x5c), Zero),
                    Answer(0x0099_6de0, &[Sample(2)]),
                    Answer(0x0045_34f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x5d),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set8(Member(0, 0x5c), Zero),
                    Answer(0x0099_6de0, &[Sample(2)]),
                    Answer(0x0045_34f0, &[Sample(3)]),
                    Answer(0x0048_39c0, &[Sample(5)]),
                    Answer(0x00ec_43fb, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x5d),
                    Set32(Member(0, 0x38), Zero),
                    Set8(Member(0, 0x5c), Bits(1)),
                    Answer(0x0099_6de0, &[Sample(2)]),
                    Answer(0x0045_34f0, &[Sample(3)]),
                    Answer(0x008b_3820, &[Sample(8)]),
                    Answer(0x0066_b0d0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_procedure_search_init_load_game_paths() {
    Diff::new(entry!(
        0x009d_a6c0,
        combat_groups::combat_procedure_search_init_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_placement_new_2_paths() {
    Diff::new(entry!(
        0x009e_9a50,
        combat_groups::invoke_placement_new_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x009e_9af0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x009e_9af0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn alarmpackage_update_list_contains_paths() {
    Diff::new(entry!(
        0x009e_b9c0,
        combat_groups::alarmpackage_update_list_contains(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn alarm_package_load_game_ov2_paths() {
    Diff::new(entry!(
        0x009e_cf70,
        combat_groups::alarm_package_load_game_ov2(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_98c0, &[Sample(2)]),
                Answer(0x0086_4a60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_98c0, &[Sample(2)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_4980, &[Sample(4), Sample(5), Sample(8), Sample(9)]),
                Answer(0x0097_27c0, &[Bits(1), Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_98c0, &[Sample(2)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_4980, &[Sample(4), Sample(5), Sample(8), Sample(9)]),
                Answer(0x0097_27c0, &[Bits(1), Zero]),
                Answer(0x005a_e3d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn escortpackage_update_list_contains_paths() {
    Diff::new(entry!(
        0x009f_0a20,
        combat_groups::escortpackage_update_list_contains(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn escort_actor_package_data_load_game_paths() {
    Diff::new(entry!(
        0x009f_0c40,
        combat_groups::escort_actor_package_data_load_game(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0086_48a0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_48e0, &[Sample(9), Sample(11)]),
                Answer(0x005a_e3d0, &[Sample(10), Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0086_48a0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0067_59b0, &[Sample(6)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_48e0, &[Sample(9), Sample(11)]),
                Answer(0x005a_e3d0, &[Sample(10), Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0086_48a0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0086_4a60, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn flee_package_add_avoided_ref_paths() {
    Diff::new(entry!(
        0x009f_1310,
        combat_groups::flee_package_add_avoided_ref(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn fleepackage_update_list_remove_value_paths() {
    Diff::new(entry!(
        0x009f_1350,
        combat_groups::fleepackage_update_list_remove_value(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xa8),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
                Answer(0x0068_0020, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xa8),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xa8),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
                Answer(0x0068_0020, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xa8),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
                Answer(0x0068_0020, &[Bits(1)]),
                Answer(0x0068_0110, &[Sample(10)]),
                Answer(0x0055_b980, &[Sample(11)]),
                Answer(0x0067_f3c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xa8),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0x98), Bits(1)),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
                Answer(0x0068_0020, &[Bits(1)]),
                Answer(0x0068_0110, &[Sample(7)]),
                Answer(0x0055_b980, &[Sample(8)]),
                Answer(0x0067_f3c0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn guard_actor_package_data_init_load_game_paths() {
    Diff::new(entry!(
        0x009f_2900,
        combat_groups::guard_actor_package_data_init_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn patrol_actor_package_data_build_reference_array_paths() {
    Diff::new(
        entry!(0x009f_2da0, combat_groups::patrol_actor_package_data_build_reference_array(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2d),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x009f_2d40, &[Bits(1)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x004f_1540, &[Zero]),
                Answer(0x0056_4db0, &[Sample(8)]),
                Answer(0x007c_b2e0, &[Sample(9), Sample(12)]),
                Answer(0x0056_9b80, &[Bits(2)]),
                Answer(0x0071_9b20, &[Zero]),
                Answer(0x0076_b610, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2d),
                Set32(Member(0, 0x18), Zero),
                Answer(0x009f_2d40, &[Bits(1)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x0056_4db0, &[Sample(8)]),
                Answer(0x007c_b2e0, &[Sample(9), Sample(12)]),
                Answer(0x0056_9b80, &[Bits(2)]),
                Answer(0x0071_9b20, &[Zero]),
                Answer(0x0076_b610, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2d),
                Set32(Member(0, 0x18), Zero),
                Answer(0x009f_2d40, &[Zero]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x0076_b610, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2d),
                Set32(Member(0, 0x18), Zero),
                Answer(0x009f_2d40, &[Bits(0x0800_0000)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x0056_4db0, &[Sample(8), Sample(14)]),
                Answer(0x007c_b2e0, &[Sample(9), Sample(15)]),
                Answer(0x0056_9b80, &[Bits(0x0800_0000), Zero]),
                Answer(0x0071_9b20, &[Bits(u32::MAX)]),
                Answer(0x0076_b610, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x009f_2d40, &[Bits(0x0800_0000)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x004f_1540, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(8), Sample(14)]),
                Answer(0x007c_b2e0, &[Sample(9), Sample(15)]),
                Answer(0x0056_9b80, &[Bits(0x0800_0000), Bits(0x4000_0000)]),
                Answer(0x0071_9b20, &[Bits(u32::MAX), Zero]),
                Answer(0x0076_b610, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn patrol_actor_package_data_set_current_reference_paths() {
    Diff::new(entry!(0x009f_30d0, combat_groups::patrol_actor_package_data_set_current_reference(Ptr, u32) -> u8)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,0x38), Answer(0x0076_b610, &[Bits(1)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x38), Set8(Member(0,0x2c),Zero), Answer(0x0076_b610, &[Zero])], &[Arguments(&[At(0), Bits(4)]), Region(0,0x38), Region(7,0x14), Set8(Member(0,0x2c),Bits(4)), Set32(Member(0,0x20),At(7)), Set32(Member(7,0x10),Bits(1)), Answer(0x0076_b610, &[Zero]), Answer(0x0064_7ba0, &[Sample(6)]), Answer(0x005d_43c0, &[Bits(1)]), Answer(0x0042_f3d0, &[Bits(1)]), Answer(0x009f_2b30, &[Sample(12)]), Answer(0x0042_f300, &[Sample(13)])], &[Arguments(&[At(0), Bits(4)]), Region(0,0x2d), Region(7,0x14), Set8(Member(0,0x2c),Bits(4)), Set32(Member(0,0x20),At(7)), Set32(Member(7,0x10),Zero), Answer(0x0076_b610, &[Zero]), Answer(0x0064_7ba0, &[Sample(6)])], &[Arguments(&[At(0), Bits(4)]), Region(0,0x2d), Region(7,0x14), Set8(Member(0,0x2c),Bits(4)), Set32(Member(0,0x20),At(7)), Set32(Member(7,0x10),Bits(0x0020_0000)), Answer(0x0076_b610, &[Zero]), Answer(0x0064_7ba0, &[Sample(6)]), Answer(0x005d_43c0, &[Bits(1)]), Answer(0x0042_f3d0, &[Zero])]], false).run().assert_same();
}

#[test]
fn sand_box_actor_package_data_handle_deleted_reference_paths() {
    Diff::new(entry!(
        0x009f_40c0,
        combat_groups::sand_box_actor_package_data_handle_deleted_reference(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x44), Bits(0x0001_0001)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x28), Bits(0x8800_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Set32(Member(0, 0x10), Bits(0x0001_0001)),
                Set32(Member(0, 0x44), Bits(0x0001_0001)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x28), Bits(0x8800_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Set32(Member(0, 0x10), Bits(0x0001_0001)),
                Set32(Member(0, 0x44), Bits(0x4001_0001)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x28), Bits(0x8800_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Set32(Member(0, 0x10), Bits(0x0001_0001)),
                Set32(Member(0, 0x44), Bits(0x4001_0001)),
                Set32(Member(0, 0x3c), Bits(0x0001_0001)),
                Set32(Member(0, 0x28), Bits(0x8800_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Region(6, 4),
                Region(9, 4),
                Set32(Member(0, 0x10), Bits(0x0001_0001)),
                Set32(Member(0, 0x44), Bits(0x4001_0001)),
                Set32(Member(0, 0x3c), Bits(0x0001_0001)),
                Set32(Member(0, 0x28), Bits(2)),
                Set32(Member(6, 0), Bits(0x0001_0001)),
                Set32(Member(9, 0), Bits(0x0001_0001)),
                Answer(0x009f_6190, &[At(6), At(9)]),
                Answer(0x009f_63a0, &[Sample(8), Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0001_0001)]),
                Region(0, 0x48),
                Region(6, 4),
                Region(9, 4),
                Set32(Member(0, 0x10), Bits(0x0001_0001)),
                Set32(Member(0, 0x44), Bits(0x4001_0001)),
                Set32(Member(0, 0x3c), Bits(0x0001_0001)),
                Set32(Member(0, 0x28), Bits(2)),
                Set32(Member(6, 0), Bits(0x0041_0001)),
                Set32(Member(9, 0), Bits(0x0001_0001)),
                Answer(0x009f_6190, &[At(6), At(9)]),
                Answer(0x009f_63a0, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn sand_box_actor_package_data_forget_target_and_pick_procedure_paths() {
    Diff::new(entry!(
        0x009f_4680,
        combat_groups::sand_box_actor_package_data_forget_target_and_pick_procedure(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Set32(Member(0, 0x28), Bits(0x8000_0010)),
                Answer(0x009f_4700, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x009f_4700, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x40),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 0x3c), Bits(0x0010_0000)),
                Set32(Member(0, 0x28), Bits(2)),
                Set32(Member(5, 0), Bits(8)),
                Set32(Member(8, 0), Bits(0x200)),
                Answer(0x009f_6190, &[At(5), At(8)]),
                Answer(0x009f_4700, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x40),
                Region(5, 4),
                Region(8, 0xc),
                Set32(Member(0, 0x3c), Bits(0x2000)),
                Set32(Member(0, 0x28), Bits(2)),
                Set32(Member(5, 0), Bits(8)),
                Set32(Member(8, 0), Bits(0x2000)),
                Answer(0x009f_6190, &[At(5), At(8)]),
                Answer(0x009f_4700, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_5_paths() {
    Diff::new(entry!(
        0x009f_6460,
        combat_groups::construct_5(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x009f_6500, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x009f_6500, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_placement_new_3_paths() {
    Diff::new(entry!(
        0x009f_8de0,
        combat_groups::invoke_placement_new_3(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x009f_8e80, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x009f_8e80, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_invoke_threat_delete_paths() {
    Diff::new(entry!(
        0x009f_8f60,
        combat_groups::spectatorpackage_invoke_threat_delete(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x009f_9180, &[Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_get_world_location_paths() {
    Diff::new(
        entry!(0x0098_9880, combat_groups::combatgroup_query_get_world_location(Ptr, Ptr, f32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0057_5650, &[Sample(3)]),
            Answer(0x0098_97f0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_get_world_location_2_paths() {
    Diff::new(
        entry!(0x0098_9970, combat_groups::combatgroup_query_get_world_location_2(Ptr, Ptr, f32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0057_5650, &[Sample(3)]),
            Answer(0x0098_98b0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_2_paths() {
    Diff::new(entry!(0x0098_f8e0, combat_groups::construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0097_ede0, &[Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(
                    0x0043_00a0,
                    &[
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroupstrategy_read_global_paths() {
    Diff::new(entry!(
        0x0099_00b0,
        combat_groups::combatgroupstrategy_read_global()
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_18b4), Sample(0)),
            Set32(Global(0x011f_18b8), Sample(2)),
            Set32(Global(0x011f_18bc), Sample(4)),
            Set32(Global(0x011f_18c0), Sample(6)),
            Answer(0x0040_1030, &[Sample(1), Sample(3), Sample(5), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_destruct_paths() {
    Diff::new(entry!(
        0x0099_7aa0,
        combat_groups::combat_state_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0099_a2a0, &[Sample(1)]),
            Answer(0x009a_03d0, &[Sample(2)]),
            Answer(0x009a_0470, &[Sample(3)]),
            Answer(0x009a_0680, &[Sample(4)]),
            Answer(0x009a_0a40, &[Sample(5)]),
            Answer(
                0x0098_1340,
                &[Sample(6), Sample(7), Sample(8), Sample(9), Sample(10)],
            ),
            Answer(0x006e_bf90, &[Sample(11)]),
            Answer(0x009a_35f0, &[Sample(12)]),
            Answer(0x009a_3460, &[Sample(13)]),
            Answer(0x006e_4d00, &[Sample(14), Sample(15)]),
            Answer(0x009a_3410, &[Sample(16)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_invoke_world_location_save_paths() {
    Diff::new(entry!(
        0x009a_2bf0,
        combat_groups::combatstate_invoke_world_location_save(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Answer(0x0052_7b70, &[Sample(2)]),
            Answer(0x0086_5e50, &[Sample(3), Sample(4), Sample(5)]),
            Answer(0x0086_5df0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_invoke_world_location_load_paths() {
    Diff::new(entry!(
        0x009a_2c60,
        combat_groups::combatstate_invoke_world_location_load(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0052_7ba0, &[Sample(2)]),
            Answer(0x0086_4980, &[Sample(3), Sample(4), Sample(5)]),
            Answer(0x0086_48e0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_query_frame_bytes_paths() {
    Diff::new(entry!(0x009a_e4d0, combat_groups::explosion_query_frame_bytes(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_9f50, &[Sample(2), Sample(4), Sample(6)]),
                Answer(0x009a_e540, &[Sample(3), Sample(5), Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x009b_0bf0,
        combat_groups::explosion_invoke_frame_bytes(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_3e00, &[Sample(2)]),
            Answer(0x009b_0c50, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_invoke_frame_bytes_2_paths() {
    Diff::new(entry!(
        0x009b_0c90,
        combat_groups::explosion_invoke_frame_bytes_2(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_3e00, &[Sample(2)]),
            Answer(0x009b_0cf0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_test_in_order_paths() {
    Diff::new(entry!(0x009b_3080, combat_groups::explosion_test_in_order(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x009b_30b0, &[Sample(3)]),
                Answer(0x0056_09f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatprocedureattackmelee_test_pathing_location_from_actor_paths() {
    Diff::new(entry!(0x009d_0590, combat_groups::combatprocedureattackmelee_test_pathing_location_from_actor(Ptr, u32, u32) -> bool)).family(&AI).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x006d_cd70, &[Sample(3)]), Answer(0x006d_7490, &[Sample(4)]), Answer(0x004f_f7e0, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn save_game_paths() {
    Diff::new(entry!(0x009d_2310, combat_groups::save_game(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0099_6ed0, &[Sample(2)]),
                Answer(0x0086_5e50, &[Sample(3), Sample(4)]),
                Answer(
                    0x009a_5eb0,
                    &[Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn save_game_2_paths() {
    Diff::new(entry!(0x009d_5880, combat_groups::save_game_2(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0099_6ed0, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(15),
                    ],
                ),
                Answer(0x009a_5eb0, &[Sample(7), Sample(8)]),
                Answer(0x0052_7b70, &[Sample(13), Sample(14)]),
                Answer(0x009a_5f90, &[Sample(16)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn create_path_paths() {
    Diff::new(entry!(0x009d_7c80, combat_groups::create_path(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x006b_37b0, &[Sample(1)]),
                Answer(0x009d_82e0, &[Sample(2)]),
                Answer(0x009d_7d00, &[Sample(3)]),
                Answer(0x006b_37e0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn virtual_actor_path_handler_save_game_paths() {
    Diff::new(entry!(
        0x009e_b390,
        combat_groups::virtual_actor_path_handler_save_game(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0086_5e50, &[Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_actor_path_handler_load_game_paths() {
    Diff::new(entry!(
        0x009e_b3e0,
        combat_groups::virtual_actor_path_handler_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0086_4980, &[Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_invoke_save_data_paths() {
    Diff::new(entry!(
        0x009f_3850,
        combat_groups::sandboxpackage_invoke_save_data(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0086_5e50, &[Sample(2), Sample(3), Sample(4)]),
            Answer(0x0086_5df0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_invoke_load_data_paths() {
    Diff::new(entry!(
        0x009f_38b0,
        combat_groups::sandboxpackage_invoke_load_data(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0086_4980, &[Sample(2), Sample(3), Sample(4)]),
            Answer(0x0086_48e0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
