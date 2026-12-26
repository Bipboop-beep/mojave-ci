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
    Before(u32, u32),
}
use Location::*;
impl Location {
    fn addr(self) -> u32 {
        match self {
            Global(a) => a,
            Member(index, offset) => base(index) + offset,
            Before(index, bytes) => base(index) - bytes,
        }
    }
}
#[derive(Clone, Copy)]
enum Setup {
    Arguments(&'static [Value]),
    Region(u32, u32),
    Prefix(u32, u32),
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
            Region(index, bytes) | Prefix(index, bytes) => {
                let extent = bytes.next_multiple_of(WORD);
                let object = match step {
                    Prefix(..) => base(index) - extent,
                    _ => base(index),
                };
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
            Region(..) | Prefix(..) => {}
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

use engine_typed::ai::{process_actions, AI};

#[test]
fn playercharacter_get_permanent_actor_value_paths() {
    Diff::new(
        entry!(0x005f_73f0, process_actions::playercharacter_get_permanent_actor_value(Ptr, u32) -> i32),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0x20, &[Sample(2)]),
            Answer(0x0040_6ce0, &[Sample(3)]),
            Answer(0x00ec_62c0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn mobile_object_tasklet_data_process_paths() {
    Diff::new(entry!(
        0x008c_8130,
        process_actions::mobile_object_tasklet_data_process(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Answer(0x008c_8190, &[Sample(1)]),
                SlotAt(Member(0, 0x1c), 128, 0x10, &[Bits(1), Zero]),
                Answer(0x008c_81c0, &[Bits(1)]),
                Answer(0x006e_a330, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Answer(0x008c_8190, &[Sample(1)]),
                SlotAt(Member(0, 0x1c), 128, 0x10, &[Bits(1)]),
                Answer(0x008c_81c0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn aitaskmanager_get_ui_count_paths() {
    Diff::new(
        entry!(0x008c_81c0, process_actions::aitaskmanager_get_ui_count(Ptr, Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 8),
                Region(0, 0x34),
                Set32(Member(1, 0), Zero),
                Slot(0, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(0, 4),
                Set32(Member(1, 0), Bits(1)),
                Slot(0, 0x14, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 4),
                Set32(Member(1, 0), Bits(2)),
                Slot(0, 0x18, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2)]),
                Region(1, 4),
                Set32(Member(1, 0), Bits(0x8000_0002)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mobile_object_tasklet_data_run_to_completion_paths() {
    Diff::new(entry!(
        0x008c_8240,
        process_actions::mobile_object_tasklet_data_run_to_completion(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Answer(0x008c_8190, &[Sample(3)]),
                SlotAt(Member(0, 0x1c), 128, 0xc, &[Bits(1), Zero]),
                Answer(0x008c_81c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Answer(0x008c_8190, &[Sample(3)]),
                SlotAt(Member(0, 0x1c), 128, 0xc, &[Bits(1)]),
                Answer(0x008c_81c0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_queue_push_paths() {
    Diff::new(entry!(
        0x008c_a010,
        process_actions::ai_task_queue_push(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x20),
            SlotAt(Member(0, 0x1c), 128, 4, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_queue_push_end_paths() {
    Diff::new(entry!(
        0x008c_a040,
        process_actions::ai_task_queue_push_end(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            Answer(0x008c_8190, &[Sample(1)]),
            SlotAt(Member(0, 0x1c), 128, 4, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_argument_paths() {
    Diff::new(entry!(0x008d_4eb0, process_actions::query_argument(u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Set32(Global(0x0103_1148), Sample(3)),
                    Set32(Global(0x0103_114c), Sample(4)),
                    Slot(0, 0x358, &[Zero]),
                    SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(2)]),
                    Answer(0x008d_4f70, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x358, &[Bits(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_argument_2_paths() {
    Diff::new(entry!(0x008d_4f10, process_actions::query_argument_2(u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Set32(Global(0x0103_1148), Sample(3)),
                    Set32(Global(0x0103_114c), Sample(4)),
                    Slot(0, 0x358, &[Zero]),
                    SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(2)]),
                    Answer(0x008d_4f70, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x358, &[Bits(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_get_anim_group_paths() {
    Diff::new(entry!(0x008d_4f70, process_actions::query_get_anim_group(u32, u32) -> f64))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Global(0x0101_e340), Sample(3)),
                    Slot(0, 0x1e4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x6c),
                    Region(4, 4),
                    Set32(Member(0, 0x68), At(4)),
                    Slot(0, 0x1e4, &[Bits(0x8000_0000), Sample(7)]),
                    Slot(4, 0x148, &[Sample(5)]),
                    Answer(0x0089_7910, &[Sample(6)]),
                    Answer(0x0049_4300, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn character_progression_reward_experience_paths() {
    Diff::new(entry!(
        0x008d_5100,
        process_actions::character_progression_reward_experience(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(4, 0), Bits(1)),
                Answer(0x0087_f9f0, &[Bits(0x2000)]),
                Answer(0x0043_d4d0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 4),
                Region(2, 0xa8),
                Region(12, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(4, 0), Bits(0x4000_0001)),
                Answer(0x0087_f9f0, &[Bits(0x2000)]),
                Answer(0x0043_d4d0, &[At(4), At(12)]),
                Answer(0x005e_58f0, &[Sample(6)]),
                Answer(0x0045_3a70, &[Sample(7)]),
                Answer(0x00ad_7fa0, &[Sample(8)]),
                Answer(0x004e_4430, &[Sample(9)]),
                Answer(0x00ec_62c0, &[Bits(0x8040_0000)]),
                SlotAt(Member(2, 0xa4), 128, 8, &[Bits(0x8000_0001)]),
                Answer(0x0064_8b50, &[Zero]),
                Slot(2, 0x3a8, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 4),
                Region(2, 0xa8),
                Region(12, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(4, 0), Bits(0x4000_0001)),
                Answer(0x0087_f9f0, &[Bits(0x2000)]),
                Answer(0x0043_d4d0, &[At(4), At(12)]),
                Answer(0x005e_58f0, &[Sample(6)]),
                Answer(0x0045_3a70, &[Sample(7)]),
                Answer(0x00ad_7fa0, &[Sample(8)]),
                Answer(0x004e_4430, &[Sample(9)]),
                Answer(0x00ec_62c0, &[Bits(0x8040_0000)]),
                SlotAt(Member(2, 0xa4), 128, 8, &[Bits(1)]),
                Answer(0x0064_8b50, &[Zero]),
                Slot(2, 0x3a8, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn test_get_level_paths() {
    Diff::new(entry!(0x008d_55e0, process_actions::test_get_level(u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(4, 4),
                    Set32(Global(0x011d_ea3c), Zero),
                    Set32(Member(4, 0), Bits(0x8000_0001)),
                    Answer(0x0087_f9f0, &[Zero]),
                    Answer(0x0043_d4d0, &[At(4)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(4, 4),
                    Region(2, 0xa8),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(4, 0), Bits(1)),
                    Answer(0x0087_f9f0, &[Zero]),
                    Answer(0x0043_d4d0, &[At(4)]),
                    Answer(0x0064_8b50, &[Bits(1)]),
                    SlotAt(Member(2, 0xa4), 128, 8, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(4, 4),
                    Region(2, 0xa8),
                    Region(0, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(4, 0), Bits(1)),
                    Answer(0x0087_f9f0, &[Zero]),
                    Answer(0x0043_d4d0, &[At(4)]),
                    Answer(0x0064_8b50, &[Bits(1)]),
                    SlotAt(Member(2, 0xa4), 128, 8, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_process_searchfor_target_paths() {
    Diff::new(entry!(
        0x008d_d980,
        process_actions::high_process_process_searchfor_target(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0041_ca90, &[Zero]),
                Slot(0, 0x8c, &[Sample(6)]),
                Answer(0x008a_5e40, &[Sample(7)]),
                Answer(0x0084_d030, &[Sample(8)]),
                Slot(0, 0x350, &[Sample(10)]),
                Answer(0x008b_3bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Bits(1), Sample(4)]),
                Answer(0x0041_ca90, &[Bits(0x1e)]),
                Slot(0, 0x8c, &[Sample(6)]),
                Answer(0x008a_5e40, &[Sample(7)]),
                Answer(0x0084_d030, &[Sample(8)]),
                Slot(0, 0x350, &[Sample(10)]),
                Answer(0x008b_3bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e4),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0041_ca90, &[Zero]),
                Answer(0x008a_5e40, &[Sample(7)]),
                Answer(0x0084_d030, &[Sample(8)]),
                Slot(0, 0x350, &[Sample(10)]),
                Answer(0x008b_3bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e4),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0041_ca90, &[Zero]),
                Answer(0x008a_5e40, &[Sample(7)]),
                Answer(0x0084_d030, &[Sample(8)]),
                Slot(0, 0x350, &[Sample(10)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
                Slot(0, 0x118, &[Sample(12)]),
                Answer(0x009f_6900, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Answer(0x008b_3690, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e4),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0041_ca90, &[Zero]),
                Answer(0x008a_5e40, &[Sample(7)]),
                Answer(0x0084_d030, &[Sample(8)]),
                Slot(0, 0x350, &[Sample(10)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
                Slot(0, 0x118, &[Sample(12)]),
                Answer(0x009f_6900, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Answer(0x008b_3690, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_process_surface_paths() {
    Diff::new(entry!(
        0x008d_f060,
        process_actions::high_process_process_surface(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x0087_f660, &[Bits(1)]),
                Slot(0, 0x214, &[Sample(3)]),
                Answer(0x008b_3ab0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(1)]),
                Answer(0x0087_f660, &[Zero]),
                Answer(0x008b_3bb0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 4),
                Region(7, 0xc),
                Set32(Global(0x0101_81e8), Sample(6)),
                Answer(0x0087_f660, &[Zero]),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Slot(1, 0x1f4, &[At(7)]),
                Answer(0x0057_b0a0, &[Sample(11)]),
                Answer(0x006e_2420, &[Sample(12)]),
                Answer(0x0057_5d70, &[Sample(13)]),
                Answer(0x008d_6f30, &[Sample(14)]),
                Answer(0x008b_3880, &[Sample(15)]),
                Answer(0x006e_2960, &[Sample(16)]),
                Answer(0x008d_f1c0, &[Sample(17)]),
                Answer(0x008b_3630, &[Sample(18)]),
                Answer(0x006e_2620, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_can_set_default_head_track_target_paths() {
    Diff::new(
        entry!(0x0090_1400, process_actions::high_process_can_set_default_head_track_target(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x416),
            Set8(Member(0, 0x415), Zero),
            Set8(Member(0, 0x414), Zero),
            Set8(Member(0, 0x413), Bits(1)),
        ], &[
            Arguments(&[At(0)]),
            Region(0, 0x416),
            Set32(Member(0, 0x410), Zero),
            Set8(Member(0, 0x414), Zero),
            Set8(Member(0, 0x415), Zero),
            Slot(0, 0x264, &[Bits(0xbf80_0000)]),
            Set32(Global(0x0101_2060), Zero),
            Set32(Global(0x0101_2064), Zero),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_get_current_head_track_type_string_paths() {
    Diff::new(
        entry!(0x0090_16a0, process_actions::high_process_get_current_head_track_type_string(Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x67c, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x67c, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x67c, &[Bits(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x67c, &[Bits(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x67c, &[Bits(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x67c, &[Bits(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_get_target_for_package_paths() {
    Diff::new(entry!(
        0x0091_ab30,
        process_actions::middle_high_process_get_target_for_package(Ptr, u32, u32) -> u32
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(1)]),
                Answer(0x0067_8ec0, &[Bits(1)]),
                Answer(0x0067_80e0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(1)]),
                Answer(0x0067_8ec0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xd)]),
                Answer(0x008d_0430, &[Zero]),
                Answer(0x009f_2d40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(4)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xd)]),
                Answer(0x009f_2d40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xd)]),
                Answer(0x008d_0430, &[Bits(1)]),
                Answer(0x009f_3390, &[Sample(8)]),
                Answer(0x009f_2d40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xd)]),
                Answer(0x008d_0430, &[Bits(1)]),
                Answer(0x009f_3390, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 4),
                Region(2, 0x34),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xf)]),
                Answer(0x0068_0020, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000), At(2)]),
                Region(0, 4),
                Region(2, 0x34),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xf)]),
                Answer(0x0068_0020, &[Bits(0x2000)]),
            ],
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 4),
                Region(2, 0x34),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0xf)]),
                Answer(0x0068_0020, &[Bits(0x0200_0000)]),
                Answer(0x0091_ae00, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x3432_0000)]),
                Region(0, 4),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0x1c)]),
                Answer(0x008d_80e0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 4),
                Region(2, 0x34),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(0x8000_001c)]),
                Answer(0x0091_ae00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 4),
                Region(2, 0x34),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Zero]),
                Answer(0x0091_ae00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(2)]),
                Answer(0x0067_8ec0, &[Bits(1)]),
                Answer(0x0067_80e0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Slot(0, 0x22c, &[Zero]),
                Answer(0x0041_ca90, &[Bits(7)]),
                Answer(0x0067_8ec0, &[Bits(1)]),
                Answer(0x0067_80e0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_combat_one_hour_paths() {
    Diff::new(entry!(0x0091_dd30, process_actions::middle_high_process_process_combat_one_hour(Ptr, u32, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),Zero), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8000_0000)]), Slot(0,0x8c, &[Sample(9)]), Answer(0x00ec_43fb, &[Bits(0x8000)]), Slot(1,0x434, &[Sample(12)]), Answer(0x0088_1680, &[Sample(13)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Bits(0x800)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8000_0000)]), Answer(0x00ec_43fb, &[Bits(0x8000)]), Slot(1,0x434, &[Sample(12)]), Answer(0x0088_1680, &[Sample(13)])], &[Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Zero), Set32(Global(0x0108_4838),Sample(27)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8000_0000)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Answer(0x0091_d3c0, &[Sample(28)]), Slot(10,0x22c, &[Bits(1)])], &[Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0108_4838),Sample(27)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8000_0000)]), Answer(0x00ec_43fb, &[Zero]), Answer(0x0091_d3c0, &[Sample(28)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8000_0000)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Bits(0x10)]), Slot(10,0x22c, &[Bits(1)])], &[Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Zero]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(10,0x22c, &[Bits(1)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(2)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Zero, Zero]), Slot(1,0x438, &[Sample(19), Sample(23)]), Slot(10,0x22c, &[Bits(1), Bits(1), Bits(1)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(1)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Zero]), Slot(1,0x438, &[Sample(19)]), Slot(10,0x22c, &[Bits(1), Bits(1)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8001_0001)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Zero, Zero, Bits(1)]), Slot(1,0x438, &[Sample(19), Sample(23)]), Slot(10,0x22c, &[Bits(1), Bits(1), Bits(1)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),Bits(0x0004_0000)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8001_0001)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Zero, Zero, Bits(1)]), Slot(1,0x438, &[Sample(19), Sample(23)]), Slot(10,0x22c, &[Zero, Bits(1), Bits(1)]), Slot(10,0x438, &[Sample(21)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(3,4), Region(0,0x44), Region(8,0xc), Region(10,0x6c), Region(1,4), Region(17,4), Set32(Global(0x0101_db80),Sample(5)), Set32(Global(0x0101_db84),Sample(6)), Set32(Member(0,0x40),At(8)), Set32(Member(8,8),Zero), Set32(Global(0x0104_84f0),Bits(0x03a0_c901)), Set32(Global(0x0104_84f4),Bits(0x23a0_1001)), Set32(Member(10,0x68),At(17)), Answer(0x0040_3e20, &[At(3)]), Answer(0x00ec_62c0, &[Bits(0x8001_0001)]), Answer(0x00ec_43fb, &[At(10)]), Answer(0x0057_23b0, &[Bits(0xdfc2_880c)]), Slot(1,0x22c, &[Zero, Zero, Bits(1)]), Slot(1,0x438, &[Sample(19), Sample(23)]), Slot(10,0x22c, &[Zero, Bits(1), Zero]), Slot(10,0x438, &[Sample(21)]), Slot(17,0x28, &[Sample(30)])]], true).run().assert_same();
}

#[test]
fn middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep_paths() {
    Diff::new(entry!(
        0x0092_1350,
        process_actions::middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep(
            Ptr, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0088_43a0, &[Bits(2)]),
                Answer(0x0056_8650, &[Sample(3)]),
                Answer(0x008b_b5c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Answer(0x0088_43a0, &[Zero]),
                Answer(0x0056_8650, &[Sample(5)]),
                Slot(1, 0x2c4, &[Sample(6)]),
                Slot(0, 0x614, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_global_object_paths() {
    Diff::new(entry!(
        0x0093_ab80,
        process_actions::playercharacter_invoke_global_object(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(0x3fa7_e304)]),
                Answer(0x0095_26b0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x3fa7_e304)]),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0095_26b0, &[Zero]),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x3fa7_e304)]),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Global(0x0101_2060), Bits(0x8000_f840)),
                Set32(Global(0x0101_2064), Bits(0x5606_e020)),
                Answer(0x0095_26b0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3fa7_e304)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Global(0x0101_2060), Bits(0x8000_f840)),
                Set32(Global(0x0101_2064), Bits(0xd606_e020)),
                Answer(0x0095_26b0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Slot(0, 0x3ac, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_value_owner_update_actor_value_owner_base_paths() {
    Diff::new(entry!(
        0x0093_abe0,
        process_actions::actor_value_owner_update_actor_value_owner_base(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(2, 4),
            Region(0, 0xa8),
            Region(1, 4),
            Answer(0x008a_0c20, &[Sample(3)]),
            SlotAt(Member(0, 0xa4), 128, 8, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_query_ftol_paths() {
    Diff::new(entry!(0x0093_ad30, process_actions::playercharacter_query_ftol(Ptr, u32) -> i32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x20, &[Sample(2)]),
                Answer(0x0040_6ce0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn player_character_get_permanent_actor_float_value_paths() {
    Diff::new(entry!(0x0093_ad60, process_actions::player_character_get_permanent_actor_float_value(Ptr, u32) -> f32)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Prefix(0,0xa4), Set32(Global(0x011d_ea3c),Bits(1)), Answer(0x0047_f060, &[Bits(1)]), Answer(0x0064_3c90, &[Sample(4)]), SlotAt(Before(0,0xa4),128,0x48c, &[Sample(5)]), Slot(0,0x18, &[Sample(6)]), Answer(0x0066_f190, &[Sample(9)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Prefix(0,0xa4), Answer(0x0047_f060, &[Zero]), Slot(0,4, &[Sample(7)]), Slot(0,0x18, &[Sample(8)]), Answer(0x0066_f190, &[Sample(9)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Prefix(0,0xa4), Set32(Global(0x011d_ea3c),Zero), Answer(0x0047_f060, &[Bits(0x80)]), Answer(0x0064_3c90, &[Sample(4)]), SlotAt(Before(0,0xa4),128,0x48c, &[Sample(5)]), Slot(0,0x18, &[Sample(6)]), Answer(0x0066_f190, &[Sample(9)])]], true).run().assert_same();
}

#[test]
fn playercharacter_invoke_argument_paths() {
    Diff::new(entry!(
        0x0093_ae80,
        process_actions::playercharacter_invoke_argument(Ptr, u32, i32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 4),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(8)]),
                Answer(0x0070_4e10, &[Sample(9)]),
                Slot(0, 0x4b8, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(11)]),
                Answer(0x0066_ee50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 0xa8),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Bits(0x80)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(7)]),
                Answer(0x0094_c4f0, &[Sample(8)]),
                Answer(0x0070_4e10, &[Sample(9)]),
                Slot(0, 0x4b8, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(11)]),
                Answer(0x0066_ee50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0010), Sample(2), Zero]),
                Region(0, 0xa8),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Bits(0x80)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(7)]),
                Answer(0x0094_c4f0, &[Sample(8)]),
                Answer(0x0070_4e10, &[Sample(9)]),
                Answer(0x0088_08f0, &[Sample(11)]),
                Answer(0x0066_ee50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(1)]),
                Region(0, 0xa8),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Bits(0x80)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(7)]),
                Answer(0x0094_c4f0, &[Sample(8)]),
                Answer(0x0070_4e10, &[Sample(9)]),
                Slot(0, 0x4b8, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(11)]),
                Answer(0x0066_ee50, &[Sample(12)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x8000_0010), Sample(2), Bits(1)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(8)]),
                Answer(0x0070_4e10, &[Sample(9)]),
                Answer(0x0088_08f0, &[Sample(11)]),
                Answer(0x0066_ee50, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_argument_2_paths() {
    Diff::new(entry!(
        0x0093_afb0,
        process_actions::playercharacter_invoke_argument_2(Ptr, u32, f32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0040_6d70, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Zero]),
                Region(0, 0xa8),
                Set32(Global(0x0101_2060), Bits(0x8001_0000)),
                Set32(Global(0x0101_2064), Bits(0xd3e0_0002)),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0x5f84_2012)]),
                Answer(0x0066_ee10, &[Bits(0x20)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(9)]),
                Answer(0x0094_c4f0, &[Sample(10)]),
                Answer(0x0070_4e10, &[Sample(11)]),
                Answer(0x0088_08f0, &[Sample(13)]),
                Answer(0x0066_ee50, &[Sample(14)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x10), Sample(2), Zero]),
                Set32(Global(0x0101_2060), Bits(0x0001_0000)),
                Set32(Global(0x0101_2064), Bits(0xd360_0000)),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0x8000_0008)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(10)]),
                Answer(0x0070_4e10, &[Sample(11)]),
                Answer(0x0088_08f0, &[Sample(13)]),
                Answer(0x0066_ee50, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 4),
                Set32(Global(0x0101_2060), Bits(0x0001_0000)),
                Set32(Global(0x0101_2064), Bits(0x9360_0000)),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0x8000_0008)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(10)]),
                Answer(0x0070_4e10, &[Sample(11)]),
                Slot(0, 0x4b8, &[Sample(12)]),
                Answer(0x0088_08f0, &[Sample(13)]),
                Answer(0x0066_ee50, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(2)]),
                Region(0, 4),
                Set32(Global(0x0101_2060), Bits(0x0001_0000)),
                Set32(Global(0x0101_2064), Bits(0x9360_0000)),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0x8000_0008)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(10)]),
                Answer(0x0070_4e10, &[Sample(11)]),
                Slot(0, 0x4b8, &[Sample(12)]),
                Answer(0x0088_08f0, &[Sample(13)]),
                Answer(0x0066_ee50, &[Sample(14)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x10), Sample(2), Bits(0x0040_0000)]),
                Set32(Global(0x0101_2060), Bits(0x0001_0000)),
                Set32(Global(0x0101_2064), Bits(0x9360_0000)),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(8)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(10)]),
                Answer(0x0070_4e10, &[Sample(11)]),
                Answer(0x0088_08f0, &[Sample(13)]),
                Answer(0x0066_ee50, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_argument_3_paths() {
    Diff::new(entry!(
        0x0093_b0f0,
        process_actions::playercharacter_invoke_argument_3(Ptr, u32, i32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0095_2730, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 0xa8),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Bits(1)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(8)]),
                Answer(0x0094_c4f0, &[Sample(9)]),
                Answer(0x0070_4e10, &[Sample(10)]),
                Slot(0, 0x4b8, &[Sample(11)]),
                Answer(0x0088_08f0, &[Sample(12)]),
                Answer(0x0066_ee50, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 4),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(9)]),
                Answer(0x0070_4e10, &[Sample(10)]),
                Slot(0, 0x4b8, &[Sample(11)]),
                Answer(0x0088_08f0, &[Sample(12)]),
                Answer(0x0066_ee50, &[Sample(13)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0010), Sample(2), Zero]),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(9)]),
                Answer(0x0070_4e10, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(12)]),
                Answer(0x0066_ee50, &[Sample(13)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0010), Sample(2), Bits(1)]),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(9)]),
                Answer(0x0070_4e10, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(12)]),
                Answer(0x0066_ee50, &[Sample(13)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x8000_0010), Sample(2), Bits(1)]),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0850, &[Bits(0x8000_0000)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(9)]),
                Answer(0x0070_4e10, &[Sample(10)]),
                Answer(0x0088_08f0, &[Sample(12)]),
                Answer(0x0066_ee50, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_argument_4_paths() {
    Diff::new(entry!(
        0x0093_b240,
        process_actions::playercharacter_invoke_argument_4(Ptr, u32, f32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0095_2730, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2), Zero]),
                Set32(Global(0x0101_2060), Bits(0x4063_0000)),
                Set32(Global(0x0101_2064), Bits(0x800a_0084)),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0xbf80_0002)]),
                Answer(0x0066_ee10, &[Zero]),
                Answer(0x0094_c4f0, &[Sample(11)]),
                Answer(0x0070_4e10, &[Sample(12)]),
                Answer(0x0088_08f0, &[Sample(14)]),
                Answer(0x0066_ee50, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Zero]),
                Region(0, 0xa8),
                Set32(Global(0x0101_2060), Bits(0x4063_0000)),
                Set32(Global(0x0101_2064), Bits(0x800a_0084)),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0xbf80_0002)]),
                Answer(0x0066_ee10, &[Bits(8)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(10)]),
                Answer(0x0094_c4f0, &[Sample(11)]),
                Answer(0x0070_4e10, &[Sample(12)]),
                Answer(0x0088_08f0, &[Sample(14)]),
                Answer(0x0066_ee50, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero]),
                Region(0, 0xa8),
                Set32(Global(0x0101_2060), Bits(0x4063_0000)),
                Set32(Global(0x0101_2064), Bits(0x800a_0084)),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0xbf80_0002)]),
                Answer(0x0066_ee10, &[Bits(8)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(10)]),
                Answer(0x0094_c4f0, &[Sample(11)]),
                Answer(0x0070_4e10, &[Sample(12)]),
                Slot(0, 0x4b8, &[Sample(13)]),
                Answer(0x0088_08f0, &[Sample(14)]),
                Answer(0x0066_ee50, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x4000)]),
                Region(0, 0xa8),
                Set32(Global(0x0101_2060), Bits(0x4063_0000)),
                Set32(Global(0x0101_2064), Bits(0x800a_0084)),
                Answer(0x0095_2730, &[Bits(0x80)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0088_0890, &[Bits(0xbf80_0002)]),
                Answer(0x0066_ee10, &[Bits(8)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Sample(10)]),
                Answer(0x0094_c4f0, &[Sample(11)]),
                Answer(0x0070_4e10, &[Sample(12)]),
                Slot(0, 0x4b8, &[Sample(13)]),
                Answer(0x0088_08f0, &[Sample(14)]),
                Answer(0x0066_ee50, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_set_slow_mo_camera_paths() {
    Diff::new(entry!(
        0x0093_e530,
        process_actions::player_character_set_slow_mo_camera(Ptr, u32, f32, bool, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0200_0000), Sample(2), Bits(4), Sample(4)]),
                Region(0, 0x7c4),
                Set32(Member(0, 0x7c0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0200_0000), Sample(2), Bits(4), Sample(4)]),
                Region(0, 0x7c4),
                Region(7, 0x10),
                Set32(Member(0, 0x7c0), Bits(0x8000_0000)),
                Set32(Member(7, 0xc), Bits(0x0016_1e98)),
                Answer(0x008d_6f30, &[Bits(0x10), At(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0200_0000), Sample(2), Bits(4), Sample(4)]),
                Region(0, 0x7c4),
                Set32(Member(0, 0x7c0), Bits(0x8000_0000)),
                Set32(Global(0x011f_2258), Bits(0x0040_0000)),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(16)]),
                Answer(0x00ad_8830, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0200_0000), Sample(2), Bits(4), Sample(4)]),
                Region(0, 0x7c4),
                Region(7, 0x10),
                Set32(Member(0, 0x7c0), Bits(0x8000_0000)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Bits(0x0040_0000)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(16)]),
                Answer(0x00ad_8830, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Bits(4), Sample(4)]),
                Region(0, 0x7c4),
                Region(7, 0x10),
                Set32(Member(0, 0x7c0), Bits(0x8000_0000)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(16)]),
                Answer(0x00ad_8830, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(4), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Set32(Member(0, 0x7c0), Bits(0x8000_0000)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x0008_0094)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(22)]),
                Answer(0x00ad_8830, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Zero, Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(2)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x0008_0094)),
                Set8(Member(0, 0x649), Bits(0x40)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set8(Global(0x011f_21d1), Sample(28)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x009c_a2c0, &[Sample(29)]),
                Answer(0x008b_bc10, &[Bits(0x20)]),
                Answer(0x0070_9c40, &[Sample(31)]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Zero]),
                Answer(0x0093_e750, &[Sample(35)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x80), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(20, 4),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(2)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x8008_0094)),
                Set8(Member(0, 0x649), Bits(0x40)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set8(Global(0x011f_21d1), Sample(28)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(20)]),
                Answer(0x009c_a2c0, &[Sample(29)]),
                Answer(0x008b_bc10, &[Bits(0x20)]),
                Answer(0x0070_9c40, &[Sample(31)]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Zero]),
                Answer(0x0093_e750, &[Sample(35)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x80), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(20, 4),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(0x8000_0002)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x8008_0094)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Global(0x0102_90c0), Sample(32)),
                Set32(Global(0x0102_90c4), Sample(33)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(20)]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Zero]),
                Answer(0x0093_e750, &[Sample(35)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x80), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(20, 4),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(2)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x8008_0094)),
                Set8(Member(0, 0x649), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set8(Global(0x011f_21d1), Sample(28)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(20)]),
                Answer(0x004e_af60, &[Sample(27)]),
                Answer(0x009c_a2c0, &[Sample(29)]),
                Answer(0x008b_bc10, &[Bits(0x20)]),
                Answer(0x0070_9c40, &[Sample(31)]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Zero]),
                Answer(0x0093_e750, &[Sample(35)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x80), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(20, 4),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(2)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x8008_0094)),
                Set8(Member(0, 0x649), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set8(Global(0x011f_21d1), Sample(28)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(20)]),
                Answer(0x004e_af60, &[Sample(27)]),
                Answer(0x009c_a2c0, &[Sample(29)]),
                Answer(0x008b_bc10, &[Zero]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Zero]),
                Answer(0x0093_e750, &[Sample(35)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2), Bits(0x80), Sample(4)]),
                Region(0, 0xe20),
                Region(7, 0x10),
                Region(20, 4),
                Region(26, 0xa8),
                Set32(Member(0, 0x7c0), Bits(2)),
                Set32(Member(7, 0xc), Bits(0x001e_1e98)),
                Set32(Global(0x011f_2258), Zero),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x08e0_0001)),
                Set32(Member(0, 0xe1c), Bits(0x8008_0094)),
                Set8(Member(0, 0x649), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set8(Global(0x011f_21d1), Sample(28)),
                Answer(0x008d_6f30, &[Bits(0x0008_0000), At(7)]),
                Answer(0x0041_a250, &[Sample(9)]),
                Answer(0x0045_3a70, &[Sample(10)]),
                Answer(0x00ad_7550, &[Sample(11)]),
                Answer(0x0041_8900, &[Sample(12)]),
                Answer(0x0048_3710, &[Sample(13), Sample(36)]),
                Answer(0x00ad_8830, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(20)]),
                Answer(0x004e_af60, &[Sample(27)]),
                Answer(0x009c_a2c0, &[Sample(29)]),
                Answer(0x008b_bc10, &[Zero]),
                SlotAt(Member(26, 0xa4), 128, 8, &[Bits(0x800)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_target_get_magic_target_paths() {
    Diff::new(
        entry!(0x0095_2730, process_actions::magic_target_get_magic_target(Ptr, i32, f32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x98),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x98),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0xc038_0024)]),
                Region(0, 0x98),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x0010_8001)),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Bits(0xdf98_0000)]),
                Region(0, 0x98),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x8523_0000)),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x22), Bits(0x3fb8_0000)]),
                Region(0, 0x98),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x7f60_0008)),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0xbfb8_0000)]),
                Region(0, 0x98),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0xe728_0000)),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_call_member_form_get_type_paths() {
    Diff::new(entry!(
        0x0095_ea30,
        process_actions::playercharacter_call_member_form_get_type(Ptr, Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0040_1170, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Answer(0x0040_1170, &[Bits(0x18)]),
                Answer(0x00ec_43fb, &[At(4)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0040_1170, &[Bits(0x18)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(4, 8),
                Region(0, 0x8c),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Answer(0x0040_1170, &[Bits(0x18)]),
                Answer(0x00ec_43fb, &[At(4)]),
                SlotAt(Member(0, 0x88), 128, 0x14, &[Sample(6)]),
                Answer(0x0082_4110, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_player_get_root_node_paths() {
    Diff::new(entry!(
        0x0096_1c40,
        process_actions::playercharacter_invoke_player_get_root_node(Ptr, u8, f32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(0x10), Bits(0x7fa6_100c)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x95f0_0000)),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0070_5990, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Zero, Bits(0x7fa6_100c)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x95f0_0000)),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0070_5990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x0026_100c)]),
                Region(0, 0x6c),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x55f0_8000)),
                Set32(Member(0, 0x68), Zero),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0070_5990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x0026_100c)]),
                Region(0, 0x6c),
                Region(5, 4),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x55f0_8000)),
                Set32(Member(0, 0x68), At(5)),
                Slot(5, 0x5b4, &[Zero]),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0070_5990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0xff80_0000)]),
                Region(0, 0x6c),
                Region(5, 4),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x0431_0001)),
                Set32(Member(0, 0x68), At(5)),
                Slot(5, 0x5b4, &[Bits(0x7f16_700e)]),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Bits(0x0010_0000)]),
                Answer(0x0042_2750, &[Sample(12)]),
                Answer(0x0070_5990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x8044_3009)]),
                Region(0, 0x6c),
                Region(5, 4),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x0008_0001)),
                Set32(Member(0, 0x68), At(5)),
                Slot(5, 0x5b4, &[Bits(0x4000_0001)]),
                Answer(0x0095_0bb0, &[Sample(7), Sample(9)]),
                Answer(0x00b6_8770, &[Sample(8), Sample(10)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0070_5990, &[Bits(1)]),
                Answer(0x007f_a8d0, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_function_paths() {
    Diff::new(entry!(0x0096_1e30, process_actions::playercharacter_update_function(Ptr, u8) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x7f4),
                    Region(8, 0xc),
                    Region(17, 0xc),
                    Set32(Global(0x011d_ea0c), Sample(2)),
                    Answer(0x005b_b4d0, &[Zero]),
                    Answer(0x0096_1f70, &[Sample(4)]),
                    Answer(0x0096_1f50, &[Sample(5)]),
                    Answer(0x0070_5950, &[Sample(6)]),
                    Answer(0x0096_1f30, &[Sample(7)]),
                    Slot(0, 0x1f4, &[At(8)]),
                    Answer(0x0056_7400, &[Sample(15)]),
                    Answer(0x0043_0830, &[At(17)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Set32(Global(0x011d_ea0c), Sample(2)),
                    Answer(0x005b_b4d0, &[Bits(0x80)]),
                    Answer(0x0096_1f70, &[Sample(4)]),
                    Answer(0x0096_1f50, &[Sample(5)]),
                    Answer(0x0070_5950, &[Sample(6)]),
                    Answer(0x0096_1f30, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_matrix3_update_in_order_paths() {
    Diff::new(entry!(
        0x0097_9140,
        process_actions::ni_matrix3_update_in_order(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x1d0, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0087_4480, &[Zero]),
                Answer(0x0097_9260, &[Zero]),
                Answer(0x0097_9a70, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 4),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0087_4480, &[Bits(0x8000_0000), At(3)]),
                Slot(3, 0x20c, &[Zero]),
                Answer(0x0097_9260, &[Zero]),
                Answer(0x0097_9a70, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Region(3, 4),
                Region(1, 4),
                Region(11, 0x24),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Slot(0, 0x1d0, &[At(1), Sample(9)]),
                Answer(0x0087_4480, &[Bits(0x8000_0000), At(3)]),
                Slot(3, 0x20c, &[Bits(0x8000_0000)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Slot(1, 0xb8, &[Sample(6)]),
                Answer(0x0046_1130, &[Sample(7), Sample(10)]),
                Answer(0x004b_45b0, &[Sample(8)]),
                Answer(0x0043_f8d0, &[At(11)]),
                Answer(0x0097_9260, &[Zero]),
                Answer(0x0097_9a70, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 4),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x002e_1800)),
                Slot(0, 0x1d0, &[Bits(0xb431_0000)]),
                Answer(0x0087_4480, &[Bits(0x8000_0000), At(3)]),
                Slot(3, 0x20c, &[Zero]),
                Answer(0x0097_9260, &[Bits(0x8000_0012)]),
                Answer(0x0097_9a70, &[Sample(33)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn projectile_test_offset_paths() {
    Diff::new(entry!(0x0097_9510, process_actions::projectile_test_offset(Ptr, u32, u32, u32, u32, u32, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x90), Set32(Member(0,0x8c),Bits(1)), Set32(Member(0,0x88),Bits(1))], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x90), Set32(Member(0,0x8c),Zero), Set32(Member(0,0x88),Zero), Answer(0x0041_81e0, &[Sample(9)]), Answer(0x009c_2c80, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x90), Set32(Member(0,0x8c),Zero), Set32(Member(0,0x88),Zero), Answer(0x0041_81e0, &[Sample(9)]), Answer(0x009c_2c80, &[Bits(1)]), Answer(0x009b_f5a0, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x90), Set32(Member(0,0x8c),Zero), Set32(Member(0,0x88),Zero), Answer(0x0041_81e0, &[Sample(9)]), Answer(0x009c_2c80, &[Bits(1)]), Answer(0x009b_f5a0, &[Bits(1)]), Slot(0,0x1f4, &[Sample(12)]), Answer(0x0043_9ef0, &[Sample(13)]), Answer(0x0045_7990, &[Sample(14)]), Answer(0x0097_95c0, &[Sample(15)])]], true).run().assert_same();
}

#[test]
fn actor_is_pathing_paths() {
    Diff::new(entry!(0x0097_ef50, process_actions::actor_is_pathing(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14c),
                    Set32(Member(0, 0x148), Bits(0x8040_0202)),
                    Set32(Global(0x0101_2060), Bits(0x8000_0000)),
                    Set32(Global(0x0101_2064), Bits(0x1500)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14c),
                    Set32(Member(0, 0x148), Bits(0x0040_0202)),
                    Set32(Global(0x0101_2060), Bits(0x8000_0000)),
                    Set32(Global(0x0101_2064), Bits(0x1500)),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x008b_3bd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14c),
                    Region(4, 4),
                    Set32(Member(0, 0x148), Bits(0x0040_0202)),
                    Set32(Global(0x0101_2060), Bits(0x8000_0000)),
                    Set32(Global(0x0101_2064), Bits(0x1500)),
                    Set32(Member(0, 0xbc), At(4)),
                    Answer(0x008b_3bd0, &[Bits(0x20)]),
                    Answer(0x008b_3230, &[Sample(6)]),
                    Slot(4, 0x348, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn actor_update_clock_value_paths() {
    Diff::new(entry!(
        0x0097_efe0,
        process_actions::actor_update_clock_value(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Bits(2)]),
                Slot(8, 0x450, &[Sample(9)]),
                Answer(0x0043_5dd0, &[Sample(10)]),
                Answer(0x0097_f240, &[Sample(11)]),
                Slot(7, 0x1d0, &[Zero]),
                Slot(8, 0x458, &[Sample(21)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x80)]),
                Region(0, 0x14c),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Zero]),
                Slot(8, 0x458, &[Sample(21)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Region(14, 0xc),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Member(14, 8), Bits(1)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0099_a2d0, &[Bits(1)]),
                Slot(8, 0x148, &[At(14)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0099_a2d0, &[Bits(1)]),
                Slot(8, 0x148, &[Zero]),
                Answer(0x004c_0bf0, &[Bits(1)]),
                Answer(0x0057_5610, &[Sample(17)]),
                Answer(0x0088_c830, &[Sample(18)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0099_a2d0, &[Zero]),
                Slot(8, 0x148, &[Zero]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0099_a2d0, &[Bits(0x40)]),
                Slot(8, 0x148, &[Zero]),
                Answer(0x004c_0bf0, &[Zero]),
                Answer(0x0088_c830, &[Sample(18)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x14c),
                Region(7, 0x6c),
                Region(8, 4),
                Region(14, 0xc),
                Set32(Member(0, 0xbc), At(7)),
                Set32(Member(7, 0x68), At(8)),
                Set32(Member(14, 8), Bits(0x100)),
                Set32(Global(0x0101_2054), Sample(26)),
                Answer(0x0097_f200, &[Sample(4)]),
                Answer(0x0066_2a80, &[Zero]),
                Slot(8, 0x450, &[Sample(9)]),
                Slot(7, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0099_a2d0, &[Zero]),
                Slot(8, 0x148, &[At(14)]),
                Answer(0x0088_d7d0, &[Sample(20)]),
                Answer(0x0099_7ba0, &[Sample(22)]),
                Answer(0x0098_0550, &[Sample(23)]),
                Answer(0x0098_0250, &[Sample(24)]),
                Answer(0x0098_0360, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x1000)]),
                Region(0, 0xa0),
                Answer(0x0099_7ba0, &[Sample(22)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_clock_value_paths() {
    Diff::new(entry!(
        0x0097_f270,
        process_actions::update_clock_value(Ptr, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x10),
            Region(0, 0x188),
            Answer(0x0040_1460, &[Sample(2)]),
            Slot(1, 0x34, &[Sample(3)]),
            Answer(0x0043_5dd0, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_update_get_target_paths() {
    Diff::new(entry!(
        0x0097_f580,
        process_actions::combatcontroller_update_get_target(Ptr, Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xe5),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0097_ae90, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xe5),
                Set8(Member(0, 0xe4), Bits(1)),
                Set32(Member(0, 0x80), Zero),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0097_ae90, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xe5),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0098_9230, &[Sample(7)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0097_ae90, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xe5),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xe5),
                Region(1, 0x6c),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(1, 0x68), Bits(1)),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x0097_ae90, &[Bits(1)]),
                Answer(0x0097_fa10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xe5),
                Region(1, 0x6c),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(1, 0x68), Zero),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x0097_ae90, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xe5),
                Region(1, 0x6c),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(1, 0x68), Bits(0x4000_0000)),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x0097_ae90, &[Bits(1), Sample(12)]),
                Answer(0x0097_fa10, &[Zero]),
                Answer(0x008b_06d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xe5),
                Region(1, 0x6c),
                Region(10, 4),
                Set8(Member(0, 0xe4), Zero),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(1, 0x68), At(10)),
                Answer(0x0097_d990, &[Sample(4)]),
                Answer(0x0040_30b0, &[Bits(0x81)]),
                Answer(0x0097_ae90, &[Bits(1), Sample(12)]),
                Answer(0x0097_fa10, &[Zero]),
                Answer(0x008b_06d0, &[Bits(0x40)]),
                Slot(10, 0x208, &[Sample(14)]),
                Answer(0x00ec_62c0, &[Sample(15)]),
                Answer(0x0097_f930, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_controller_creature_attack_value_paths() {
    Diff::new(
        entry!(0x0097_fc70, process_actions::combat_controller_creature_attack_value(Ptr) -> i32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0097_ae90, &[At(1), Sample(8)]),
                Slot(1, 0x21c, &[Zero]),
                Answer(0x0070_31c0, &[Zero]),
                Answer(0x0066_ef20, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0097_ae90, &[At(1), Sample(10)]),
                Slot(1, 0x21c, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0097_ae90, &[At(1), Sample(6)]),
                Slot(1, 0x21c, &[Zero]),
                Answer(0x0070_31c0, &[Bits(1), Sample(4)]),
                Answer(0x008d_85e0, &[Sample(5)]),
                Answer(0x0066_ef20, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0097_ae90, &[At(1), Sample(10)]),
                Slot(1, 0x21c, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x008d_46f0, &[Sample(12)]),
                Answer(0x00ec_62c0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_controller_get_background_procedure_paths() {
    Diff::new(
        entry!(0x0098_0400, process_actions::combat_controller_get_background_procedure(Ptr, u32) -> Ptr),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x98),
                Region(3, 4),
                Region(4, 4),
                Region(6, 4),
                Region(7, 4),
                Set32(Member(0, 0x94), Bits(0x1000_0000)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(6, 0), At(7)),
                Answer(0x006a_7ad0, &[At(3), At(6)]),
                Slot(4, 0x34, &[Bits(8)]),
                Slot(7, 0x34, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_update_slot_paths() {
    Diff::new(entry!(
        0x0098_2350,
        process_actions::combatcontroller_update_slot(Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(3)),
                Slot(3, 0x34, &[Sample(4)]),
                Answer(0x0086_5e50, &[Sample(5)]),
                Slot(3, 0x38, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
                Answer(0x0086_5e50, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn fld1_get_paths() {
    Diff::new(entry!(0x0087_d6c0, process_actions::fld1_get(Ptr) -> f64))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0)])]], true)
        .run()
        .assert_same();
}

#[test]
fn creature_query_get_base_object_paths() {
    Diff::new(entry!(0x008d_46a0, process_actions::creature_query_get_base_object(Ptr) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0041_81e0, &[Sample(1)]),
                Answer(0x0047_fef0, &[Sample(2)]),
                Answer(0x0089_3530, &[Sample(3)]),
                Answer(0x0064_6250, &[Sample(4)]),
                Answer(0x00ec_62c0, &[Sample(5)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn highprocess_test_clock_paths() {
    Diff::new(entry!(0x008d_7f80, process_actions::highprocess_test_clock(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0043_5dd0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn timed_curve_is_over_paths() {
    Diff::new(entry!(0x0094_6280, process_actions::timed_curve_is_over(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x19c)]], true)
        .run()
        .assert_same();
}

#[test]
fn playercharacter_get_f32_paths() {
    Diff::new(entry!(0x0094_a070, process_actions::playercharacter_get_f32(Ptr) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], true)
        .run()
        .assert_same();
}

#[test]
fn player_character_get_heading_paths() {
    Diff::new(entry!(0x0095_3f20, process_actions::player_character_get_heading(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6e8),
                Answer(0x008b_d7b0, &[Sample(2)]),
                Answer(0x004b_1480, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_get_movement_cost_paths() {
    Diff::new(
        entry!(0x0097_acb0, process_actions::combat_action_get_movement_cost(u32, u32, u32) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Set32(Global(0x0108_cb08), Sample(4)),
            Set32(Global(0x0108_cb0c), Sample(5)),
            Set32(Global(0x0108_cb00), Sample(6)),
            Set32(Global(0x0101_3ea4), Sample(8)),
            Answer(0x0052_7a40, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_ranged_from_cover_get_cost_paths() {
    Diff::new(entry!(0x0097_b070, process_actions::combat_action_attack_ranged_from_cover_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_9e40, &[Sample(3)]), Answer(0x0097_ac30, &[Sample(4)])]], true).run().assert_same();
}

#[test]
fn combat_action_attack_ranged_explosive_get_cost_paths() {
    Diff::new(entry!(0x0097_b240, process_actions::combat_action_attack_ranged_explosive_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_9e40, &[Sample(3)]), Answer(0x0097_ac30, &[Sample(4)])]], true).run().assert_same();
}

#[test]
fn combat_action_attack_melee_get_cost_paths() {
    Diff::new(
        entry!(0x0097_b4a0, process_actions::combat_action_attack_melee_get_cost(Ptr, u32, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_9e40, &[Sample(3)]),
            Answer(0x0097_ac30, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_grenade_get_cost_paths() {
    Diff::new(
        entry!(0x0097_bb90, process_actions::combat_action_attack_grenade_get_cost(Ptr, u32, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_9e40, &[Sample(3)]),
            Answer(0x0097_ac30, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_move_get_cost_paths() {
    Diff::new(
        entry!(0x0097_bcc0, process_actions::combat_action_move_get_cost(Ptr, u32, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_9e40, &[Sample(3)]),
            Answer(0x005e_3fc0, &[Sample(4)]),
            Answer(0x0097_bd00, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_get_step_paths() {
    Diff::new(entry!(0x0097_fa50, process_actions::combatcontroller_get_step(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_2060), Sample(2)),
                Set32(Global(0x0101_2064), Sample(3)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_target_save_game_paths() {
    Diff::new(entry!(
        0x0098_56e0,
        process_actions::combat_target_save_game(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0086_5df0, &[Sample(4)]),
            Answer(
                0x0086_5e50,
                &[Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)],
            ),
            Answer(
                0x0052_7b70,
                &[Sample(10), Sample(11), Sample(12), Sample(13)],
            ),
            Answer(
                0x009a_5f90,
                &[
                    Sample(14),
                    Sample(15),
                    Sample(16),
                    Sample(17),
                    Sample(18),
                    Sample(19),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn creature_destruct_paths() {
    Diff::new(entry!(0x008d_45f0, process_actions::creature_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Answer(0x0040_77c0, &[Zero]),
                    Answer(0x008d_47d0, &[Sample(8)]),
                    Answer(0x0087_dcb0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Answer(0x0040_77c0, &[Bits(1)]),
                    Answer(0x0087_dcb0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn followerbarks_get_i32_paths() {
    Diff::new(entry!(0x008d_5750, process_actions::followerbarks_get_i32(u32) -> i32))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)])],
                &[Arguments(&[Bits(2)])],
                &[Arguments(&[Bits(3)])],
                &[Arguments(&[Bits(4)])],
                &[Arguments(&[Bits(5)])],
                &[Arguments(&[Bits(6)])],
                &[Arguments(&[Bits(7)])],
                &[Arguments(&[Bits(8)])],
                &[Arguments(&[Bits(9)])],
                &[Arguments(&[Bits(0xa)])],
                &[Arguments(&[Bits(0xb)])],
                &[Arguments(&[Bits(0xc)])],
                &[Arguments(&[Bits(0xd)])],
                &[Arguments(&[Bits(0xe)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_u32_paths() {
    Diff::new(entry!(0x008d_5830, process_actions::get_u32(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(2)])],
                &[Arguments(&[Bits(4)])],
                &[Arguments(&[Bits(5)])],
                &[Arguments(&[Bits(7)])],
                &[Arguments(&[Bits(9)])],
                &[Arguments(&[Bits(0xc)])],
                &[Arguments(&[Bits(0xd)])],
                &[Arguments(&[Bits(0xe)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn follower_barks_get_bark_topic_by_type_paths() {
    Diff::new(
        entry!(0x008d_5910, process_actions::follower_barks_get_bark_topic_by_type(u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(2)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(4)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(5)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(6)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(7)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(8)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(9)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0xa)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0xb)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0xc)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0xd)]),
                Answer(0x0048_3a00, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[Arguments(&[Bits(3)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_update_time_stamp_value_paths() {
    Diff::new(entry!(
        0x008d_6fc0,
        process_actions::highprocess_update_time_stamp_value(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x24),
                Set32(Global(0x0108_7820), Bits(0x0050_4012)),
                Answer(0x006a_7f50, &[Bits(0x3f80_1802)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x24),
                Set32(Global(0x0108_7820), Bits(0xff84_9094)),
                Answer(0x006a_7f50, &[Bits(0x3fc0_0402)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_get_radiation_delta_paths() {
    Diff::new(entry!(0x008d_97a0, process_actions::high_process_get_radiation_delta(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x444),
                    Set32(Member(0, 0x440), Bits(0x4880_0009)),
                    Set32(Member(0, 0x234), Bits(0xd800_0008)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x444),
                    Set32(Member(0, 0x440), Bits(0x28a0_800e)),
                    Set32(Member(0, 0x234), Bits(0x2c20_8004)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x008e_26a0, process_actions::get_offset(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Set32(Member(0, 0xe0), Bits(0x8011_200c)),
                    Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                    Set32(Global(0x0101_2064), Bits(0x0011_400c)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Set32(Member(0, 0xe0), Bits(0x9000)),
                    Set32(Global(0x0101_2060), Bits(2)),
                    Set32(Global(0x0101_2064), Bits(0x9992_2000)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_fade_in_paths() {
    Diff::new(entry!(
        0x008f_e8f0,
        process_actions::high_process_fade_in(Ptr, u32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x3ec),
                Set32(Member(0, 0x3e8), Bits(6)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x3f4),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Member(0, 0x3ec), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x3f4),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Set32(Member(0, 0x3ec), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x80)]),
                Region(0, 0x3f4),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2070), Bits(1)),
                Set32(Global(0x0101_2074), Bits(0x4012_0218)),
                Set32(Member(0, 0x3ec), Bits(0x4008_1090)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_fade_out_paths() {
    Diff::new(entry!(
        0x008f_e960,
        process_actions::high_process_fade_out(Ptr, u32, u32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 0x3ec),
                Set32(Member(0, 0x3e8), Bits(6)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 0x3f0),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x3ec), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Bits(1)]),
                Region(0, 0x3f0),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x3ec), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Zero]),
                Region(0, 0x3f4),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x3ec), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(8), Zero]),
                Region(0, 0x3f4),
                Set32(Member(0, 0x3e8), Zero),
                Set32(Global(0x0101_2060), Bits(0x6100_0001)),
                Set32(Global(0x0101_2064), Bits(0xe1f5_6f56)),
                Set32(Member(0, 0x3ec), Bits(0x3fa9_7941)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_fade_out_and_move_paths() {
    Diff::new(entry!(
        0x008f_e9e0,
        process_actions::high_process_fade_out_and_move(Ptr, u32, u32, f32, f32, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 0x3ec),
                Set32(Member(0, 0x3e8), Bits(6)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 0x3f8),
                Region(9, 0x10),
                Set32(Member(0, 0x3e8), Bits(4)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x3ec), Zero),
                Answer(0x008b_3ab0, &[Sample(7)]),
                Answer(0x0089_5110, &[Sample(8)]),
                Answer(0x0040_1000, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 0x3f8),
                Region(9, 0x10),
                Set32(Member(0, 0x3e8), Bits(4)),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0015_43a0)),
                Set32(Member(0, 0x3ec), Bits(0x402b_9e8c)),
                Answer(0x008b_3ab0, &[Sample(7)]),
                Answer(0x0089_5110, &[Sample(8)]),
                Answer(0x0040_1000, &[At(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_fade_and_delete_paths() {
    Diff::new(entry!(
        0x008f_eab0,
        process_actions::high_process_fade_and_delete(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x5400_01e5)),
                Set32(Global(0x0101_2064), Bits(0x0014_3d57)),
                Set32(Member(0, 0x3ec), Bits(0xc009_e971)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Zero]),
                Answer(0x0095_0110, &[Sample(9), Sample(12)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x0240_0000)),
                Set32(Global(0x0101_2064), Bits(0x83e0_4042)),
                Set32(Member(0, 0x3ec), Bits(0x3f81_a01c)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Zero]),
                Answer(0x0095_0110, &[Sample(9), Sample(12)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0004_0000)]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x0240_0000)),
                Set32(Global(0x0101_2064), Bits(0x83e0_4042)),
                Set32(Member(0, 0x3ec), Bits(0x3f81_a01c)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x0240_0000)),
                Set32(Global(0x0101_2064), Bits(0x83e0_4042)),
                Set32(Member(0, 0x3ec), Bits(0x3f81_a01c)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Bits(0x80)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_fade_and_disable_paths() {
    Diff::new(entry!(
        0x008f_eb60,
        process_actions::high_process_fade_and_disable(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Set32(Member(0, 0x3ec), Bits(0xbfc0_020a)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Zero]),
                Answer(0x0095_0110, &[Sample(9), Sample(12)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x6000_4024)),
                Set32(Global(0x0101_2064), Bits(0xc8e3_8020)),
                Set32(Member(0, 0x3ec), Bits(0x0006_7000)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Zero]),
                Answer(0x0095_0110, &[Sample(9), Sample(12)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x6000_4024)),
                Set32(Global(0x0101_2064), Bits(0xc8e3_8020)),
                Set32(Member(0, 0x3ec), Bits(0x0006_7000)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3f4),
                Set32(Global(0x0101_2060), Bits(0x6000_4024)),
                Set32(Global(0x0101_2064), Bits(0xc8e3_8020)),
                Set32(Member(0, 0x3ec), Bits(0x0006_7000)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x004e_af60, &[Bits(0x20)]),
                Answer(0x008b_3ab0, &[Sample(10)]),
                Answer(0x0089_5110, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_on_new_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_14d0,
        process_actions::high_process_on_new_head_track_target(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x420),
                Set8(Member(0, 0x415), Zero),
                Set8(Member(0, 0x414), Zero),
                Set8(Member(0, 0x413), Zero),
                Set8(Member(0, 0x412), Zero),
                Set8(Member(0, 0x411), Zero),
                Set8(Member(0, 0x410), Bits(1)),
                Set32(Member(0, 0x3f8), Zero),
                Set32(Member(0, 0x41c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x421),
                Set8(Member(0, 0x415), Zero),
                Set8(Member(0, 0x414), Zero),
                Set8(Member(0, 0x413), Zero),
                Set8(Member(0, 0x412), Zero),
                Set8(Member(0, 0x411), Zero),
                Set8(Member(0, 0x410), Bits(1)),
                Set32(Member(0, 0x3f8), Sample(1)),
                Set32(Member(0, 0x41c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x421),
                Set8(Member(0, 0x415), Bits(1)),
                Set32(Member(0, 0x40c), Bits(1)),
                Set32(Member(0, 0x41c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_update_head_track_targets_paths() {
    Diff::new(entry!(
        0x0090_1550,
        process_actions::high_process_update_head_track_targets(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x416),
                Region(2, 0xc),
                Region(5, 0xc),
                Region(8, 0xc),
                Region(11, 0xc),
                Region(14, 0xc),
                Set8(Member(0, 0x415), Bits(1)),
                Set32(Member(0, 0x40c), At(2)),
                Set32(Member(2, 8), Zero),
                Set8(Member(0, 0x414), Bits(1)),
                Set32(Member(0, 0x408), At(5)),
                Set32(Member(5, 8), Bits(0x20)),
                Set8(Member(0, 0x413), Bits(1)),
                Set32(Member(0, 0x404), At(8)),
                Set32(Member(8, 8), Bits(0x20)),
                Set8(Member(0, 0x412), Bits(1)),
                Set32(Member(0, 0x400), At(11)),
                Set32(Member(11, 8), Zero),
                Set8(Member(0, 0x411), Bits(1)),
                Set32(Member(0, 0x3fc), At(14)),
                Set32(Member(14, 8), Zero),
                Set8(Member(0, 0x410), Zero),
                Answer(0x0090_14d0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x416),
                Region(5, 0xc),
                Region(8, 0xc),
                Region(11, 0xc),
                Region(14, 0xc),
                Set8(Member(0, 0x415), Bits(1)),
                Set32(Member(0, 0x40c), Zero),
                Set8(Member(0, 0x414), Bits(1)),
                Set32(Member(0, 0x408), At(5)),
                Set32(Member(5, 8), Bits(0x20)),
                Set8(Member(0, 0x413), Bits(1)),
                Set32(Member(0, 0x404), At(8)),
                Set32(Member(8, 8), Bits(0x20)),
                Set8(Member(0, 0x412), Bits(1)),
                Set32(Member(0, 0x400), At(11)),
                Set32(Member(11, 8), Zero),
                Set8(Member(0, 0x411), Bits(1)),
                Set32(Member(0, 0x3fc), At(14)),
                Set32(Member(14, 8), Zero),
                Set8(Member(0, 0x410), Zero),
                Answer(0x0090_14d0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x416),
                Region(8, 0xc),
                Region(11, 0xc),
                Region(14, 0xc),
                Set8(Member(0, 0x415), Zero),
                Set8(Member(0, 0x414), Zero),
                Set8(Member(0, 0x413), Bits(1)),
                Set32(Member(0, 0x404), At(8)),
                Set32(Member(8, 8), Zero),
                Set8(Member(0, 0x412), Bits(1)),
                Set32(Member(0, 0x400), At(11)),
                Set32(Member(11, 8), Zero),
                Set8(Member(0, 0x411), Bits(1)),
                Set32(Member(0, 0x3fc), At(14)),
                Set32(Member(14, 8), Zero),
                Set8(Member(0, 0x410), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_get_current_head_track_target_paths() {
    Diff::new(entry!(0x0090_15f0, process_actions::high_process_get_current_head_track_target(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x416),
                Set8(Member(0, 0x415), Zero),
                Set8(Member(0, 0x414), Zero),
                Set8(Member(0, 0x413), Zero),
                Set8(Member(0, 0x412), Zero),
                Set8(Member(0, 0x411), Zero),
                Set8(Member(0, 0x410), Bits(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_get_current_head_track_type_paths() {
    Diff::new(
        entry!(0x0090_1660, process_actions::high_process_get_current_head_track_type(Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x416),
            Set8(Member(0, 0x415), Zero),
            Set8(Member(0, 0x414), Zero),
            Set8(Member(0, 0x413), Zero),
            Set8(Member(0, 0x412), Bits(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_weapon_flags_paths() {
    Diff::new(entry!(
        0x0091_e780,
        process_actions::middle_high_process_set_weapon_flags(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Region(4, 0xc),
                Set32(Member(0, 0x114), At(4)),
                Set32(Member(4, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Set32(Member(0, 0x114), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Region(4, 0xc),
                Set32(Member(0, 0x114), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Answer(0x0044_6390, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Region(4, 0xc),
                Set32(Member(0, 0x114), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Answer(0x0044_6390, &[Bits(0xa)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Region(4, 0xc),
                Set32(Member(0, 0x114), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Answer(0x0044_6390, &[Bits(0xb)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x127),
                Region(4, 0xc),
                Set32(Member(0, 0x114), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Answer(0x0044_6390, &[Bits(0xd)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_test_modifier_value_paths() {
    Diff::new(
        entry!(0x0093_7870, process_actions::modifierlist_test_modifier_value(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_e45c), Sample(4)),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x006b_9130, &[Sample(3)]),
                Answer(0x0085_79b0, &[Sample(5), Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn timed_curve_value_paths() {
    Diff::new(entry!(0x0094_6190, process_actions::timed_curve_value(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1a0),
                    Set32(Member(0, 0x198), Bits(0xff80_0002)),
                    Set32(Global(0x0107_5d30), Sample(4)),
                    Set32(Global(0x0107_5d34), Sample(5)),
                    Answer(0x0040_4010, &[Sample(2)]),
                    Answer(0x0040_6cc0, &[Sample(6)]),
                    Answer(0x00ec_62c0, &[Bits(0x4000_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1a0),
                    Set32(Member(0, 0x198), Bits(0xff80_0002)),
                    Set32(Global(0x0107_5d30), Sample(4)),
                    Set32(Global(0x0107_5d34), Sample(5)),
                    Answer(0x0040_4010, &[Sample(2)]),
                    Answer(0x0040_6cc0, &[Sample(6)]),
                    Answer(0x00ec_62c0, &[Bits(0xc000_0004)]),
                    Answer(0x004b_3ab0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1a0),
                    Set32(Member(0, 0x198), Bits(0xbf80_0002)),
                    Set32(Global(0x0107_5d30), Sample(4)),
                    Set32(Global(0x0107_5d34), Sample(5)),
                    Answer(0x0040_4010, &[Sample(2)]),
                    Answer(0x0040_6cc0, &[Sample(6)]),
                    Answer(0x00ec_62c0, &[Bits(0xc000_0004)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn playercharacter_update_setting_float_getter_paths() {
    Diff::new(entry!(
        0x0094_c3a0,
        process_actions::playercharacter_update_setting_float_getter(f32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(1, 0x278),
                Set32(Global(0x011d_96c0), At(1)),
                Answer(0x0040_3e20, &[At(2)]),
            ],
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_96c0), Zero)],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_clamp_add_paths() {
    Diff::new(entry!(
        0x0094_c4f0,
        process_actions::playercharacter_update_clamp_add(Ptr, i32, i32, f32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(0x3fff_ff26), Sample(3), Sample(4)]),
                Region(0, 0x14),
                Answer(0x0093_7810, &[Sample(6)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(1),
                Bits(u32::MAX),
                Sample(3),
                Sample(4),
            ])],
            &[
                Arguments(&[At(0), Zero, Bits(0xffff_ff73), Sample(3), Sample(4)]),
                Region(0, 0x14),
                Answer(0x0093_7810, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero, Bits(2), Bits(u32::MAX), Sample(3), Sample(4)]),
                Answer(0x0066_eea0, &[Sample(7)]),
            ],
            &[
                Arguments(&[
                    Bits(0x8000_0000),
                    Bits(2),
                    Bits(u32::MAX),
                    Sample(3),
                    Sample(4),
                ]),
                Answer(0x0066_eea0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(0x10), Sample(3), Sample(4)]),
                Region(0, 0x4b0),
                Answer(0x0066_eea0, &[Sample(7)]),
                Answer(0x0093_7810, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(8), Sample(3), Sample(4)]),
                Region(0, 0x4d4),
                Answer(0x0066_eea0, &[Sample(7)]),
                Answer(0x0093_7810, &[Sample(11)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0002),
                Bits(8),
                Sample(3),
                Sample(4),
            ])],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_update_first_person_zoom_paths() {
    Diff::new(entry!(
        0x0095_0290,
        process_actions::player_character_update_first_person_zoom(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64d),
                Set8(Member(0, 0x64c), Zero),
                Set8(Member(0, 0x64a), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x698),
                Set8(Member(0, 0x64c), Bits(0x80)),
                Set8(Member(0, 0x64a), Zero),
                Set32(Global(0x011e_07dc), Zero),
                Set32(Global(0x0101_db88), Zero),
                Set32(Global(0x0101_db8c), Zero),
                Set8(Global(0x011e_07b8), Zero),
                Set32(Member(0, 0x694), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64d),
                Set8(Member(0, 0x64c), Bits(1)),
                Set8(Member(0, 0x64a), Zero),
                Set32(Global(0x011e_07dc), Bits(0x8400_0001)),
                Set32(Global(0x0101_db88), Zero),
                Set32(Global(0x0101_db8c), Bits(0xe000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64d),
                Set8(Member(0, 0x64c), Bits(1)),
                Set8(Member(0, 0x64a), Zero),
                Set32(Global(0x011e_07dc), Bits(0x0002_2006)),
                Set32(Global(0x0101_db88), Zero),
                Set32(Global(0x0101_db8c), Bits(0x4008_0000)),
                Set8(Global(0x011e_07b8), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x698),
                Set8(Member(0, 0x64c), Zero),
                Set8(Member(0, 0x64a), Bits(0x80)),
                Set32(Global(0x011e_07dc), Bits(0x0002_2006)),
                Set32(Global(0x0101_db88), Zero),
                Set32(Global(0x0101_db8c), Bits(0x4008_0000)),
                Set8(Global(0x011e_07b8), Zero),
                Set32(Member(0, 0x694), Bits(0x20)),
                Answer(0x0095_1a10, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_force_temp_3rd_person_paths() {
    Diff::new(
        entry!(0x0095_0340, process_actions::player_character_force_temp_3rd_person(Ptr, u8) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0057_21e0, &[Bits(0x20)])],
            &[
                Arguments(&[At(0), Bits(0x10)]),
                Region(0, 0x64e),
                Region(4, 4),
                Set32(Member(4, 0), Bits(0x1ca0_4003)),
                Set32(Global(0x011e_0b5c), Bits(0x1e20_4002)),
                Set8(Member(0, 0x64a), Bits(1)),
                Answer(0x0057_21e0, &[Zero]),
                Answer(0x0040_3e20, &[At(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x64e),
                Set8(Member(0, 0x64a), Bits(1)),
                Answer(0x0057_21e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x64e),
                Region(4, 4),
                Region(7, 4),
                Set32(Member(4, 0), Bits(0x08a0_4003)),
                Set32(Global(0x011e_0b5c), Bits(0x8a20_4002)),
                Set8(Member(0, 0x64a), Bits(1)),
                Answer(0x0057_21e0, &[Zero]),
                Answer(0x0040_3e20, &[At(4), At(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x64f),
                Region(4, 4),
                Region(7, 4),
                Set32(Member(4, 0), Bits(0x08a0_4003)),
                Set32(Global(0x011e_0b5c), Bits(0x8a20_4002)),
                Set8(Member(0, 0x64a), Zero),
                Answer(0x0057_21e0, &[Zero]),
                Answer(0x0040_3e20, &[At(4), At(7)]),
                Answer(0x0095_0110, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_flag_paths() {
    Diff::new(entry!(0x0097_9280, process_actions::invoke_flag(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x154),
                    Set32(Member(0, 0x150), Bits(1)),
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
                    Answer(0x009b_da10, &[Sample(9)]),
                    Answer(0x0097_9260, &[Sample(11)]),
                    Answer(0x005b_fbd0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x154),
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
                    Answer(0x009b_da10, &[Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_get_attack_cost_paths() {
    Diff::new(entry!(0x0097_ac30, process_actions::combat_action_get_attack_cost(u32, u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x0101_2060), Bits(0x8000_0000)),
                    Set32(Global(0x0101_2064), Bits(0x4008_ea61)),
                    Set32(Global(0x0108_ca80), Sample(6)),
                    Answer(0x0058_6150, &[Sample(2)]),
                    Answer(0x0097_ac90, &[Bits(0x4047_530c)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Zero),
                    Answer(0x0058_6150, &[Sample(2)]),
                    Answer(0x0097_ac90, &[Bits(0xc000_9c45)]),
                    Answer(0x009c_dac0, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_attack_hand_to_hand_get_cost_paths() {
    Diff::new(entry!(0x0097_b5a0, process_actions::combat_action_attack_hand_to_hand_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_ae90, &[Bits(1), Sample(4)]), Answer(0x0056_6950, &[Zero]), Answer(0x0097_9e40, &[Sample(9)]), Answer(0x0097_ac30, &[Sample(10)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_ae90, &[Zero]), Answer(0x0097_9e40, &[Sample(9)]), Answer(0x0097_ac30, &[Sample(10)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_ae90, &[Bits(1), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(1)]), Answer(0x008a_1710, &[Zero]), Answer(0x0097_9e40, &[Sample(9)]), Answer(0x0097_ac30, &[Sample(10)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Sample(8)), Answer(0x0097_ae90, &[Bits(1), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(1)]), Answer(0x008a_1710, &[Bits(1)])]], true).run().assert_same();
}

#[test]
fn combat_action_hide_execute_paths() {
    Diff::new(entry!(
        0x0097_d2d0,
        process_actions::combat_action_hide_execute(Ptr, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(4)]),
                Answer(0x0097_b050, &[Sample(5)]),
                Answer(0x009d_6030, &[Sample(6)]),
                Answer(0x0098_01b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_01b0, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_add_gun_drift_paths() {
    Diff::new(entry!(
        0x008d_8350,
        process_actions::middle_high_process_add_gun_drift(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1d4),
            Set32(Global(0x0102_3128), Sample(2)),
            Set32(Global(0x0102_312c), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_add_radiation_magic_delta_paths() {
    Diff::new(entry!(
        0x008d_8960,
        process_actions::middle_high_process_add_radiation_magic_delta(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x23c)]], true)
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_remove_radiation_magic_delta_paths() {
    Diff::new(entry!(
        0x008d_8990,
        process_actions::middle_high_process_remove_radiation_magic_delta(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x23c)]], true)
    .run()
    .assert_same();
}

#[test]
fn high_process_mod_aware_player_timer_paths() {
    Diff::new(entry!(
        0x008d_90b0,
        process_actions::high_process_mod_aware_player_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x350)]], true)
    .run()
    .assert_same();
}

#[test]
fn highprocess_set_offset_paths() {
    Diff::new(entry!(
        0x008d_b4c0,
        process_actions::highprocess_set_offset(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x84)]], true)
    .run()
    .assert_same();
}

#[test]
fn high_process_reduce_detection_timer_paths() {
    Diff::new(entry!(
        0x008e_40a0,
        process_actions::high_process_reduce_detection_timer(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x2fc),
            Answer(0x0084_d030, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_mod_detection_modifier_timer_paths() {
    Diff::new(entry!(
        0x008e_edc0,
        process_actions::high_process_mod_detection_modifier_timer(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x3c4),
            Answer(0x0084_d030, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_set_offset_2_paths() {
    Diff::new(entry!(
        0x0090_3160,
        process_actions::highprocess_set_offset_2(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], true)
    .run()
    .assert_same();
}

#[test]
fn modifierlist_construct_paths() {
    Diff::new(entry!(0x0093_75b0, process_actions::modifierlist_construct(Ptr, u8, f32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x004f_5d90, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn modifier_list_get_modifier_paths() {
    Diff::new(entry!(0x0093_7730, process_actions::modifier_list_get_modifier(Ptr, u8) -> f64))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0093_76e0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn modifierlist_construct_2_paths() {
    Diff::new(entry!(0x0093_7d30, process_actions::modifierlist_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 8)]], true)
        .run()
        .assert_same();
}

#[test]
fn timed_curve_advance_paths() {
    Diff::new(entry!(0x0094_6140, process_actions::timed_curve_advance(Ptr, f32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x19c)]], true)
        .run()
        .assert_same();
}

#[test]
fn playercharacter_initialize_count_paths() {
    Diff::new(entry!(
        0x0096_1190,
        process_actions::playercharacter_initialize_count(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_controller_calculate_attacker_info_paths() {
    Diff::new(entry!(
        0x0097_d9d0,
        process_actions::combat_controller_calculate_attacker_info(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xd6),
            Answer(0x0088_53a0, &[Sample(2)]),
            Answer(0x0088_54d0, &[Sample(4)]),
            Answer(0x008e_ea60, &[Sample(6)]),
            Answer(0x0041_81e0, &[Sample(8)]),
            Answer(0x005f_0c80, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}
