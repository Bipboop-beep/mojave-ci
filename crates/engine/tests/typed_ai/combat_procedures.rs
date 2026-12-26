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
    SlotAt(Location, u32, u32, &'static [Value]),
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
            Set8(Global(at), _) | Set32(Global(at), _) | SlotAt(Global(at), ..) => {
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
            Slot(id, slot, results) | SlotAt(_, id, slot, results) => {
                let object = match step {
                    SlotAt(at, ..) => at.addr(),
                    _ => base(id),
                };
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
        d.inputs(&[
            Input::Of(&PATHS[..paths.len()]),
            Input::Of(if float { FLOAT_BITS } else { SEEDS }),
        ])
        .setup(move |e, c| world(e, paths[c.word(0) as usize], c.word(1)))
    }
}

use engine_typed::ai::{combat_procedures, AI};

#[test]
fn combat_target_load_game_paths() {
    Diff::new(entry!(
        0x0098_5800,
        combat_procedures::combat_target_load_game(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0086_48e0, &[Sample(3)]),
                Answer(
                    0x0086_4980,
                    &[Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)],
                ),
                Answer(
                    0x0052_7ba0,
                    &[Sample(9), Sample(10), Sample(11), Sample(13)],
                ),
                Slot(1, 0, &[Bits(0x20), Zero]),
                Answer(
                    0x009a_5ff0,
                    &[Sample(14), Sample(15), Sample(16), Sample(17), Sample(18)],
                ),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0086_48e0, &[Sample(3)]),
                Answer(
                    0x0086_4980,
                    &[Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)],
                ),
                Answer(0x0052_7ba0, &[Sample(9), Sample(10), Sample(11)]),
                Slot(1, 0, &[Zero, Zero]),
                Answer(
                    0x009a_5ff0,
                    &[Sample(14), Sample(15), Sample(16), Sample(17), Sample(18)],
                ),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0086_48e0, &[Sample(3)]),
                Answer(
                    0x0086_4980,
                    &[Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)],
                ),
                Answer(0x0052_7ba0, &[Sample(9), Sample(10), Sample(11)]),
                Slot(1, 0, &[Zero, Bits(0x10)]),
                Answer(
                    0x009a_5ff0,
                    &[
                        Sample(14),
                        Sample(15),
                        Sample(16),
                        Sample(17),
                        Sample(18),
                        Sample(20),
                    ],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_member_count_paths() {
    Diff::new(entry!(0x0098_a4d0, combat_procedures::combatgroup_query_member_count(Ptr) -> f32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0099_0890, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 0xa8),
                    Region(5, 0xa8),
                    Answer(0x0099_0890, &[Bits(2)]),
                    Answer(0x0090_3600, &[At(2), At(5)]),
                    SlotAt(Member(2, 0xa4), 128, 0xc, &[Sample(3)]),
                    SlotAt(Member(2, 0xa4), 128, 0, &[Sample(4)]),
                    SlotAt(Member(5, 0xa4), 129, 0xc, &[Sample(6)]),
                    SlotAt(Member(5, 0xa4), 129, 0, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroup_query_member_count_2_paths() {
    Diff::new(
        entry!(0x0098_cb30, combat_procedures::combatgroup_query_member_count_2(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero]), Region(0, 0xc4)],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x0020_0000)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x343c_0000)]),
                Region(4, 0x10),
                Region(5, 4),
                Region(11, 4),
                Region(12, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0xc), Bits(0xff80_0002)),
                Set32(Member(11, 0), At(12)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(11)]),
                Slot(5, 0x428, &[Zero]),
                Slot(12, 0x428, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(14)]),
                Answer(0x0045_3700, &[Bits(0xff80_0002)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x343c_0000)]),
                Region(4, 0x10),
                Region(5, 4),
                Region(11, 4),
                Region(12, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0xc), Bits(0xff80_0002)),
                Set32(Member(11, 0), At(12)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(11)]),
                Slot(5, 0x428, &[Zero]),
                Slot(12, 0x428, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(14)]),
                Answer(0x0045_3700, &[Bits(0x3f80_0001)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0xb43c_0000)]),
                Region(4, 0x10),
                Region(5, 4),
                Region(11, 4),
                Region(12, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0xc), Bits(0xff80_0002)),
                Set32(Member(11, 0), At(12)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(11)]),
                Slot(5, 0x428, &[Zero]),
                Slot(12, 0x428, &[Bits(1)]),
                Answer(0x0098_1990, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0xb43c_0000)]),
                Region(4, 0x10),
                Region(5, 4),
                Region(11, 0x10),
                Region(12, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0xc), Bits(0xff80_0002)),
                Set32(Member(11, 0), At(12)),
                Set32(Member(11, 0xc), Bits(0x0080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(11)]),
                Slot(5, 0x428, &[Zero]),
                Slot(12, 0x428, &[Bits(1)]),
                Answer(0x0098_1990, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_member_count_3_paths() {
    Diff::new(
        entry!(0x0098_cc20, combat_procedures::combatgroup_query_member_count_3(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero]), Region(0, 0xc8)],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(8)]),
                Answer(0x0099_0890, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x343d_0000)]),
                Region(4, 0x10),
                Region(5, 4),
                Region(12, 0x10),
                Region(13, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0xc), Bits(0x0080_0001)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 0xc), Bits(0x8000_0000)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(12)]),
                Slot(5, 0x428, &[Zero]),
                Slot(13, 0x428, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x3435_0000)]),
                Region(4, 4),
                Region(5, 4),
                Region(12, 0x10),
                Region(13, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 0xc), Bits(0x8000_0000)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(12)]),
                Slot(5, 0x428, &[Bits(0x1000)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x0097_9260, &[Bits(0x8080_0001)]),
                Slot(13, 0x428, &[Bits(0x1000_0000)]),
                Answer(0x0098_1990, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x3435_0000)]),
                Region(4, 4),
                Region(5, 4),
                Region(12, 0x10),
                Region(13, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 0xc), Bits(0x8000_0000)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(12)]),
                Slot(5, 0x428, &[Bits(0x1000)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x0097_9260, &[Bits(0x0080_0001)]),
                Slot(13, 0x428, &[Bits(0x1000_0000)]),
                Answer(0x0098_1990, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x3c35_0000)]),
                Region(4, 4),
                Region(5, 4),
                Region(12, 0x10),
                Region(13, 4),
                Set32(Member(4, 0), At(5)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 0xc), Bits(0x8000_0000)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(4), At(12)]),
                Slot(5, 0x428, &[Bits(0x1000)]),
                Answer(0x0098_1990, &[Bits(1), Zero]),
                Slot(13, 0x428, &[Bits(0x1000_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_advance_can_execute_paths() {
    Diff::new(entry!(0x0099_0d60, combat_procedures::combat_group_strategy_advance_can_execute(Ptr, Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0099_0890, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0099_0890, &[Bits(0x4000_0000)]), Answer(0x0098_a470, &[Bits(2)]), Answer(0x0099_0540, &[Bits(0x8000_0002)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0099_0890, &[Bits(0x4000_0000)]), Answer(0x0098_a470, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Region(8,4), Region(9,4), Region(11,4), Region(18,4), Region(19,4), Region(21,4), Set32(Global(0x0103_4294),Sample(4)), Set32(Member(8,0),At(9)), Set32(Global(0x0101_ece0),Bits(0x10)), Set32(Global(0x0101_ece4),Bits(0xb800_1008)), Set32(Member(18,0),At(19)), Answer(0x0099_0890, &[Bits(0x4000_0000), Bits(0x0020_0000)]), Answer(0x0098_a470, &[Bits(2)]), Answer(0x0099_0540, &[Bits(2)]), Answer(0x0099_0aa0, &[At(8), At(18)]), Slot(9,0x428, &[Sample(10)]), Answer(0x0040_30b0, &[At(11), At(21)]), Slot(11,0x1f4, &[Sample(12)]), Slot(9,0x1f4, &[Sample(13)]), Answer(0x0043_9ef0, &[Sample(14), Sample(24)]), Answer(0x004a_7290, &[Bits(0x0002_0000), Bits(0x8041_3018)]), Slot(19,0x428, &[Sample(20)]), Slot(21,0x1f4, &[Sample(22)]), Slot(19,0x1f4, &[Sample(23)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0099_0890, &[Bits(0x4000_0000), Zero]), Answer(0x0098_a470, &[Bits(2)]), Answer(0x0099_0540, &[Bits(2)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Region(8,4), Region(9,4), Set32(Global(0x0103_4294),Sample(4)), Set32(Member(8,0),At(9)), Answer(0x0099_0890, &[Bits(0x4000_0000), Bits(1)]), Answer(0x0098_a470, &[Bits(2)]), Answer(0x0099_0540, &[Bits(2)]), Answer(0x0099_0aa0, &[At(8)]), Slot(9,0x428, &[Sample(10)]), Answer(0x0040_30b0, &[Zero])]], true).run().assert_same();
}

#[test]
fn test_plan_is_done_paths() {
    Diff::new(entry!(0x0099_4050, combat_procedures::test_plan_is_done(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x34),
                    Region(17, 0x10),
                    Region(19, 4),
                    Set32(Member(0, 8), Bits(0xc)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x30), At(17)),
                    Set32(Member(17, 0), At(19)),
                    Set32(Member(17, 0xc), Zero),
                    Answer(0x0097_e490, &[Bits(1), Zero, Sample(29)]),
                    Answer(0x008c_dd90, &[Bits(0x3443_0000)]),
                    Answer(0x009e_e040, &[Zero]),
                    Slot(19, 8, &[Bits(1)]),
                    Answer(0x0098_0470, &[Zero]),
                    Answer(0x0098_04d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0097_e490, &[Zero, Bits(0x80), Sample(29)]),
                    Answer(0x0099_4250, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 0x10),
                    Region(6, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(6)),
                    Answer(0x0097_e490, &[Zero, Bits(1), Bits(0x80), Sample(29)]),
                    Answer(0x0099_4250, &[Bits(0x80)]),
                    Slot(6, 4, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x34),
                    Region(17, 0x10),
                    Region(19, 4),
                    Set32(Member(0, 8), Bits(0xc)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x30), At(17)),
                    Set32(Member(17, 0), At(19)),
                    Set32(Member(17, 0xc), Zero),
                    Answer(0x0097_e490, &[Bits(0x10), Zero, Sample(29)]),
                    Answer(0x008c_dd90, &[Bits(0x3543_0000)]),
                    Answer(0x0098_0250, &[Sample(25)]),
                    Slot(19, 4, &[Sample(26)]),
                    Answer(0x009d_b930, &[Sample(27)]),
                    Answer(0x0054_68d0, &[Sample(28)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x34),
                    Region(17, 0x10),
                    Region(19, 4),
                    Set32(Member(0, 8), Bits(0xc)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x30), At(17)),
                    Set32(Member(17, 0), At(19)),
                    Set32(Member(17, 0xc), Zero),
                    Answer(0x0097_e490, &[Bits(0x10), Zero, Sample(29)]),
                    Answer(0x008c_dd90, &[Bits(0x3443_0000)]),
                    Answer(0x009e_e040, &[Bits(4)]),
                    Answer(0x0098_0250, &[Sample(25)]),
                    Slot(19, 4, &[Sample(26)]),
                    Answer(0x009d_b930, &[Sample(27)]),
                    Answer(0x0054_68d0, &[Sample(28)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(4, 0x34),
                    Region(17, 0x10),
                    Region(19, 4),
                    Set32(Member(0, 8), Bits(0xc)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x30), At(17)),
                    Set32(Member(17, 0), At(19)),
                    Set32(Member(17, 0xc), Bits(4)),
                    Answer(0x0097_e490, &[Bits(0x10), Zero, Sample(29)]),
                    Answer(0x008c_dd90, &[Bits(0x3443_0000)]),
                    Answer(0x009e_e040, &[Bits(4)]),
                    Slot(19, 8, &[Zero]),
                    Answer(0x0098_0250, &[Sample(25)]),
                    Slot(19, 4, &[Sample(26)]),
                    Answer(0x009d_b930, &[Sample(27)]),
                    Answer(0x0054_68d0, &[Sample(28)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatstate_update_b_has_hand_to_hand_equip_paths() {
    Diff::new(entry!(
        0x0099_7c30,
        combat_procedures::combatstate_update_b_has_hand_to_hand_equip(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c9),
            Region(2, 0xa8),
            Answer(0x0097_ae90, &[At(2)]),
            Answer(0x0097_f310, &[Sample(3)]),
            Answer(0x0099_93c0, &[Sample(5)]),
            Answer(0x0099_7cb0, &[Sample(6)]),
            SlotAt(Member(2, 0xa4), 128, 8, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_build_covered_move_request_paths() {
    Diff::new(entry!(
        0x0099_d310,
        combat_procedures::combat_state_build_covered_move_request(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Bits(1)]),
                Answer(0x0045_3700, &[Sample(12)]),
                Answer(0x006e_4320, &[Sample(13)]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Set8(Member(0, 0x74), Bits(1)),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[Bits(0x0100_0000)]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x0097_ee90, &[Bits(1)]),
                Answer(0x006e_4fb0, &[Sample(20)]),
                Answer(0x0099_cb70, &[Sample(21)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[Bits(0x0100_0000)]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x0097_ee90, &[Zero]),
                Answer(0x006e_4fb0, &[Sample(20)]),
                Answer(0x0099_cb70, &[Sample(21)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Region(4, 4),
                Set8(Member(0, 0x74), Zero),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[At(4)]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x0097_ee90, &[Bits(1)]),
                Slot(4, 0x1f4, &[Sample(18)]),
                Answer(0x006e_4f10, &[Sample(19)]),
                Answer(0x006e_4fb0, &[Sample(20)]),
                Answer(0x0099_cb70, &[Sample(21)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Region(4, 4),
                Region(24, 4),
                Set8(Member(0, 0x74), Zero),
                Set32(Member(0, 0xe4), At(24)),
                Set8(Member(24, 1), Zero),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[At(4)]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x0097_ee90, &[Bits(1)]),
                Slot(4, 0x1f4, &[Sample(18)]),
                Answer(0x006e_4f10, &[Sample(19)]),
                Answer(0x006e_4fb0, &[Sample(20)]),
                Answer(0x0099_cb70, &[Sample(21)]),
                Answer(0x006e_4f90, &[Sample(22)]),
                Answer(0x009a_0e10, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Region(3, 0xa8),
                Region(4, 4),
                Region(24, 4),
                Set8(Member(0, 0x74), Zero),
                Set32(Member(0, 0xe4), At(24)),
                Set8(Member(24, 1), Bits(1)),
                Answer(0x0097_ae90, &[At(3)]),
                Answer(0x0040_30b0, &[At(4)]),
                Answer(0x008b_e1b0, &[Sample(5)]),
                Answer(0x0050_7610, &[Sample(6)]),
                Answer(0x008a_0b10, &[Sample(7)]),
                Answer(0x006e_5ee0, &[Sample(8)]),
                Answer(0x0045_36e0, &[Sample(9)]),
                Answer(0x006e_4ef0, &[Sample(10)]),
                Answer(0x0099_8a30, &[Zero]),
                SlotAt(Member(3, 0xa4), 128, 8, &[Sample(14)]),
                Answer(0x0050_76c0, &[Sample(15)]),
                Answer(0x0097_ee90, &[Bits(1)]),
                Slot(4, 0x1f4, &[Sample(18)]),
                Answer(0x006e_4f10, &[Sample(19)]),
                Answer(0x006e_4fb0, &[Sample(20)]),
                Answer(0x0099_cb70, &[Sample(21)]),
                Answer(0x006e_4f90, &[Sample(22), Sample(26)]),
                Answer(0x009a_0e10, &[Sample(23)]),
                Answer(0x007c_b2e0, &[Sample(27)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_invoke_save_data_paths() {
    Diff::new(entry!(
        0x009a_2de0,
        combat_procedures::pathing_cover_location_invoke_save_data(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Answer(
                0x0086_5e50,
                &[
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(8),
                    Sample(9),
                ],
            ),
            SlotAt(Member(0, 0x14), 128, 0, &[Sample(7)]),
            Answer(0x0098_2c20, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_invoke_load_data_paths() {
    Diff::new(entry!(
        0x009a_2ea0,
        combat_procedures::combatstate_invoke_load_data(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Answer(
                0x0086_4980,
                &[
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(8),
                    Sample(9),
                ],
            ),
            SlotAt(Member(0, 0x14), 128, 4, &[Sample(7)]),
            Answer(0x0098_2ca0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_update_record_paths() {
    Diff::new(entry!(
        0x009a_e580,
        combat_procedures::explosion_update_record(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x8c),
            Answer(0x0084_d030, &[Sample(2)]),
            Slot(0, 0x2f8, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hit_data_initialize_explosion_data_paths() {
    Diff::new(entry!(
        0x009b_5770,
        combat_procedures::hit_data_initialize_explosion_data(Ptr, u32, u32, u32, f32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Sample(2), Zero, Sample(4)])],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero, Sample(4)]),
                Region(0, 0x1c),
                Answer(0x0040_7e00, &[Sample(7)]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x1c),
                Region(3, 4),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Zero]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(13, 4),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Bits(1), At(13), Zero]),
                Slot(13, 0x100, &[Bits(1)]),
                Answer(0x008a_1710, &[Bits(1)]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Zero]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(13, 4),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Bits(0x1000_0000), At(13)]),
                Slot(13, 0x100, &[Zero]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(13, 4),
                Region(15, 0x6c),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(15, 0x68), Zero),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Bits(0x1000_0000), At(13), At(15)]),
                Slot(13, 0x100, &[Bits(4)]),
                Answer(0x008a_1710, &[Zero]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(13, 4),
                Region(15, 0x6c),
                Region(17, 4),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(15, 0x68), At(17)),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Bits(0x1000_0000), At(13), At(15)]),
                Slot(13, 0x100, &[Bits(4)]),
                Answer(0x008a_1710, &[Zero]),
                Slot(17, 0x148, &[Zero]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(13, 4),
                Region(15, 0x6c),
                Region(17, 4),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(15, 0x68), At(17)),
                Answer(0x0040_7e00, &[Sample(7)]),
                Slot(3, 0x220, &[Bits(0x80)]),
                Answer(0x009b_0900, &[Zero]),
                Answer(0x009a_cce0, &[Bits(0x1000_0000), At(13), At(15)]),
                Slot(13, 0x100, &[Bits(4)]),
                Answer(0x008a_1710, &[Zero]),
                Slot(17, 0x148, &[Bits(0x8000_0000)]),
                Answer(0x004b_cdb0, &[Sample(19)]),
                Answer(0x009b_5a30, &[Sample(23)]),
                Answer(0x009b_7060, &[Sample(24)]),
                Answer(0x009b_73d0, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_display_debug_text_paths() {
    Diff::new(entry!(
        0x009c_b890,
        combat_procedures::combat_procedure_attack_grenade_display_debug_text(Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x31),
                Region(1, 4),
                Set32(Member(0, 0x10), Zero),
                Set8(Member(0, 0x30), Bits(1)),
                Slot(1, 0x14, &[Sample(5), Sample(10), Sample(12)]),
                Answer(0x0097_fa50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x31),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Set8(Member(0, 0x30), Bits(1)),
                Slot(1, 0x14, &[Sample(6), Sample(10), Sample(12)]),
                Answer(0x0097_fa50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x31),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
                Set8(Member(0, 0x30), Bits(1)),
                Slot(1, 0x14, &[Sample(10), Sample(12)]),
                Answer(0x0097_fa50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x31),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
                Set8(Member(0, 0x30), Zero),
                Slot(1, 0x14, &[Sample(10)]),
                Answer(0x0097_fa50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x31),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
                Set8(Member(0, 0x30), Zero),
                Slot(1, 0x14, &[Sample(10), Sample(16)]),
                Answer(0x0097_fa50, &[Bits(0x80)]),
                Answer(0x006b_9130, &[Sample(14)]),
                Answer(0x0043_5e00, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn display_debug_text_paths() {
    Diff::new(entry!(
        0x009c_bf10,
        combat_procedures::display_debug_text(Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x1c), Zero),
                Slot(1, 0x14, &[Sample(6), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x1c), Bits(2)),
                Slot(1, 0x14, &[Sample(6), Sample(10)]),
                Answer(0x0040_8da0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0x10), Zero),
                Slot(1, 0x14, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackmelee_invoke_get_target_paths() {
    Diff::new(entry!(
        0x009c_f570,
        combat_procedures::combatprocedureattackmelee_invoke_get_target(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x6c),
                Region(0, 8),
                Set32(Member(1, 0x68), Zero),
                Answer(0x0099_6e00, &[At(1)]),
                Answer(0x0082_5c00, &[Bits(3)]),
                Answer(0x0098_18b0, &[Zero]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x009c_c510, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0099_6e00, &[Zero]),
                Answer(0x0082_5c00, &[Bits(3)]),
                Answer(0x0098_18b0, &[Zero]),
                Answer(0x009c_c510, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x6c),
                Region(6, 4),
                Region(0, 8),
                Set32(Member(1, 0x68), At(6)),
                Answer(0x0099_6e00, &[At(1)]),
                Answer(0x0082_5c00, &[Bits(3)]),
                Slot(6, 0x610, &[Zero]),
                Answer(0x0098_18b0, &[Zero]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x009c_c510, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x6c),
                Region(6, 4),
                Region(0, 8),
                Set32(Member(1, 0x68), At(6)),
                Answer(0x0099_6e00, &[At(1)]),
                Answer(0x0082_5c00, &[Bits(3)]),
                Slot(6, 0x610, &[Zero]),
                Answer(0x0098_18b0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x6c),
                Region(6, 4),
                Region(0, 8),
                Set32(Member(1, 0x68), At(6)),
                Answer(0x0099_6e00, &[At(1)]),
                Answer(0x0082_5c00, &[Bits(3)]),
                Slot(6, 0x610, &[Zero]),
                Answer(0x0098_18b0, &[Zero]),
                Slot(1, 0x22c, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0099_6e00, &[Bits(0x3431_0000)]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x009c_ced0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0099_6e00, &[Bits(0x3431_0000)]),
                Answer(0x0082_5c00, &[Bits(1)]),
                Answer(0x009c_cfb0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0099_6e00, &[Bits(0x3431_0000)]),
                Answer(0x0082_5c00, &[Bits(2)]),
                Answer(0x009c_d3d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0099_6e00, &[Bits(0x3431_0000)]),
                Answer(0x0082_5c00, &[Bits(0x4000_0002)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn is_target_moving_away_paths() {
    Diff::new(entry!(0x009c_fd70, combat_procedures::is_target_moving_away(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011f_426c), Sample(1)),
                    Set32(Global(0x011f_4270), Sample(2)),
                    Set32(Global(0x011f_4274), Sample(3)),
                    Answer(0x0099_6e00, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011f_426c), Sample(1)),
                    Set32(Global(0x011f_4270), Sample(2)),
                    Set32(Global(0x011f_4274), Sample(3)),
                    Answer(0x0099_6e00, &[Bits(0x8000_0000), Sample(5)]),
                    Answer(0x0049_38e0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(7, 4),
                    Region(9, 4),
                    Region(13, 4),
                    Set32(Global(0x011f_426c), Sample(1)),
                    Set32(Global(0x011f_4270), Sample(2)),
                    Set32(Global(0x011f_4274), Sample(3)),
                    Answer(0x0099_6e00, &[Bits(0x8000_0000), Sample(5), At(7), At(9)]),
                    Answer(0x0049_38e0, &[Bits(0x80)]),
                    Slot(7, 0x2ac, &[Sample(8)]),
                    Slot(9, 0x1f4, &[Sample(10)]),
                    Answer(0x0043_9e90, &[Sample(11)]),
                    Answer(0x009c_fd20, &[Sample(12)]),
                    Answer(0x0099_6de0, &[At(13)]),
                    Slot(13, 0x1f4, &[Sample(14)]),
                    Answer(0x0043_9ef0, &[Sample(15)]),
                    Answer(0x004a_7290, &[Sample(16)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_moving_target_velocity_paths() {
    Diff::new(entry!(0x009c_fe90, combat_procedures::get_moving_target_velocity(Ptr) -> f64))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0099_6e00, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(7, 4),
                    Set32(Global(0x011f_426c), Sample(4)),
                    Set32(Global(0x011f_4270), Sample(5)),
                    Set32(Global(0x011f_4274), Sample(6)),
                    Answer(0x0099_6e00, &[Bits(0x8000_0000), Sample(2), At(7)]),
                    Answer(0x0049_38e0, &[Bits(1)]),
                    Slot(7, 0x2ac, &[Sample(8)]),
                    Answer(0x0058_9850, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0099_6e00, &[Bits(0x8000_0000), Sample(2)]),
                    Answer(0x0049_38e0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn load_game_paths() {
    Diff::new(entry!(0x009d_0790, combat_procedures::load_game(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(4),
                            Sample(5),
                            Sample(6),
                            Sample(15),
                            Sample(16),
                        ],
                    ),
                    Answer(
                        0x009a_5f20,
                        &[
                            Sample(7),
                            Sample(8),
                            Sample(9),
                            Sample(10),
                            Sample(11),
                            Sample(12),
                        ],
                    ),
                    Slot(1, 0, &[Bits(0x40)]),
                    Answer(0x009a_5ff0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(4),
                            Sample(5),
                            Sample(6),
                            Sample(15),
                            Sample(16),
                        ],
                    ),
                    Answer(
                        0x009a_5f20,
                        &[
                            Sample(7),
                            Sample(8),
                            Sample(9),
                            Sample(10),
                            Sample(11),
                            Sample(12),
                        ],
                    ),
                    Slot(1, 0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn display_debug_text_2_paths() {
    Diff::new(entry!(
        0x009d_6750,
        combat_procedures::display_debug_text_2(Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0x10), Zero),
                Slot(1, 0x14, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Slot(1, 0x14, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Slot(1, 0x14, &[Sample(7), Sample(10)]),
                Answer(0x006b_9130, &[Sample(8)]),
                Answer(0x0043_5e00, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0002)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_actor_path_handler_print_current_status_paths() {
    Diff::new(entry!(
        0x009e_b2b0,
        combat_procedures::virtual_actor_path_handler_print_current_status(Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x18),
                Region(4, 4),
                Region(5, 0xc),
                Region(1, 4),
                Set32(Member(0, 4), At(4)),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(4, 0x1f4, &[At(5)]),
                Slot(1, 0x14, &[Sample(9), Sample(13)]),
                Answer(0x005a_4320, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(5, 0xc),
                Region(1, 4),
                Set32(Member(0, 4), At(4)),
                Set32(Member(0, 0xc), Zero),
                Slot(4, 0x1f4, &[At(5)]),
                Slot(1, 0x14, &[Sample(9), Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn dialogue_package_dialogue_package_paths() {
    Diff::new(entry!(0x009e_dd80, combat_procedures::dialogue_package_dialogue_package(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1), At(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xcd), Region(2,4), Set32(Global(0x011d_ea3c),Sample(28)), Answer(0x0067_07c0, &[Sample(7)]), Answer(0x0041_a250, &[Sample(9)]), Answer(0x0083_b9a0, &[Sample(11)]), Slot(2,0x200, &[Sample(17)]), Answer(0x0096_7730, &[Sample(29)])], &[Arguments(&[At(0), Zero, At(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xcd), Region(2,4), Set32(Global(0x011d_ea3c),Sample(28)), Answer(0x0067_07c0, &[Sample(7)]), Answer(0x0041_a250, &[Sample(9)]), Slot(2,0x200, &[Sample(17)]), Answer(0x0096_7730, &[Sample(29)])]], true).run().assert_same();
}

#[test]
fn spectatorpackage_invoke_threat_info_list_paths() {
    Diff::new(entry!(
        0x009f_8330,
        combat_procedures::spectatorpackage_invoke_threat_info_list(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x8000_0001)),
                Slot(1, 0x42c, &[Zero]),
                Answer(0x009f_8b30, &[Sample(10)]),
                Answer(0x009f_8a80, &[Sample(11)]),
                Answer(0x009f_6c20, &[Sample(12)]),
                Answer(0x009f_76e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xac),
                Region(4, 4),
                Region(7, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(4, 0), Bits(0x3430_0000)),
                Set32(Member(7, 0), Zero),
                Slot(1, 0x42c, &[Zero]),
                Answer(0x009f_8a80, &[At(4), At(7), Sample(11)]),
                Answer(0x009f_8b30, &[Sample(10)]),
                Answer(0x009f_6c20, &[Sample(12)]),
                Answer(0x009f_76e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xac),
                Region(4, 8),
                Region(7, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(4, 0), Bits(0x3431_0000)),
                Set32(Member(4, 4), Bits(0x80)),
                Set32(Member(7, 0), Zero),
                Slot(1, 0x42c, &[Zero]),
                Answer(0x009f_8a80, &[At(4), At(7), Sample(11)]),
                Answer(0x009f_8b30, &[Sample(10)]),
                Answer(0x009f_6c20, &[Sample(12)]),
                Answer(0x009f_76e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xac),
                Region(4, 8),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(4, 0), Bits(0x3431_0000)),
                Set32(Member(4, 4), Zero),
                Slot(1, 0x42c, &[Zero]),
                Answer(0x009f_8a80, &[At(4)]),
                Answer(0x009f_6c20, &[Sample(12)]),
                Answer(0x009f_76e0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_time_stamp_age_paths() {
    Diff::new(entry!(0x0098_5bb0, combat_procedures::combatgroup_query_time_stamp_age(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0043_5e00, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroup_get_f_detection_event_time_stamp_paths() {
    Diff::new(
        entry!(0x0098_71e0, combat_procedures::combatgroup_get_f_detection_event_time_stamp(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x60),
            Set32(Global(0x0101_2060), Sample(2)),
            Set32(Global(0x0101_2064), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_test_f_last_detected_time_stamp_paths() {
    Diff::new(
        entry!(0x0098_97a0, combat_procedures::combatgroup_test_f_last_detected_time_stamp(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Answer(0x0043_5e00, &[Sample(1)]),
            Answer(0x0040_3e20, &[At(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroupstrategy_construct_paths() {
    Diff::new(entry!(0x0099_0480, combat_procedures::combatgroupstrategy_construct(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x60)]], true)
        .run()
        .assert_same();
}

#[test]
fn combatstate_test_time_stamp_elapsed_paths() {
    Diff::new(
        entry!(0x0099_8980, combat_procedures::combatstate_test_time_stamp_elapsed(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Answer(0x0043_5e00, &[Sample(1)]),
            Answer(0x0040_3e20, &[At(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_address_of_zero_double_paths() {
    Diff::new(
        entry!(0x0099_90c0, combat_procedures::combatstate_address_of_zero_double(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 8),
            Set32(Global(0x0101_2060), Sample(1)),
            Set32(Global(0x0101_2064), Sample(2)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_test_step_paths() {
    Diff::new(entry!(0x0099_9120, combat_procedures::combatstate_test_step(u32) -> bool))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2060), Sample(2)),
                Set32(Global(0x0101_2064), Sample(3)),
                Answer(0x006b_9130, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_save_game_paths() {
    Diff::new(entry!(
        0x009c_b9c0,
        combat_procedures::combat_procedure_attack_grenade_save_game(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0099_6ed0, &[Sample(2)]),
            Answer(
                0x0086_5e50,
                &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
            ),
            Answer(0x009a_5eb0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_load_game_paths() {
    Diff::new(entry!(
        0x009c_ba50,
        combat_procedures::combat_procedure_attack_grenade_load_game(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0099_6ef0, &[Sample(2)]),
            Answer(
                0x0086_4980,
                &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
            ),
            Answer(0x009a_5f20, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

fn melee_range_cases(diff: Diff) {
    diff.control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(FLOAT_BITS),
            Input::Of(&[
                0,
                1.0f32.to_bits(),
                2.0f32.to_bits(),
                3.0f32.to_bits(),
                0x7f80_1234,
            ]),
        ])
        .setup(|e, c| {
            let mut args = world(
                e,
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                    Region(0, 8),
                    Answer(0x0099_6de0, &[Sample(4)]),
                    Answer(0x0098_0070, &[Sample(6)]),
                    Answer(0x0055_24b0, &[Sample(7)]),
                ],
                c.word(0),
            );
            // Keep the generated pair alongside distances below, at and above reach and an unordered pair.
            if c.word(1) != 0 {
                args[1] = c.word(1);
                args[2] = 2.0f32.to_bits();
            }
            args
        })
        .run()
        .assert_same();
}
#[test]
fn combatprocedureattackmelee_test_get_attacker_paths() {
    melee_range_cases(Diff::new(
        entry!(0x009c_efd0, combat_procedures::combatprocedureattackmelee_test_get_attacker(Ptr, f32, f32, u32) -> bool),
    ));
}
#[test]
fn outside_attack_range_paths() {
    melee_range_cases(Diff::new(
        entry!(0x009c_f030, combat_procedures::outside_attack_range(Ptr, f32, f32, u32) -> bool),
    ));
}

#[test]
fn save_game_paths() {
    Diff::new(entry!(0x009d_0690, combat_procedures::save_game(Ptr, u32)))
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
                        Sample(14),
                        Sample(15),
                    ],
                ),
                Answer(
                    0x009a_5eb0,
                    &[
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                    ],
                ),
                Answer(0x009a_5f90, &[Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatprocedurebeincover_query_argument_paths() {
    Diff::new(
        entry!(0x009d_32e0, combat_procedures::combatprocedurebeincover_query_argument(u32) -> f64),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x28),
            Answer(0x0047_6b70, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedurebeincover_query_argument_2_paths() {
    Diff::new(entry!(0x009d_3310, combat_procedures::combatprocedurebeincover_query_argument_2(u32) -> f64))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Answer(0x0047_6b70, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatprocedurebeincover_query_argument_3_paths() {
    Diff::new(entry!(0x009d_3340, combat_procedures::combatprocedurebeincover_query_argument_3(u32) -> f64))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Answer(0x0047_6b70, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn player_mover_save_game_paths() {
    Diff::new(entry!(
        0x009e_a5a0,
        combat_procedures::player_mover_save_game(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009d_f100, &[Sample(2)]),
            Answer(0x0086_5e50, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_mover_load_game_paths() {
    Diff::new(entry!(
        0x009e_a610,
        combat_procedures::player_mover_load_game(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009d_f3d0, &[Sample(2)]),
            Answer(0x0086_4980, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_actor_path_handler_get_distance_remaining_paths() {
    Diff::new(
        entry!(0x009e_b070, combat_procedures::virtual_actor_path_handler_get_distance_remaining(Ptr) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            Answer(0x0040_4010, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn trespass_package_save_game_paths() {
    Diff::new(entry!(
        0x009f_9790,
        combat_procedures::trespass_package_save_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x90),
            Answer(0x0067_97c0, &[Sample(2)]),
            Answer(
                0x0086_5e50,
                &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
            ),
            Answer(0x0086_5df0, &[Sample(9), Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn trespass_package_load_game_paths() {
    Diff::new(entry!(
        0x009f_9840,
        combat_procedures::trespass_package_load_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0067_98c0, &[Sample(2)]),
            Answer(
                0x0086_4980,
                &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
            ),
            Answer(0x0086_48e0, &[Sample(8), Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_query_distance_squared_paths() {
    Diff::new(
        entry!(0x0098_5b40, combat_procedures::combatgroup_query_distance_squared(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Global(0x0108_d5a0), Sample(4)),
                Set32(Global(0x0108_d598), Sample(6)),
                Set32(Global(0x0108_d59c), Sample(7)),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Global(0x0102_0758), Sample(9)),
                Set32(Global(0x0102_075c), Sample(10)),
                Answer(0x0098_5bb0, &[Sample(2)]),
                Answer(0x0052_7a40, &[Sample(3)]),
                Answer(0x0040_ebd0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Global(0x0108_d5a0), Sample(4)),
                Set32(Global(0x0108_d598), Sample(6)),
                Set32(Global(0x0108_d59c), Sample(7)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0098_5bb0, &[Sample(2)]),
                Answer(0x0052_7a40, &[Sample(3)]),
                Answer(0x0040_ebd0, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_check_group_strategy_chosen_time_stamp_paths() {
    Diff::new(entry!(0x0098_a470, combat_procedures::combat_group_check_group_strategy_chosen_time_stamp(Ptr, u32, f32) -> bool)).family(&AI).with_paths(&[&[Arguments(&[Zero, Zero, Sample(2)]), Set32(Global(0x0101_2060),Bits(0x4000_0000)), Set32(Global(0x0101_2064),Bits(0x3ff0_0000)), Answer(0x006a_7f50, &[Bits(0x3f80_0002)])], &[Arguments(&[At(0), Zero, Sample(2)]), Region(0,0x44), Set32(Global(0x0101_2060),Bits(2)), Set32(Global(0x0101_2064),Bits(0xfff0_0001)), Set32(Member(0,0x40),Zero), Answer(0x006a_7f50, &[Bits(0x3f80_0000)]), Answer(0x0043_5e00, &[Sample(7)])], &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0,0x44), Set32(Global(0x0101_2060),Bits(2)), Set32(Global(0x0101_2064),Bits(0xfff0_0001)), Set32(Member(0,0x40),Zero), Answer(0x006a_7f50, &[Bits(0x4000_0000)])]], true).run().assert_same();
}

#[test]
fn combatgroup_compute_member_health_percentage_paths() {
    Diff::new(
        entry!(0x0099_0500, combat_procedures::combatgroup_compute_member_health_percentage(Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x37f2_0180)),
                Set32(Member(0, 0x14), Bits(0x0024_0300)),
                Answer(0x0098_a4d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x0101_2060), Bits(4)),
                Set32(Global(0x0101_2064), Bits(0x8000_1000)),
                Set32(Member(0, 0x14), Bits(0x4080_9f21)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_strategy_fall_back_can_execute_paths() {
    Diff::new(entry!(0x0099_0b70, combat_procedures::combat_group_strategy_fall_back_can_execute(Ptr, Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Zero)], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0101_8f5c),Sample(4)), Answer(0x0098_a470, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0101_8f5c),Sample(4)), Set32(Global(0x0102_6998),Zero), Set32(Global(0x0102_699c),Zero), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0500, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x0800_0000)), Set32(Global(0x0101_8f5c),Sample(4)), Set32(Global(0x0102_6998),Bits(0x2008_0000)), Set32(Global(0x0102_699c),Bits(0x1df0_0210)), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0500, &[Bits(0x3f80_0c09)])]], true).run().assert_same();
}

#[test]
fn combatplanner_get_count_paths() {
    Diff::new(entry!(0x0099_6ce0, combat_procedures::combatplanner_get_count(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 0x34), Zero),
                    Set32(Member(0, 0x38), Zero),
                    Set32(Member(0, 0x3c), Zero),
                    Set32(Member(0, 0x40), Zero),
                    Set32(Member(0, 0x44), Zero),
                    Set32(Member(0, 0x48), Zero),
                    Set32(Member(0, 0x4c), Zero),
                    Set32(Member(0, 0x50), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(41, 0x1c),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x2c), At(41)),
                    Set32(Member(41, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(41, 0x1c),
                    Region(42, 0x18),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x2c), At(41)),
                    Set32(Member(41, 0x18), At(42)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatstate_update_argument_paths() {
    Diff::new(entry!(
        0x0099_9260,
        combat_procedures::combatstate_update_argument(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(5, 4),
                Set32(Global(0x0101_712c), Sample(8)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Bits(1), Zero]),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x004d_ff00, &[Zero]),
                Answer(0x008d_7f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(5, 4),
                Set32(Global(0x0101_712c), Sample(8)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Bits(0x80), Zero]),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x004d_ff00, &[Bits(1)]),
                Answer(0x008d_7f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(5, 4),
                Set32(Global(0x0101_712c), Sample(8)),
                Set32(Global(0x0101_7a40), Sample(13)),
                Set32(Global(0x0101_7a44), Sample(14)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_7b78), Sample(18)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Bits(0x80), Bits(1)]),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x004d_ff00, &[Zero, Zero]),
                Answer(0x008d_7f40, &[Sample(9), Sample(19)]),
                Answer(0x0098_0070, &[Sample(11)]),
                Answer(0x0049_5460, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(5, 4),
                Set32(Global(0x0101_712c), Sample(8)),
                Set32(Global(0x0101_7a40), Sample(13)),
                Set32(Global(0x0101_7a44), Sample(14)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_7b78), Sample(18)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Bits(0x80), Bits(1)]),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x004d_ff00, &[Bits(1), Bits(1)]),
                Answer(0x008d_7f40, &[Sample(9), Sample(19)]),
                Answer(0x0098_0070, &[Sample(11)]),
                Answer(0x0049_5460, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(5, 4),
                Set32(Global(0x0101_712c), Sample(8)),
                Set32(Global(0x0101_7a40), Sample(13)),
                Set32(Global(0x0101_7a44), Sample(14)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xa23c_8041)),
                Set32(Global(0x0101_7b78), Sample(18)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008d_7f80, &[Bits(0x80), Bits(0x10)]),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x004d_ff00, &[Bits(8), Zero]),
                Answer(0x008d_7f40, &[Sample(9), Sample(19)]),
                Answer(0x0098_0070, &[Sample(11)]),
                Answer(0x0049_5460, &[Bits(0xd014)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_query_count_paths() {
    Diff::new(entry!(0x0099_a2d0, combat_procedures::combatstate_query_count(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(
                        0x0097_ac90,
                        &[
                            Bits(0xf708_0000),
                            Bits(0x8100_0001),
                            Bits(1),
                            Bits(0x7fa0_0000),
                            Bits(0x4802_0000),
                            Bits(0xff82_0002),
                            Bits(0xc002_0001),
                        ],
                    ),
                    Answer(0x0097_c150, &[Sample(6), Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(
                        0x0097_ac90,
                        &[
                            Bits(0x0040_0000),
                            Bits(0x7f91_114b),
                            Bits(0x0040_0010),
                            Bits(0x7f82_0002),
                            Bits(0x0100_0810),
                            Bits(0x8040_0400),
                            Bits(0x0180_0812),
                        ],
                    ),
                    Answer(0x0097_c150, &[Sample(2), Sample(6), Sample(10)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatstate_update_f_disarmed_dps_paths() {
    Diff::new(entry!(
        0x0099_a720,
        combat_procedures::combatstate_update_f_disarmed_dps(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 4),
                Set32(Member(0, 0x64), Bits(0xd800_0204)),
                Set32(Member(0, 0x58), Bits(0x5080_0205)),
                Answer(0x0040_3e20, &[At(3)]),
                Answer(0x008d_7f40, &[Sample(5)]),
                Answer(0x0099_93c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Bits(0x5800_0204)),
                Set32(Member(0, 0x58), Bits(0x5080_0205)),
                Answer(0x0099_93c0, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_get_last_seen_target_firing_location_paths() {
    Diff::new(entry!(0x0099_abc0, combat_procedures::combat_state_get_last_seen_target_firing_location(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Zero, Zero]), Answer(0x0099_ab50, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(0,0x1c8), Region(1,0xc), Answer(0x0099_ab50, &[Bits(0x80)]), Answer(0x0040_30b0, &[Sample(4)]), Answer(0x009a_8460, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn combatstate_test_frame_bytes_paths() {
    Diff::new(
        entry!(0x0099_cc60, combat_procedures::combatstate_test_frame_bytes(u32, u32, u8) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Set32(Global(0x0108_d658), Zero),
                Set32(Global(0x0108_d65c), Zero),
                Answer(0x005c_3420, &[Sample(3)]),
                Answer(0x0043_9ef0, &[Sample(4)]),
                Answer(0x004a_7290, &[Zero]),
                Answer(0x006d_7490, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x006d_7490, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Set32(Global(0x0108_d658), Zero),
                Set32(Global(0x0108_d65c), Bits(0x0812_0000)),
                Answer(0x005c_3420, &[Sample(3)]),
                Answer(0x0043_9ef0, &[Sample(4)]),
                Answer(0x004a_7290, &[Bits(0x1f8c_0001)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_query_p_location_target_paths() {
    Diff::new(
        entry!(0x009a_0b70, combat_procedures::combatstate_query_p_location_target(Ptr) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(1, 0x20),
                Region(3, 4),
                Set32(Member(0, 0xc4), At(1)),
                Set8(Member(1, 1), Bits(1)),
                Answer(0x0040_3e20, &[At(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(1, 0x20),
                Set32(Member(0, 0xc4), At(1)),
                Set8(Member(1, 1), Zero),
                Set32(Global(0x0101_de30), Sample(7)),
                Set32(Global(0x0101_de34), Sample(8)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_query_p_combat_controller_paths() {
    Diff::new(
        entry!(0x009a_0be0, combat_procedures::combatstate_query_p_combat_controller(Ptr) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(4, 0x20),
                Set32(Member(0, 0xc4), At(4)),
                Answer(0x004f_9bf0, &[Bits(1)]),
                Answer(0x0082_5c00, &[Bits(0xf)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(4, 0x20),
                Set32(Member(0, 0xc4), At(4)),
                Answer(0x004f_9bf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(4, 0x20),
                Region(5, 4),
                Set32(Member(0, 0xc4), At(4)),
                Answer(0x004f_9bf0, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Bits(0x8000_000f)]),
                Answer(0x0040_3e20, &[At(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_test_time_stamp_elapsed_2_paths() {
    Diff::new(
        entry!(0x009a_0d70, combat_procedures::combatstate_test_time_stamp_elapsed_2(Ptr, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0800_0000)]),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x170),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0x16c), Bits(0x8000_0000)),
                Set32(Global(0x0102_0758), Zero),
                Set32(Global(0x0102_075c), Bits(0x4000_0200)),
                Set32(Member(3, 0), Bits(0x0010_0000)),
                Set32(Member(9, 0), Zero),
                Answer(0x0084_4160, &[At(3), At(9)]),
                Answer(0x0043_5e00, &[Bits(0x3fb4_0400), Bits(0x0040_8452)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x170),
                Region(9, 4),
                Set32(Member(0, 0x16c), Bits(1)),
                Set32(Global(0x0102_0758), Zero),
                Set32(Global(0x0102_075c), Bits(0xc7f0_0000)),
                Set32(Member(9, 0), Zero),
                Answer(0x0084_4160, &[Zero, At(9)]),
                Answer(0x0043_5e00, &[Bits(0x3f80_0081), Bits(0xff80_a002)]),
                Answer(0x0098_3720, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_build_unreachable_cover_locations_array_paths() {
    Diff::new(entry!(
        0x009a_0e10,
        combat_procedures::combat_state_build_unreachable_cover_locations_array(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Zero),
                Answer(0x0084_b5c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Bits(2)),
                Set32(Global(0x0102_0758), Bits(0xc000_0001)),
                Set32(Global(0x0102_075c), Bits(0x7ff2_d65a)),
                Answer(0x0084_b5c0, &[Sample(3)]),
                Answer(0x0084_4160, &[Sample(4), Sample(10)]),
                Answer(0x0043_5e00, &[Bits(0xc000_0229), Bits(0x0049_4d5a)]),
                Answer(0x007c_b2e0, &[Sample(9), Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Bits(1)),
                Set32(Global(0x0102_0758), Bits(0xc000_0001)),
                Set32(Global(0x0102_075c), Bits(0x200a_4458)),
                Answer(0x0084_b5c0, &[Sample(3)]),
                Answer(0x0084_4160, &[Sample(4), Sample(10)]),
                Answer(0x0043_5e00, &[Bits(0x4000_0229), Bits(0x8049_4d5a)]),
                Answer(0x0098_3720, &[Sample(8)]),
                Answer(0x007c_b2e0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_boost_confidence_paths() {
    Diff::new(entry!(
        0x009a_1280,
        combat_procedures::combat_state_boost_confidence(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xca),
                Set8(Member(0, 0xc9), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c8),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x42)),
                Set32(Global(0x0101_7a44), Bits(0x6e8b_6200)),
                Set32(Member(0, 0x1c4), Zero),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x7f90_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c8),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), Zero),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), Zero),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(8, 4),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), Zero),
                Set32(Member(0, 0xc4), At(8)),
                Set8(Member(8, 0), Zero),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(8, 4),
                Region(6, 0xc0),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), At(6)),
                Set32(Member(0, 0xc4), At(8)),
                Set8(Member(8, 0), Bits(1)),
                Set32(Global(0x0101_7a10), Bits(1)),
                Set32(Global(0x0101_7a14), Bits(0x201d_d001)),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
                Answer(0x0057_5650, &[Sample(11)]),
                Answer(0x0052_7a40, &[Bits(0x006d_8005)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(8, 4),
                Region(6, 0xc0),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), At(6)),
                Set32(Member(0, 0xc4), At(8)),
                Set8(Member(8, 0), Bits(1)),
                Set32(Global(0x0101_7a10), Bits(1)),
                Set32(Global(0x0101_7a14), Bits(0x201d_d001)),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
                Answer(0x0057_5650, &[Sample(11)]),
                Answer(0x0052_7a40, &[Bits(0x806d_8005)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(8, 4),
                Region(6, 0xc0),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), At(6)),
                Set32(Member(0, 0xc4), At(8)),
                Set8(Member(8, 0), Bits(1)),
                Set32(Global(0x0101_7a10), Bits(1)),
                Set32(Global(0x0101_7a14), Bits(0x201d_d001)),
                Set32(Member(0, 0xe4), Zero),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
                Answer(0x0057_5650, &[Sample(11)]),
                Answer(0x0052_7a40, &[Bits(0x806d_8005)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x40)]),
                Region(0, 0x1c8),
                Region(8, 4),
                Region(6, 0xc0),
                Region(16, 8),
                Set8(Member(0, 0xc9), Zero),
                Set32(Global(0x0101_7a40), Bits(0x40)),
                Set32(Global(0x0101_7a44), Bits(0x2688_0100)),
                Set32(Member(0, 0x1c4), At(6)),
                Set32(Member(0, 0xc4), At(8)),
                Set8(Member(8, 0), Bits(1)),
                Set32(Global(0x0101_7a10), Bits(1)),
                Set32(Global(0x0101_7a14), Bits(0x201d_d001)),
                Set32(Member(0, 0xe4), At(16)),
                Set32(Member(16, 4), Bits(0xc)),
                Answer(0x0047_eeb0, &[Bits(0x8010_0002)]),
                Answer(0x0097_f200, &[Sample(7)]),
                Answer(0x0057_5650, &[Sample(11)]),
                Answer(0x0052_7a40, &[Bits(0x806d_8005)]),
                Answer(0x009a_03d0, &[Sample(18)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn test_read_float_paths() {
    Diff::new(entry!(0x009a_4960, combat_procedures::test_read_float(Ptr, f32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x9280_84e2)]),
                    Answer(0x006a_7f50, &[Bits(0x00eb_2ba4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x3f80_0002)]),
                    Answer(0x006a_7f50, &[Bits(0xbf80_1400), Sample(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_timer_save_game_paths() {
    Diff::new(entry!(
        0x009a_5eb0,
        combat_procedures::combat_timer_save_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x8038_4041)),
                Set32(Global(0x0108_e360), Bits(0x0041_0840)),
                Set32(Global(0x011f_1bf0), Sample(4)),
                Answer(0x0086_5e50, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x4000_0000)),
                Set32(Global(0x0108_e360), Bits(0x8044_0401)),
                Answer(0x0086_5e50, &[Sample(5), Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_timer_load_game_paths() {
    Diff::new(entry!(
        0x009a_5f20,
        combat_procedures::combat_timer_load_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x8003_1600)),
                Set32(Global(0x0108_e360), Bits(0x000b_1522)),
                Set32(Global(0x011f_1bf0), Sample(6)),
                Answer(0x0086_4980, &[Sample(2), Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x3f80_dc01)),
                Set32(Global(0x0108_e360), Bits(0xff80_d402)),
                Answer(0x0086_4980, &[Sample(2), Sample(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_time_stamp_save_game_paths() {
    Diff::new(entry!(
        0x009a_5f90,
        combat_procedures::combat_time_stamp_save_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xc000_0008)),
                Set32(Global(0x0108_e360), Bits(0x3f85_30e1)),
                Answer(0x0086_5e50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xb526)),
                Set32(Global(0x0108_e360), Bits(0xdf92_20c0)),
                Answer(0x0086_5e50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xb526)),
                Set32(Global(0x0108_e360), Bits(0x5f92_20c0)),
                Answer(0x0043_5dd0, &[Sample(4)]),
                Answer(0x0086_5e50, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_time_stamp_load_game_paths() {
    Diff::new(entry!(
        0x009a_5ff0,
        combat_procedures::combat_time_stamp_load_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xc000_0001)),
                Set32(Global(0x0108_e360), Bits(0xbfd1_7fee)),
                Answer(0x0086_4980, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x3f80_0200)),
                Set32(Global(0x0108_e360), Bits(0xc060_0002)),
                Answer(0x0086_4980, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x3f80_0200)),
                Set32(Global(0x0108_e360), Bits(0x4060_0002)),
                Answer(0x0086_4980, &[Sample(2)]),
                Answer(0x0043_5dd0, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn continuous_beam_projectile_initialize_paths() {
    Diff::new(entry!(
        0x009a_b280,
        combat_procedures::continuous_beam_projectile_initialize(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(14, 0x1a4),
                Set32(Member(0, 0x150), Bits(2)),
                Set32(Member(14, 0x1a0), Zero),
                Answer(
                    0x005d_e0a0,
                    &[
                        Sample(1),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                    ],
                ),
                Answer(0x009b_da10, &[Sample(10)]),
                Answer(0x0097_9260, &[Sample(12)]),
                Answer(0x005b_fbd0, &[Sample(13)]),
                Answer(0x0087_4480, &[At(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(14, 0x1a4),
                Set32(Member(0, 0x150), Zero),
                Set32(Member(14, 0x1a0), Zero),
                Answer(
                    0x005d_e0a0,
                    &[
                        Sample(1),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                    ],
                ),
                Answer(0x009b_da10, &[Sample(10)]),
                Answer(0x0087_4480, &[At(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Set32(Member(0, 0x150), Zero),
                Answer(
                    0x005d_e0a0,
                    &[
                        Sample(1),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                    ],
                ),
                Answer(0x009b_da10, &[Sample(10)]),
                Answer(0x0087_4480, &[Zero]),
                Answer(0x005b_5e40, &[Sample(17)]),
                Answer(0x009b_c8f0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(14, 0x1a4),
                Set32(Member(0, 0x150), Zero),
                Set32(Member(14, 0x1a0), Bits(0x1000_0000)),
                Answer(
                    0x005d_e0a0,
                    &[
                        Sample(1),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                    ],
                ),
                Answer(0x009b_da10, &[Sample(10)]),
                Answer(0x0087_4480, &[At(14)]),
                Answer(0x009b_c8f0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_get_image_space_radius_bs_units_paths() {
    Diff::new(entry!(0x009a_c550, combat_procedures::explosion_get_image_space_radius_bs_units(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90),
                    Answer(0x0047_7950, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90),
                    Region(3, 4),
                    Answer(0x0047_7950, &[Zero]),
                    Answer(0x0040_3e20, &[At(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_get_radiation_radius_bs_units_paths() {
    Diff::new(
        entry!(0x009a_d5a0, combat_procedures::explosion_get_radiation_radius_bs_units(Ptr) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Answer(0x0047_7950, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Region(3, 4),
                Answer(0x0047_7950, &[Zero]),
                Answer(0x0040_3e20, &[At(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hitdata_set_f_bonus_mult_paths() {
    Diff::new(entry!(
        0x009b_7840,
        combat_procedures::hitdata_set_f_bonus_mult(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x3f9c_10d0)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Bits(0x8c)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8030_1f40)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Bits(0x864)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackmelee_invoke_word_at_10_paths() {
    Diff::new(entry!(
        0x009c_de10,
        combat_procedures::combatprocedureattackmelee_invoke_word_at_10(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0044_edb0, &[Zero])],
            &[
                Arguments(&[Zero]),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Zero]),
                Answer(0x008d_7f80, &[Bits(1)]),
                Answer(0x009c_d410, &[Sample(4)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0x7ff6_0c49)),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Bits(0x0010_0000)]),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0043_5e00, &[Bits(0x3f91_e140)]),
                Answer(0x0089_4900, &[Bits(1)]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x009c_d5e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0xfff0_0000)),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Bits(0x0010_0000)]),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0043_5e00, &[Bits(0x3f91_e140)]),
                Answer(0x009c_fd20, &[Sample(8)]),
                Answer(0x009c_e560, &[Sample(9)]),
                Answer(0x009c_f030, &[Zero]),
                Answer(0x0089_4900, &[Bits(1)]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x009c_d5e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0xfff0_0000)),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Bits(0x0010_0000)]),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0043_5e00, &[Bits(0x3f91_e140)]),
                Answer(0x009c_fd20, &[Sample(8)]),
                Answer(0x009c_e560, &[Sample(9)]),
                Answer(0x009c_f030, &[Bits(1)]),
                Answer(0x009c_d410, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x51),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0x7ff0_0000)),
                Set8(Member(0, 0x50), Zero),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Zero]),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0043_5e00, &[Bits(0x3f91_e140)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x51),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0x7ff0_0000)),
                Set8(Member(0, 0x50), Bits(8)),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0099_6e00, &[Zero]),
                Answer(0x008d_7f80, &[Zero]),
                Answer(0x0043_5e00, &[Bits(0x3f91_e140)]),
                Answer(0x0082_5c00, &[Bits(2)]),
                Answer(0x009c_f6d0, &[Sample(15)]),
                Answer(0x009c_f570, &[Sample(16)]),
                Answer(0x009c_d5e0, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_current_attack_reach_paths() {
    Diff::new(entry!(0x009c_e560, combat_procedures::get_current_attack_reach(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(0x4001)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x7180_4004)),
                    Answer(0x0099_6de0, &[Sample(1)]),
                    Answer(0x0070_31c0, &[Sample(6)]),
                    Answer(0x009a_69c0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(0x4040_3214)),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0x0022_0202)),
                    Answer(0x0099_6de0, &[Sample(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_facing_target_distance_paths() {
    Diff::new(entry!(0x009c_fd20, combat_procedures::get_facing_target_distance(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x60),
                    Set32(Member(0, 0x5c), Bits(0x8000_0684)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x001f_1000)),
                    Answer(0x0099_6e00, &[Sample(4)]),
                    Answer(0x0099_6de0, &[Sample(5)]),
                    Answer(0x009a_64d0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x60),
                    Set32(Member(0, 0x5c), Bits(0x4000_3002)),
                    Set32(Global(0x0101_2060), Bits(2)),
                    Set32(Global(0x0101_2064), Bits(0xc010_0601)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn aim_at_target_paths() {
    Diff::new(entry!(0x009d_1de0, combat_procedures::aim_at_target(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0043_90c0, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Global(0x0101_e580), Sample(5)),
                    Set32(Global(0x0102_3128), Sample(8)),
                    Set32(Global(0x0102_312c), Sample(9)),
                    Answer(0x0043_90c0, &[Zero]),
                    Answer(0x0099_6de0, &[Sample(2)]),
                    Answer(0x0070_31c0, &[Sample(4)]),
                    Answer(0x009d_1b10, &[Sample(6)]),
                    Answer(0x0040_4010, &[Sample(7)]),
                    Answer(0x009a_6d70, &[Sample(10)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatproceduresearch_query_offset_paths() {
    Diff::new(
        entry!(0x009d_a570, combat_procedures::combatproceduresearch_query_offset(Ptr) -> f32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(1)),
                Answer(0x004a_7bd0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Zero),
                Set32(Global(0x0101_2054), Sample(3)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_actor_path_handler_get_percent_traveled_paths() {
    Diff::new(
        entry!(0x009e_b0b0, combat_procedures::virtual_actor_path_handler_get_percent_traveled(Ptr) -> f32),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x005a_4320, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x005a_4320, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Bits(0x10)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), Bits(3)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xb804_8000)),
                Answer(0x005a_4320, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn crime_crime_paths() {
    Diff::new(entry!(0x009e_b500, combat_procedures::crime_crime(Ptr, u32, u32, u32, u32, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[
                        At(0),
                        Sample(1),
                        Bits(1),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                    ]),
                    Region(0, 0x3c),
                    Answer(0x0096_a2d0, &[Sample(7)]),
                    Answer(0x0043_00a0, &[Sample(8)]),
                    Answer(0x0056_4db0, &[Sample(11)]),
                    Answer(0x009e_b620, &[Sample(18)]),
                    Answer(0x0086_7d20, &[Sample(21)]),
                    Answer(0x0086_7d60, &[Sample(22)]),
                    Answer(0x0086_7c60, &[Sample(23)]),
                    Answer(0x0043_5dd0, &[Sample(25)]),
                    Answer(0x0043_5de0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[
                        At(0),
                        Sample(1),
                        Zero,
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                    ]),
                    Region(0, 0x3c),
                    Answer(0x0096_a2d0, &[Sample(7)]),
                    Answer(0x0043_00a0, &[Sample(8)]),
                    Answer(0x009e_b620, &[Sample(18)]),
                    Answer(0x0086_7d20, &[Sample(21)]),
                    Answer(0x0086_7d60, &[Sample(22)]),
                    Answer(0x0086_7c60, &[Sample(23)]),
                    Answer(0x0043_5dd0, &[Sample(25)]),
                    Answer(0x0043_5de0, &[Sample(26)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_package_update_package_init_load_game_paths() {
    Diff::new(entry!(
        0x009f_0740,
        combat_procedures::tes_package_update_package_init_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0xb0), Bits(1)),
                Set32(Member(0, 0xb4), Bits(1)),
                Set32(Member(0, 0xb8), Bits(1)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4), Sample(7), Sample(10), Sample(13)]),
                Answer(0x00ec_43fb, &[Sample(5), Sample(8), Sample(11), Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0xb0), Bits(1)),
                Set32(Member(0, 0xb4), Bits(1)),
                Set32(Member(0, 0xb8), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4), Sample(7), Sample(10)]),
                Answer(0x00ec_43fb, &[Sample(5), Sample(8), Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0xb0), Zero),
                Set32(Member(0, 0xb4), Zero),
                Set32(Member(0, 0xb8), Zero),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0xb0), Zero),
                Set32(Member(0, 0xb4), Zero),
                Set32(Member(0, 0xb8), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa4), Bits(1)),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0083_c420, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn flee_package_should_shut_down_paths() {
    Diff::new(entry!(0x009f_1990, combat_procedures::flee_package_should_shut_down(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x005a_e380, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x9c),
                    Set32(Member(0, 0x98), Zero),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x005a_e380, &[Bits(1)]),
                    Answer(0x0095_3c50, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x9c),
                    Set32(Member(0, 0x98), Bits(1)),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x005a_e380, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn flee_package_load_game_ov2_paths() {
    Diff::new(entry!(
        0x009f_24d0,
        combat_procedures::flee_package_load_game_ov2(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_98c0, &[Sample(2)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                    ],
                ),
                Answer(0x0086_48e0, &[Sample(10), Sample(11)]),
                Answer(0x0086_4a60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_98c0, &[Sample(2)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                    ],
                ),
                Answer(
                    0x0086_48e0,
                    &[Sample(10), Sample(11), Sample(13), Sample(15)],
                ),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x005a_e3d0, &[Sample(14), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_get_activity_paths() {
    Diff::new(entry!(0x009f_3e20, combat_procedures::sandboxpackage_get_activity(Ptr) -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(0xffff_fffe)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn sand_box_actor_package_data_get_time_difference_paths() {
    Diff::new(entry!(0x009f_41f0, combat_procedures::sand_box_actor_package_data_get_time_difference(Ptr, f32, f32) -> f32)).family(&AI).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0101_2638),Sample(3)), Set32(Global(0x0101_263c),Sample(4)), Answer(0x00ec_62c0, &[Bits(0xd2), Bits(2), Sample(7), Bits(0x85), Bits(0x41), Sample(10)]), Answer(0x00ec_7d40, &[Sample(11)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0101_2638),Sample(3)), Set32(Global(0x0101_263c),Sample(4)), Answer(0x00ec_62c0, &[Bits(0xd2), Bits(2), Sample(7), Bits(0x85), Bits(0xc1), Sample(10)]), Answer(0x00ec_7d40, &[Sample(11)])]], true).run().assert_same();
}

#[test]
fn spectatorpackage_update_threat_info_list_paths() {
    Diff::new(entry!(
        0x009f_8420,
        combat_procedures::spectatorpackage_update_threat_info_list(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0020_0000)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xac),
                Region(3, 0x2e),
                Region(8, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(3, 0), Bits(0x2000)),
                Set32(Member(3, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x009f_8a80, &[At(3), At(8)]),
                Answer(0x009f_8c70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xac),
                Region(3, 8),
                Region(8, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(3, 0), Bits(0x2000)),
                Set32(Member(3, 4), Bits(0x0010_0000)),
                Set32(Member(8, 0), Zero),
                Answer(0x009f_8a80, &[At(3), At(8)]),
                Answer(0x009f_8c70, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_invoke_threat_info_list_2_paths() {
    Diff::new(entry!(
        0x009f_84d0,
        combat_procedures::spectatorpackage_invoke_threat_info_list_2(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0400_0000)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x8000_0010)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000)]),
                Region(0, 0xac),
                Region(3, 8),
                Region(7, 8),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(7, 0), Zero),
                Set32(Member(7, 4), Zero),
                Answer(0x009f_8a80, &[At(3), At(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xac),
                Region(3, 8),
                Region(7, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(3, 0), Bits(0x0200_0000)),
                Set32(Member(3, 4), Bits(4)),
                Set32(Member(7, 0), Zero),
                Answer(0x009f_8a80, &[At(3), At(7)]),
                Answer(0x009f_8c70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xac),
                Region(3, 8),
                Region(7, 8),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(7, 0), Zero),
                Answer(0x009f_8a80, &[At(3), At(7)]),
                Answer(0x009f_8c70, &[Sample(10), Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectator_package_create_threat_array_paths() {
    Diff::new(entry!(
        0x009f_8660,
        combat_procedures::spectator_package_create_threat_array(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x8000_0020)),
                Answer(0x0084_54f0, &[Sample(2)]),
                Answer(0x0084_b5c0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xac),
                Region(5, 4),
                Region(8, 4),
                Set32(Member(0, 0xa8), Bits(2)),
                Set32(Member(5, 0), Zero),
                Set32(Member(8, 0), Bits(0x40)),
                Answer(0x0084_54f0, &[Sample(2)]),
                Answer(0x0084_b5c0, &[Sample(4)]),
                Answer(0x009f_8a80, &[At(5), At(8)]),
                Answer(0x007c_b2e0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_init_load_game_paths() {
    Diff::new(entry!(
        0x009f_8a10,
        combat_procedures::spectatorpackage_init_load_game(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Zero),
                Answer(0x0067_9a90, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(2)),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x009f_8a80, &[Sample(4), Sample(6)]),
                Answer(0x009f_7230, &[Sample(5), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_update_time_stamp_age_paths() {
    Diff::new(entry!(
        0x0098_c060,
        combat_procedures::combatgroup_update_time_stamp_age(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2), At(3), At(4)]),
            Region(10, 4),
            Region(2, 4),
            Region(3, 4),
            Region(4, 4),
            Set32(Global(0x0107_3568), Sample(5)),
            Set32(Global(0x0107_356c), Sample(6)),
            Set32(Global(0x0101_db88), Sample(7)),
            Set32(Global(0x0101_db8c), Sample(8)),
            Answer(0x0043_5e00, &[Sample(9), Sample(13), Sample(15)]),
            Answer(0x0040_3e20, &[At(10)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn set_accumulated_value_paths() {
    Diff::new(entry!(
        0x0099_15e0,
        combat_procedures::set_accumulated_value(f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_1bf0), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_update_f_damage_per_second_paths() {
    Diff::new(entry!(
        0x009a_1010,
        combat_procedures::combatstate_update_f_damage_per_second(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c8),
            Answer(0x0097_ae90, &[Sample(2)]),
            Answer(0x008b_e600, &[Sample(3)]),
            Answer(0x008a_cbe0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_paths() {
    Diff::new(entry!(0x009a_6050, combat_procedures::initialize_globals()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011f_1c00), Sample(5)),
                Answer(0x0045_1010, &[Sample(0)]),
                Answer(0x009a_6080, &[Sample(1)]),
                Answer(0x0056_0d30, &[At(2)]),
                Answer(0x0045_87d0, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_update_offset_paths() {
    Diff::new(entry!(
        0x009a_e0f0,
        combat_procedures::explosion_update_offset(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Set32(Global(0x0103_0020), Sample(2)),
            Set32(Global(0x0101_e580), Sample(4)),
            Set32(Global(0x0101_e6ec), Sample(6)),
            Answer(0x0053_7bb0, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hit_data_clear_data_paths() {
    Diff::new(entry!(
        0x009b_4dc0,
        combat_procedures::hit_data_clear_data(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x64),
            Set32(Global(0x011f_426c), Sample(13)),
            Set32(Global(0x011f_4270), Sample(15)),
            Set32(Global(0x011f_4274), Sample(17)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hit_data_copy_paths() {
    Diff::new(entry!(
        0x009b_4ec0,
        combat_procedures::hit_data_copy(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x60), Region(0, 0x60)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackranged_update_timestamp_set_paths() {
    Diff::new(entry!(
        0x009d_1b90,
        combat_procedures::combatprocedureattackranged_update_timestamp_set(u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa8),
            Set32(Global(0x0109_0e90), Sample(1)),
            Answer(0x0043_5de0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn save_game_2_paths() {
    Diff::new(entry!(
        0x009d_3800,
        combat_procedures::save_game_2(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Answer(0x0099_6ed0, &[Sample(2)]),
            Answer(0x0058_6150, &[Sample(4)]),
            Answer(0x0097_fb60, &[Sample(5)]),
            Answer(
                0x0086_5e50,
                &[Sample(7), Sample(8), Sample(9), Sample(10), Sample(11)],
            ),
            Answer(
                0x009a_5eb0,
                &[
                    Sample(12),
                    Sample(13),
                    Sample(14),
                    Sample(15),
                    Sample(16),
                    Sample(17),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x009e_b420, combat_procedures::construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Global(0x0109_2b60), Sample(13)),
                Answer(0x0096_a2d0, &[Sample(1)]),
                Answer(0x0043_00a0, &[Sample(2)]),
                Answer(0x0043_5de0, &[Sample(14)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn search_package_search_package_paths() {
    Diff::new(entry!(0x009f_66b0, combat_procedures::search_package_search_package(Ptr, f32, f32, f32, u32, u32) -> Ptr)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0xa5), Answer(0x0067_07c0, &[Sample(6)]), Answer(0x006e_4080, &[Sample(8)]), Answer(0x006d_ae60, &[Sample(9)])]], true).run().assert_same();
}

#[test]
fn spectator_threat_info_construct_paths() {
    Diff::new(entry!(0x009f_8e80, combat_procedures::spectator_threat_info_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2e),
                Set32(Global(0x011f_426c), Sample(6)),
                Set32(Global(0x011f_4270), Sample(8)),
                Set32(Global(0x011f_4274), Sample(10)),
                Answer(0x0063_3c90, &[Sample(17)]),
                Answer(0x0066_b0d0, &[Sample(18)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn trespass_package_construct_paths() {
    Diff::new(entry!(0x009f_91b0, combat_procedures::trespass_package_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Answer(0x0067_07c0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}
