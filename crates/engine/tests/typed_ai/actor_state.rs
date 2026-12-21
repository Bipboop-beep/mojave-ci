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

use engine_typed::ai::{actor_state, AI};

#[test]
fn bs_simple_array_update_append_paths() {
    Diff::new(entry!(
        0x006f_23d0,
        actor_state::bs_simple_array_update_append(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x007c_b2e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0004), At(2)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Zero),
                Answer(0x0043_8b90, &[Bits(1)]),
                Answer(0x009a_3910, &[Sample(6)]),
                Slot(0, 4, &[At(7)]),
                Answer(0x0042_fb60, &[Sample(9), Sample(11)]),
                Answer(0x0072_6bf0, &[Sample(10)]),
                Answer(0x006a_8500, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0004), At(2)]),
                Region(0, 0xc),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(0x3437_0000)),
                Answer(0x0043_8b90, &[Zero]),
                Answer(0x0042_fb60, &[Sample(14)]),
                Answer(0x0072_6bf0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_map_base_actor_int64_set_at_paths() {
    Diff::new(entry!(
        0x0084_4310,
        actor_state::ni_t_map_base_actor_int64_set_at(Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x10),
                Region(5, 0x14),
                Region(17, 4),
                Set32(Member(0, 8), At(5)),
                Set32(Member(5, 0x10), Zero),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 0x14, &[At(17)]),
                Slot(0, 0xc, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xc),
                Region(5, 0x14),
                Region(6, 8),
                Region(11, 0x10),
                Set32(Member(0, 8), At(5)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(6, 0), At(11)),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 8, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_map_base_get_slot_paths() {
    Diff::new(entry!(0x0084_43f0, actor_state::ni_t_map_base_get_slot(Ptr, u32, u32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), Zero),
                    Slot(0, 4, &[Bits(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 8),
                    Region(12, 8),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(12)),
                    Set32(Member(12, 0), Zero),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 8),
                    Region(12, 0x10),
                    Region(2, 8),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(12)),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn register_actor_values_invoke_owner_object_paths() {
    Diff::new(entry!(
        0x008d_53f0,
        actor_state::register_actor_values_invoke_owner_object(u32, u32, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2), Bits(0x0002_1000), Sample(4)]),
                Region(0, 4),
                Prefix(0, 0xa4),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Zero]),
            ],
            &[Arguments(&[Zero, Zero, Sample(2), Zero, Sample(4)])],
            &[
                Arguments(&[At(0), Bits(0x18), Sample(2), Bits(0x8000_0000), Sample(4)]),
                Region(0, 4),
                Region(7, 4),
                Region(8, 9),
                Prefix(0, 0xa4),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Member(7, 0), At(8)),
                Set8(Member(8, 8), Zero),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x0010_0000)),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Bits(0x80)]),
                Answer(0x0046_4e10, &[At(7)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Zero, Sample(4)]),
                Region(0, 4),
                Region(7, 4),
                Region(8, 9),
                Prefix(0, 0xa4),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Member(7, 0), At(8)),
                Set8(Member(8, 8), Bits(2)),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Bits(8)]),
                Answer(0x0046_4e10, &[At(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x18), Sample(2), Zero, Sample(4)]),
                Region(0, 4),
                Region(7, 4),
                Region(8, 9),
                Region(16, 4),
                Prefix(0, 0xa4),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Member(7, 0), At(8)),
                Set8(Member(8, 8), Zero),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x8012_0000)),
                Set32(Member(16, 0), Bits(2)),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Bits(2)]),
                Answer(0x0046_4e10, &[At(7)]),
                Answer(0x00ec_62c0, &[Bits(1), Sample(13)]),
                Answer(0x0077_c440, &[Sample(14)]),
                Answer(0x0087_f9f0, &[Zero, Sample(18)]),
                Answer(0x0043_d4d0, &[At(16)]),
                Answer(0x008d_55e0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x18), Sample(2), Bits(0x8000_0000), Sample(4)]),
                Region(0, 4),
                Region(7, 4),
                Region(8, 9),
                Region(16, 4),
                Prefix(0, 0xa4),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Member(7, 0), At(8)),
                Set8(Member(8, 8), Zero),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x8010_8000)),
                Set32(Member(16, 0), Bits(1)),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Bits(4)]),
                Answer(0x0046_4e10, &[At(7)]),
                Answer(0x00ec_62c0, &[Bits(0x8000_0001)]),
                Answer(0x0087_f9f0, &[Zero, Sample(18)]),
                Answer(0x0043_d4d0, &[At(16)]),
                Answer(0x008d_55e0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x18), Sample(2), Zero, Sample(4)]),
                Region(0, 4),
                Region(7, 4),
                Region(8, 9),
                Region(16, 4),
                Prefix(0, 0xa4),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Member(7, 0), At(8)),
                Set8(Member(8, 8), Zero),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0x8010_0800)),
                Set32(Member(16, 0), Bits(0x8000_0001)),
                SlotAt(Before(0, 0xa4), 128, 0x360, &[Bits(4)]),
                Answer(0x0046_4e10, &[At(7)]),
                Answer(0x00ec_62c0, &[Bits(2), Sample(13)]),
                Answer(0x0077_c440, &[Sample(14)]),
                Answer(0x0087_f9f0, &[Zero]),
                Answer(0x0043_d4d0, &[At(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_check_if_has_object_paths() {
    Diff::new(
        entry!(0x008e_e220, actor_state::high_process_check_if_has_object(Ptr, Ptr, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Zero),
                Slot(0, 0x27c, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Region(6, 0xc),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Set32(Member(6, 8), Zero),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(3)]),
                Slot(0, 0x278, &[At(6)]),
                Answer(0x0056_9b80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Region(6, 0xc),
                Region(8, 0x24),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Set32(Member(6, 8), Bits(0x3438_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(3)]),
                Slot(0, 0x278, &[At(6)]),
                Answer(0x0089_1db0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Region(6, 0xc),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Set32(Member(6, 8), Zero),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Zero]),
                Slot(0, 0x278, &[At(6)]),
                Answer(0x0068_0020, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(1)]),
                Answer(0x0068_0050, &[Sample(13)]),
                Answer(0x0089_1db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(2)]),
                Answer(0x0068_0080, &[Sample(15)]),
                Answer(0x0089_1db0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_is_talking_paths() {
    Diff::new(entry!(0x008f_6fc0, actor_state::high_process_is_talking(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x0093_36c0, &[Zero]),
                    Answer(0x00ad_8ce0, &[Bits(1)]),
                ],
                &[Arguments(&[Zero, Zero]), Answer(0x00ad_8ce0, &[Bits(1)])],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Answer(0x0093_36c0, &[Bits(0x80)]),
                    Slot(0, 0x27c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Answer(0x0093_36c0, &[Bits(0x80)]),
                    Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                    Answer(0x0041_ca90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Region(3, 0x98),
                    Answer(0x0093_36c0, &[Bits(0x80)]),
                    Slot(0, 0x27c, &[At(3)]),
                    Answer(0x0041_ca90, &[Bits(0x1c)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Answer(0x0093_36c0, &[Zero]),
                    Answer(0x00ad_8ce0, &[Zero]),
                    Slot(0, 0x30c, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_should_run_combat_detection_paths() {
    Diff::new(
        entry!(0x008f_fd10, actor_state::high_process_should_run_combat_detection(Ptr, u32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x22c, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378c), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Zero]),
                Answer(0x008f_fc30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378c), Sample(6)),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Zero]),
                Answer(0x008f_fc30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378c), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Zero]),
                Answer(0x008f_fc30, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378c), Bits(1)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_ff38), Sample(10)),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Zero]),
                Answer(0x008f_fc30, &[Bits(1)]),
                Answer(0x0043_6aa0, &[Sample(9)]),
                Answer(0x0088_c570, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378c), Bits(1)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_ff38), Sample(10)),
                Slot(2, 0x22c, &[Zero]),
                Answer(0x0043_7bd0, &[Zero]),
                Answer(0x008f_fc30, &[Bits(1)]),
                Answer(0x0043_6aa0, &[Sample(9)]),
                Answer(0x0088_c570, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_process_summon_creature_defend_paths() {
    Diff::new(entry!(
        0x0090_0020,
        actor_state::high_process_process_summon_creature_defend(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Set32(Member(0, 0x158), Zero),
                Slot(0, 0x288, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x0049_3bb0, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Zero]),
                Slot(0, 0x298, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Set32(Member(0, 0x158), Bits(0x00c0_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Answer(0x0049_3bb0, &[Zero]),
                Slot(0, 0x7cc, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Region(7, 4),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Set32(Member(7, 0), Zero),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[At(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Region(7, 8),
                Region(8, 4),
                Region(11, 4),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(7, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[At(7)]),
                Slot(8, 0x100, &[Bits(1)]),
                Slot(0, 0x33c, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Region(7, 8),
                Region(8, 4),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(7, 4), Zero),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[At(7)]),
                Slot(8, 0x100, &[Bits(1)]),
                Slot(0, 0x33c, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Region(7, 8),
                Region(8, 4),
                Region(11, 8),
                Region(12, 4),
                Region(15, 4),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(7, 4), At(11)),
                Set32(Member(11, 0), At(12)),
                Set32(Member(11, 4), At(15)),
                Set32(Member(15, 0), Zero),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[At(7)]),
                Slot(8, 0x100, &[Bits(1)]),
                Slot(0, 0x33c, &[Sample(10)]),
                Slot(12, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x15c),
                Region(7, 8),
                Region(8, 4),
                Region(11, 8),
                Region(12, 4),
                Set32(Member(0, 0x158), Bits(0x0080_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0080_0000)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(7, 4), At(11)),
                Set32(Member(11, 0), At(12)),
                Set32(Member(11, 4), Zero),
                Answer(0x0049_3bb0, &[Zero]),
                Answer(0x0095_3c50, &[Bits(0x80)]),
                Answer(0x0097_1c30, &[At(7)]),
                Slot(8, 0x100, &[Bits(1)]),
                Slot(0, 0x33c, &[Sample(10)]),
                Slot(12, 0x100, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_process_cannibal_paths() {
    Diff::new(entry!(
        0x0090_4da0,
        actor_state::high_process_process_cannibal(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 0x6c),
                Region(18, 4),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(1, 0x68), At(18)),
                Set32(Global(0x011d_ea3c), Sample(19)),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x8c, &[Sample(4)]),
                Slot(0, 0x454, &[Zero]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Slot(0, 0x288, &[Sample(14)]),
                Slot(18, 0x210, &[Sample(20)]),
                Answer(0x005c_c7a0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(3, 0x6c),
                Region(1, 0x6c),
                Region(15, 4),
                Region(18, 4),
                Set32(Member(0, 0x40), At(3)),
                Set32(Member(3, 0x68), At(15)),
                Set32(Member(1, 0x68), At(18)),
                Set32(Global(0x011d_ea3c), Sample(19)),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x454, &[Zero]),
                Slot(3, 0x100, &[Bits(1)]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Slot(0, 0x288, &[Sample(14)]),
                Answer(0x008c_0460, &[Sample(16)]),
                Slot(15, 0x210, &[Sample(17)]),
                Slot(18, 0x210, &[Sample(20)]),
                Answer(0x005c_c7a0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(3, 0x6c),
                Region(1, 0x6c),
                Region(15, 4),
                Region(18, 4),
                Set32(Member(0, 0x40), At(3)),
                Set32(Member(3, 0x68), At(15)),
                Set32(Member(1, 0x68), At(18)),
                Set32(Global(0x011d_ea3c), Sample(19)),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x454, &[Bits(1)]),
                Slot(0, 0x450, &[Sample(6)]),
                Slot(3, 0x100, &[Bits(1)]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Slot(0, 0x288, &[Sample(14)]),
                Answer(0x008c_0460, &[Sample(16)]),
                Slot(15, 0x210, &[Sample(17)]),
                Slot(18, 0x210, &[Sample(20)]),
                Answer(0x005c_c7a0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(3, 4),
                Region(1, 4),
                Set32(Member(0, 0x40), At(3)),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x454, &[Zero]),
                Slot(3, 0x100, &[Bits(1)]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Zero]),
                Slot(0, 0x44, &[Sample(10)]),
                Answer(0x008a_80c0, &[Sample(11)]),
                Slot(0, 0x118, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x8c, &[Sample(4)]),
                Slot(0, 0x454, &[Zero]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Zero]),
                Slot(0, 0x44, &[Sample(10)]),
                Slot(0, 0x118, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x8c, &[Sample(4)]),
                Slot(0, 0x454, &[Zero]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Bits(1)]),
                Answer(0x0049_85f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(3, 0x6c),
                Region(1, 0x6c),
                Region(18, 4),
                Set32(Member(0, 0x40), At(3)),
                Set32(Member(3, 0x68), Zero),
                Set32(Member(1, 0x68), At(18)),
                Set32(Global(0x011d_ea3c), Sample(19)),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x454, &[Zero]),
                Slot(3, 0x100, &[Bits(1)]),
                Slot(1, 0x1e4, &[Sample(8)]),
                Slot(0, 0x11c, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Slot(0, 0x288, &[Sample(14)]),
                Slot(18, 0x210, &[Sample(20)]),
                Answer(0x005c_c7a0, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_add_to_procedure_index_running_paths() {
    Diff::new(entry!(
        0x0091_ecf0,
        actor_state::middle_high_process_add_to_procedure_index_running(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Bits(1)]),
                Slot(0, 0x220, &[Sample(6)]),
                Slot(0, 0x280, &[Zero]),
                Answer(0x0096_11e0, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Zero]),
                Answer(0x0096_11e0, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Bits(0x8000_0000)]),
                Slot(0, 0x284, &[Sample(9)]),
                Answer(0x0096_11e0, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Zero]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(17, 0x14),
                Set32(Global(0x011a_3ff4), At(17)),
                Set32(Member(17, 0x10), Zero),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Zero, Zero, Bits(4)]),
                Answer(0x0096_11e0, &[Bits(0x7fff_ffff), Sample(11), Bits(1)]),
                Answer(0x0096_a820, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(17, 0x14),
                Set32(Global(0x011a_3ff4), At(17)),
                Set32(Member(17, 0x10), Zero),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Zero, Zero, Bits(4)]),
                Answer(0x0096_11e0, &[Bits(0x7fff_ffff), Sample(11), Bits(1)]),
                Answer(0x0096_a820, &[Bits(0x8000_0001)]),
                Slot(0, 0x284, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(17, 0x14),
                Set32(Global(0x011a_3ff4), At(17)),
                Set32(Member(17, 0x10), Bits(0x36)),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Slot(0, 0x828, &[Sample(4)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x240, &[Sample(7)]),
                Slot(0, 0x280, &[Zero, Zero, Bits(4)]),
                Answer(0x0096_11e0, &[Bits(0x7fff_ffff), Sample(11), Bits(1)]),
                Answer(0x0096_a820, &[Bits(0x8000_0001)]),
                Slot(0, 0x284, &[Sample(14)]),
                Slot(0, 0x5a4, &[Zero]),
                Answer(0x005d_43c0, &[Sample(20)]),
                Answer(0x005a_c750, &[Sample(21)]),
                Slot(0, 0x5a0, &[Sample(22)]),
                Slot(0, 0x5a8, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_dialogue_paths() {
    Diff::new(entry!(
        0x0091_fd90,
        actor_state::middle_high_process_process_dialogue(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Region(2, 0x94),
                Set32(Member(2, 0x90), Bits(0x0020_d8b8)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x8004)),
                Slot(0, 0x27c, &[At(2)]),
                Answer(0x008d_80e0, &[Bits(0x1000)]),
                Answer(0x009e_e040, &[Zero]),
                Answer(0x0084_d030, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Region(2, 0x94),
                Set32(Member(2, 0x90), Bits(0x0020_d8b8)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x8004)),
                Slot(0, 0x27c, &[At(2)]),
                Answer(0x008d_80e0, &[Bits(0x1000)]),
                Answer(0x009e_e040, &[Bits(0x1000)]),
                Answer(0x0084_d030, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Region(2, 0x94),
                Set32(Member(2, 0x90), Bits(0x0020_d8b8)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x4000_8004)),
                Slot(0, 0x27c, &[At(2)]),
                Answer(0x008d_80e0, &[Bits(0x1000)]),
                Answer(0x009e_e040, &[Bits(0x1000)]),
                Slot(0, 0x11c, &[Zero]),
                Answer(0x009e_e0a0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0x94),
                Region(1, 4),
                Set32(Member(2, 0x90), Bits(0x0020_d8b8)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x4000_8004)),
                Slot(0, 0x27c, &[At(2)]),
                Answer(0x008d_80e0, &[Bits(0x1000)]),
                Answer(0x009e_e040, &[Bits(0x1000)]),
                Slot(0, 0x11c, &[Bits(0x80)]),
                Slot(1, 0x288, &[Sample(10)]),
                Answer(0x0093_44a0, &[Bits(0x0040_0000), Zero]),
                Slot(0, 0x118, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0x94),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(2, 0x90), Bits(0x0020_d8b8)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x4000_8004)),
                Slot(0, 0x27c, &[At(2)]),
                Answer(0x008d_80e0, &[At(3)]),
                Answer(0x009e_e040, &[Bits(0x3431_0000)]),
                Slot(0, 0x11c, &[Bits(0x80)]),
                Slot(1, 0x288, &[Sample(10)]),
                Answer(0x0093_44a0, &[Bits(0x0040_0000), Bits(0x0040_0000)]),
                Slot(3, 0x288, &[Sample(13)]),
                Slot(0, 0x118, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_query_reference_get_scale_paths() {
    Diff::new(
        entry!(0x0094_ca50, actor_state::playercharacter_query_reference_get_scale(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Prefix(0, 0x88),
                Set32(Global(0x011d_ea3c), Sample(3)),
                SlotAt(Before(0, 0x88), 128, 0x380, &[Sample(1)]),
                Answer(0x0056_7400, &[Sample(2)]),
                Answer(0x009a_60e0, &[Zero]),
                Answer(0x0070_3350, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(5, 4),
                Prefix(0, 0x88),
                Set32(Global(0x011d_ea3c), Sample(3)),
                SlotAt(Before(0, 0x88), 128, 0x380, &[Sample(1)]),
                Answer(0x0056_7400, &[Sample(2)]),
                Answer(0x009a_60e0, &[Bits(0x3435_0000)]),
                Slot(5, 0x19c, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_add_4_to_address_paths() {
    Diff::new(entry!(
        0x0095_e5f0,
        actor_state::playercharacter_invoke_add_4_to_address(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x37c, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x37c, &[Bits(0x0020_0000), Sample(2)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 8),
                Region(6, 4),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Slot(0, 0x37c, &[Bits(0x0020_0000), Sample(2)]),
                Answer(0x0071_7e50, &[At(3)]),
                Slot(0, 0x3e4, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_clear_paths() {
    Diff::new(entry!(0x0096_2190, actor_state::playercharacter_clear(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x7c5),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Answer(0x0097_1c30, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x7c5),
                    Region(2, 8),
                    Region(4, 4),
                    Region(7, 8),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(2, 4), At(7)),
                    Set32(Member(7, 0), Zero),
                    Set32(Member(7, 4), Zero),
                    Answer(0x0097_1c30, &[At(2)]),
                    Slot(4, 0x100, &[Zero]),
                    Answer(0x0047_0470, &[Sample(12)]),
                    Answer(0x0047_02f0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x7c5),
                    Region(2, 8),
                    Region(4, 4),
                    Region(7, 8),
                    Region(8, 4),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(2, 4), At(7)),
                    Set32(Member(7, 0), At(8)),
                    Set32(Member(7, 4), Zero),
                    Answer(0x0097_1c30, &[At(2)]),
                    Slot(4, 0x100, &[Zero]),
                    Slot(8, 0x100, &[Bits(0x80)]),
                    Slot(8, 0x304, &[Zero]),
                    Answer(0x0047_0470, &[Sample(12)]),
                    Answer(0x0047_02f0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x7c5),
                    Region(2, 8),
                    Region(4, 4),
                    Region(7, 4),
                    Region(8, 4),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(2, 4), At(7)),
                    Set32(Member(7, 0), At(8)),
                    Answer(0x0097_1c30, &[At(2)]),
                    Slot(4, 0x100, &[Zero]),
                    Slot(8, 0x100, &[Bits(0x80)]),
                    Slot(8, 0x304, &[Bits(0x80)]),
                    Answer(0x0047_0470, &[Sample(12)]),
                    Answer(0x0047_02f0, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatmanager_get_slot_paths() {
    Diff::new(entry!(0x0099_3a00, actor_state::combatmanager_get_slot(Ptr, u32, Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), Zero),
                    Slot(0, 4, &[Bits(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 8),
                    Region(12, 0x10),
                    Region(2, 8),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(12)),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_invoke_record_paths() {
    Diff::new(entry!(
        0x009b_0d70,
        actor_state::explosion_invoke_record(Ptr, Ptr, f32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(0x0080_9059)])],
            &[
                Arguments(&[Zero, At(1), Bits(0x0080_9059)]),
                Region(1, 0x6c),
                Set32(Member(1, 0x68), Zero),
            ],
            &[
                Arguments(&[Zero, At(1), Bits(0x0080_9059)]),
                Region(1, 0x6c),
                Region(4, 4),
                Set32(Member(1, 0x68), Bits(0x0008_0000)),
                Set32(Member(4, 0), Bits(0x4000_9058)),
                Answer(0x0040_3e20, &[At(4)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x0080_9059)]),
                Region(1, 0x6c),
                Region(4, 4),
                Region(0, 4),
                Region(6, 0xc),
                Region(3, 4),
                Set32(Member(1, 0x68), At(3)),
                Set32(Member(4, 0), Bits(0xc000_9058)),
                Answer(0x0040_3e20, &[At(4)]),
                Slot(0, 0x1f4, &[At(6)]),
                Slot(3, 0x418, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn detailedactorpathhandler_query_dword_at_18_paths() {
    Diff::new(
        entry!(0x009e_55e0, actor_state::detailedactorpathhandler_query_dword_at_18(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Region(5, 0x14),
                Set32(Member(0, 0x68), At(1)),
                Set32(Global(0x011a_3ff4), At(5)),
                Set32(Member(5, 0x10), Zero),
                Slot(1, 0x27c, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Slot(1, 0x280, &[Bits(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x68), At(1)),
                Slot(1, 0x27c, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Region(5, 0x14),
                Set32(Member(0, 0x68), At(1)),
                Set32(Global(0x011a_3ff4), At(5)),
                Set32(Member(5, 0x10), Bits(6)),
                Slot(1, 0x27c, &[Bits(0x2000_0000)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Slot(1, 0x280, &[Bits(4)]),
                Slot(1, 0x128, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Region(5, 0x14),
                Region(7, 4),
                Set32(Member(0, 0x68), At(1)),
                Set32(Global(0x011a_3ff4), At(5)),
                Set32(Member(5, 0x10), Bits(6)),
                Slot(1, 0x27c, &[Bits(0x2000_0000)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Slot(1, 0x280, &[Bits(4)]),
                Slot(1, 0x128, &[At(7)]),
                Slot(7, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Region(5, 0x14),
                Region(7, 4),
                Set32(Member(0, 0x68), At(1)),
                Set32(Global(0x011a_3ff4), At(5)),
                Set32(Member(5, 0x10), Bits(6)),
                Slot(1, 0x27c, &[Bits(0x2000_0000)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Slot(1, 0x280, &[Bits(4)]),
                Slot(1, 0x128, &[At(7)]),
                Slot(7, 0x100, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_actor_path_handler_compute_approximate_location_paths() {
    Diff::new(entry!(0x009e_b120, actor_state::virtual_actor_path_handler_compute_approximate_location(Ptr, u32, u32) -> u32)).family(&AI).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2)]), Region(0,8), Region(3,4), Region(4,0xc), Region(1,0xc), Set32(Member(0,4),At(3)), Slot(3,0x1f4, &[At(4)])]], false).run().assert_same();
}

#[test]
fn virtual_actor_path_handler_get_next_node_location_paths() {
    Diff::new(entry!(0x009e_b160, actor_state::virtual_actor_path_handler_get_next_node_location(Ptr, u32) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x10), Region(4,4), Region(5,0xc), Region(1,0xc), Set32(Member(0,4),At(4)), Answer(0x008b_6800, &[Zero]), Slot(4,0x1f4, &[At(5)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x18), Set32(Member(0,0x14),Zero), Answer(0x008b_6800, &[Bits(2)]), Answer(0x005a_4320, &[Zero]), Answer(0x009d_db30, &[Sample(15)]), Answer(0x0071_7e50, &[Sample(16)]), Answer(0x005c_3420, &[Sample(17)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x18), Set32(Member(0,0x14),Bits(0xffff_fffd)), Answer(0x008b_6800, &[Bits(2)]), Answer(0x005a_4320, &[Bits(u32::MAX)]), Answer(0x006e_78b0, &[Sample(14)]), Answer(0x0071_7e50, &[Sample(16)]), Answer(0x005c_3420, &[Sample(17)])]], false).run().assert_same();
}

#[test]
fn patrol_actor_package_data_init_load_game_paths() {
    Diff::new(entry!(
        0x009f_3610,
        actor_state::patrol_actor_package_data_init_load_game(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x28),
                Region(1, 4),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Slot(1, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x28),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Bits(2)),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xf637_e681), Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(7), Sample(14)]),
                Slot(1, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Bits(0x0100_0000)),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Bits(1)),
                Set8(Member(0, 0x2c), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(0x0400_0001)]),
                Answer(0x009f_30d0, &[Bits(1)]),
                Answer(0x0076_b610, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x2c), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(0x0400_0001)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Bits(1)]),
                Answer(0x0076_b610, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Region(16, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x2c), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[At(16)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Zero]),
                Slot(16, 0x1f4, &[Sample(22)]),
                Answer(0x009f_31c0, &[Sample(23)]),
                Answer(0x0076_b610, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Region(16, 4),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[At(16)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Zero]),
                Slot(16, 0x1f4, &[Sample(22)]),
                Answer(0x009f_31c0, &[Sample(23)]),
                Answer(0x0076_b610, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Region(26, 0x14),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Bits(5)),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x2c), Bits(0x80)),
                Set32(Member(0, 0x20), At(26)),
                Set32(Member(26, 0x10), Zero),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(0x3440_0000)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Bits(0x20)]),
                Answer(0x0076_b610, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Region(26, 0x14),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Bits(5)),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x2c), Bits(0x80)),
                Set32(Member(0, 0x20), At(26)),
                Set32(Member(26, 0x10), Bits(0x0002_0000)),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(0x3440_0000)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Bits(0x20)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x005d_43c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x38),
                Region(3, 4),
                Region(10, 4),
                Region(1, 4),
                Region(26, 0x14),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x34), Bits(5)),
                Set32(Member(10, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x0200_0000)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x2c), Bits(0x80)),
                Set32(Member(0, 0x20), At(26)),
                Set32(Member(26, 0x10), Bits(0x0002_0000)),
                Answer(0x006a_7ad0, &[At(3), At(10)]),
                Answer(0x009a_4320, &[Sample(9)]),
                Answer(0x0048_39c0, &[Sample(12)]),
                Answer(0x00ec_43fb, &[Bits(0xff9d_0fd9)]),
                Answer(0x0056_4db0, &[Sample(14)]),
                Slot(1, 0xc, &[Bits(0x3440_0000)]),
                Answer(0x0067_5920, &[Sample(20)]),
                Answer(0x009f_30d0, &[Bits(0x20)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x005d_43c0, &[Bits(0x0080_0000)]),
                Answer(0x0042_f300, &[Sample(29)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_gun_wobble_paths() {
    Diff::new(entry!(0x008d_6a80, actor_state::clear_gun_wobble(u32, u32)))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x011e_00e4), Zero),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x011e_00e4), Bits(1)),
                    Answer(0x004a_ae30, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x011e_00e4), Bits(1)),
                    Answer(0x004a_ae30, &[Bits(1)]),
                    Answer(0x0068_38b0, &[Sample(4)]),
                    Answer(0x0065_3270, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x011e_00e4), Bits(1)),
                    Answer(0x004a_ae30, &[Bits(1)]),
                    Answer(0x0068_38b0, &[Sample(4)]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x004f_0110, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn highprocess_get_groups_to_help_list_paths() {
    Diff::new(
        entry!(0x008f_5410, actor_state::highprocess_get_groups_to_help_list(Ptr, u32) -> bool),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_fd84), Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x284),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(0, 0x27c), At(2)),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 0x280), At(4)),
                Set32(Member(4, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x284),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(0, 0x27c), At(2)),
                Set32(Member(2, 4), Bits(1)),
                Set32(Member(0, 0x280), At(4)),
                Set32(Member(4, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_check_target_combat_detection_state_paths() {
    Diff::new(entry!(0x008f_fc30, actor_state::high_process_check_target_combat_detection_state(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(1)), Answer(0x008a_16b0, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(1)), Answer(0x008a_16b0, &[Bits(0x0004_0000)]), Answer(0x008b_c700, &[Sample(7)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(2)), Answer(0x008a_16b0, &[Zero])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(2)), Answer(0x008a_16b0, &[Bits(1)]), Answer(0x008b_c700, &[Zero]), Answer(0x008c_1680, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(2)), Answer(0x008a_16b0, &[Bits(1)]), Answer(0x008b_c700, &[Bits(1)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Zero), Answer(0x008a_16b0, &[Sample(5)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set32(Global(0x011a_3788),Bits(3)), Answer(0x005b_5e40, &[Sample(11)])]], false).run().assert_same();
}

#[test]
fn high_process_should_run_combat_detection_event_check_paths() {
    Diff::new(entry!(0x008f_fdc0, actor_state::high_process_should_run_combat_detection_event_check(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set8(Global(0x011a_378d),Zero)], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x3dc), Set32(Member(0,0x3d8),Bits(1)), Set8(Global(0x011a_378d),Bits(1)), Answer(0x008f_fc30, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn high_process_should_run_player_detection_paths() {
    Diff::new(
        entry!(0x008f_fe10, actor_state::high_process_should_run_player_detection(Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x0049_3bb0, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3dc),
                Set32(Member(0, 0x3d8), Bits(1)),
                Set8(Global(0x011a_378e), Sample(4)),
                Answer(0x0049_3bb0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_is_avoid_area_in_avoid_pathing_list_paths() {
    Diff::new(entry!(0x0090_40f0, actor_state::high_process_is_avoid_area_in_avoid_pathing_list(Ptr, Ptr) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Region(2,4), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Set32(Member(0,0x44c),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Region(2,8), Region(3,0x34), Region(4,4), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),At(3)), Set32(Member(2,4),At(4)), Set32(Member(3,0x30),Zero), Set32(Member(4,0),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Region(2,8), Region(3,0x34), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),At(3)), Set32(Member(2,4),Zero), Set32(Member(3,0x30),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Region(2,8), Region(3,0x34), Region(4,8), Region(6,0x34), Region(7,4), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),At(3)), Set32(Member(2,4),At(4)), Set32(Member(3,0x30),Zero), Set32(Member(4,0),At(6)), Set32(Member(4,4),At(7)), Set32(Member(6,0x30),Zero), Set32(Member(7,0),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x450), Region(2,8), Region(3,0x34), Region(4,8), Region(6,0x34), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),At(3)), Set32(Member(2,4),At(4)), Set32(Member(3,0x30),Zero), Set32(Member(4,0),At(6)), Set32(Member(4,4),Zero), Set32(Member(6,0x30),Zero)], &[Arguments(&[At(0), Zero]), Region(0,0x450), Region(2,8), Region(3,0x34), Region(4,8), Region(6,0x34), Region(7,4), Set32(Member(0,0x44c),At(2)), Set32(Member(2,0),At(3)), Set32(Member(2,4),At(4)), Set32(Member(3,0x30),Bits(0x0008_0000)), Set32(Member(4,0),At(6)), Set32(Member(4,4),At(7)), Set32(Member(6,0x30),Zero), Set32(Member(7,0),Bits(0x4000_0000))]], false).run().assert_same();
}

#[test]
fn high_process_remove_avoid_pathing_node_paths() {
    Diff::new(entry!(
        0x0090_4220,
        actor_state::high_process_remove_avoid_pathing_node(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x450),
                Region(2, 4),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x450),
                Set32(Member(0, 0x44c), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x450),
                Region(2, 8),
                Region(3, 0x34),
                Region(7, 4),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x450),
                Region(2, 8),
                Region(3, 0x34),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(2, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x450),
                Region(2, 8),
                Region(3, 0x34),
                Region(7, 8),
                Region(8, 0x34),
                Region(12, 4),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(8, 0x30), Zero),
                Set32(Member(7, 4), At(12)),
                Set32(Member(12, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x401)]),
                Region(0, 0x450),
                Region(2, 8),
                Region(3, 0x34),
                Region(7, 8),
                Region(8, 0x34),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(8, 0x30), Zero),
                Set32(Member(7, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x450),
                Region(2, 8),
                Region(3, 0x34),
                Region(7, 4),
                Region(8, 0x34),
                Set32(Member(0, 0x44c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0x30), Bits(0x0040_0000)),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(8, 0x30), Zero),
                Answer(0x0090_5330, &[Sample(10)]),
                Answer(0x0040_1030, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_update_operator_new_paths() {
    Diff::new(entry!(
        0x0090_5820,
        actor_state::highprocess_update_operator_new(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0047_0440, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Bits(0x8000_0000)),
                Answer(0x0040_1000, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_should_check_flare_paths() {
    Diff::new(
        entry!(0x0092_92e0, actor_state::middle_high_process_should_check_flare(Ptr, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x188),
                Set8(Member(0, 0x180), Bits(1)),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x188),
                Set8(Member(0, 0x180), Zero),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x188),
                Region(1, 8),
                Set8(Member(0, 0x180), Bits(1)),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x007d_f1d0, &[Sample(7)]),
                Answer(0x0040_df90, &[Sample(8)]),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x188),
                Region(1, 8),
                Region(5, 8),
                Set8(Member(0, 0x180), Bits(1)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x007d_f1d0, &[Sample(7)]),
                Answer(0x0040_df90, &[Sample(8)]),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x188),
                Region(1, 8),
                Region(5, 8),
                Region(9, 8),
                Set8(Member(0, 0x180), Bits(1)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(5, 4), At(9)),
                Set32(Member(5, 0), Zero),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x007d_f1d0, &[Sample(7), Sample(11)]),
                Answer(0x0040_df90, &[Sample(8), Sample(12)]),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x188),
                Region(1, 8),
                Region(5, 8),
                Set8(Member(0, 0x180), Bits(1)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Bits(0x8000_0000)),
                Answer(0x007d_f1d0, &[Sample(7), Sample(11)]),
                Answer(0x0040_df90, &[Sample(8), Sample(12)]),
                Answer(0x0092_9390, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_is_target_perceived_and_hostile_paths() {
    Diff::new(entry!(0x0093_dee0, actor_state::player_character_is_target_perceived_and_hostile(Ptr, u32) -> u8)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,0xd4c), Set32(Member(0,0xd48),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0xd4c), Region(2,8), Region(3,4), Region(6,4), Set32(Member(0,0xd48),At(2)), Set32(Member(2,0),At(3)), Set32(Member(3,0),Zero), Set32(Member(2,4),At(6)), Set32(Member(6,0),Zero)], &[Arguments(&[At(0), Zero]), Region(0,0xd4c), Region(2,8), Region(3,4), Region(6,4), Region(7,5), Set32(Member(0,0xd48),At(2)), Set32(Member(2,0),At(3)), Set32(Member(3,0),Bits(0x8000)), Set32(Member(2,4),At(6)), Set32(Member(6,0),At(7)), Set32(Member(7,0),Zero)]], false).run().assert_same();
}

#[test]
fn playercharacter_invoke_mask_paths() {
    Diff::new(entry!(
        0x0095_20f0,
        actor_state::playercharacter_invoke_mask(Ptr, u16, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x8000), Sample(2)]),
                Answer(0x005f_2440, &[Bits(0xff)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x005f_2440, &[Bits(0xff)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Bits(1)),
                Set32(Global(0x0119_7804), Sample(7)),
                Answer(0x005f_2440, &[Bits(1), Zero]),
                Answer(0x0095_0a60, &[Sample(4), Sample(6)]),
                Answer(0x0049_1040, &[Sample(8)]),
                Answer(0x0049_5da0, &[Zero]),
                Answer(0x0049_4710, &[Zero]),
                Answer(0x005f_2720, &[Zero]),
                Answer(0x008a_1710, &[Sample(15)]),
                Answer(0x0089_7910, &[Sample(16)]),
                Answer(0x005f_2750, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1), Zero]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Zero]),
                Answer(0x005f_2720, &[Zero]),
                Answer(0x008a_1710, &[Sample(15)]),
                Answer(0x0089_7910, &[Sample(16)]),
                Answer(0x005f_2750, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Bits(0x80)),
                Set32(Global(0x0119_7804), Sample(7)),
                Answer(0x005f_2440, &[Bits(1)]),
                Answer(0x0095_0a60, &[Sample(4), Sample(6)]),
                Answer(0x0049_1040, &[Sample(8)]),
                Answer(0x0049_5da0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1)]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Bits(1)]),
                Answer(0x0049_4740, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1), Zero]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Zero, Zero]),
                Answer(0x005f_2720, &[Bits(1)]),
                Answer(0x008a_1710, &[Sample(15)]),
                Answer(0x0089_7910, &[Sample(16)]),
                Answer(0x005f_2750, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1)]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Zero, Bits(1)]),
                Answer(0x005f_2720, &[Bits(1)]),
                Answer(0x0049_4740, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1), Bits(1)]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Zero, Zero]),
                Answer(0x005f_2720, &[Bits(1)]),
                Answer(0x008a_1710, &[Sample(15)]),
                Answer(0x0089_7910, &[Sample(16)]),
                Answer(0x0049_4740, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set8(Global(0x0119_7800), Zero),
                Answer(0x005f_2440, &[Bits(1), Zero, Zero]),
                Answer(0x0095_0a60, &[Sample(4)]),
                Answer(0x0049_4710, &[Zero]),
                Answer(0x005f_2720, &[Zero]),
                Answer(0x008a_1710, &[Sample(15)]),
                Answer(0x0089_7910, &[Sample(16)]),
                Answer(0x005f_2750, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_test_frame_bytes_paths() {
    Diff::new(
        entry!(0x0095_2830, actor_state::playercharacter_test_frame_bytes(Ptr, u32, u8, u32) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero, Sample(3)])],
            &[
                Arguments(&[Sample(0), Bits(0x10), Zero, Sample(3)]),
                Answer(0x0046_4e30, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x10), Zero, Sample(3)]),
                Region(4, 8),
                Region(6, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x0046_4e30, &[At(4)]),
                Answer(0x005a_e3d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x10), Zero, Sample(3)]),
                Region(4, 8),
                Region(6, 4),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Answer(0x0046_4e30, &[At(4)]),
                Answer(0x005a_e3d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0040_0000), Zero, Sample(3)]),
                Region(4, 8),
                Region(6, 4),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(6)),
                Set32(Member(6, 0), Bits(0x0040_0000)),
                Answer(0x0046_4e30, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0040_0000), Bits(1), Sample(3)]),
                Region(4, 8),
                Region(6, 4),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Answer(0x0046_4e30, &[At(4), Sample(10)]),
                Answer(0x005a_e3d0, &[Sample(9)]),
                Answer(0x0061_a5a0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_add_quest_stage_item_paths() {
    Diff::new(
        entry!(0x0095_28c0, actor_state::player_character_add_quest_stage_item(Ptr, u32) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x40)]),
                Region(2, 4),
                Set32(Member(2, 0), Zero),
                Answer(0x0060_da90, &[At(2)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x40)]),
                Answer(0x0060_da90, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0060_da90, &[At(2)]),
                Answer(0x005e_3fa0, &[Sample(5), Bits(1), Bits(1)]),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(2, 0), Bits(0xa)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0060_da90, &[At(2)]),
                Answer(0x005e_3fa0, &[Bits(1), Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), Bits(0x3434_0000)),
                Answer(0x0060_da90, &[At(2)]),
                Answer(0x005e_3fa0, &[Sample(5)]),
                Answer(0x0060_d5e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x12)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(4, 4), Zero),
                Answer(0x0060_da90, &[At(2)]),
                Answer(
                    0x005e_3fa0,
                    &[Bits(1), Bits(0x2000_0001), Sample(11), Bits(1), Zero],
                ),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x12)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(4, 4), Zero),
                Answer(0x0060_da90, &[At(2)]),
                Answer(
                    0x005e_3fa0,
                    &[Bits(1), Bits(0x2000_0001), Sample(11), Bits(1), Zero],
                ),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Bits(1)]),
                Answer(0x0060_fd70, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x12)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(4, 4), Zero),
                Set32(Global(0x011d_ea3c), Sample(20)),
                Answer(0x0060_da90, &[At(2)]),
                Answer(
                    0x005e_3fa0,
                    &[
                        Bits(0x2001),
                        Bits(0x2000_0001),
                        Sample(11),
                        Bits(1),
                        Zero,
                        Zero,
                    ],
                ),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Bits(1)]),
                Answer(0x0060_fd70, &[Bits(1)]),
                Answer(0x0070_6f30, &[Sample(18)]),
                Answer(0x005c_bb50, &[Zero]),
                Answer(0x004f_d380, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x12)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(4, 4), Zero),
                Set32(Global(0x011d_ea3c), Sample(20)),
                Answer(0x0060_da90, &[At(2)]),
                Answer(
                    0x005e_3fa0,
                    &[
                        Bits(0x2001),
                        Bits(0x2000_0001),
                        Sample(11),
                        Bits(1),
                        Zero,
                        Bits(1),
                    ],
                ),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Bits(1)]),
                Answer(0x0060_fd70, &[Bits(1)]),
                Answer(0x0070_6f30, &[Sample(18)]),
                Answer(0x005c_bb50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x12)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(4, 4), Zero),
                Set32(Global(0x011d_ea3c), Sample(20)),
                Answer(0x0060_da90, &[At(2)]),
                Answer(
                    0x005e_3fa0,
                    &[
                        Bits(0x2001),
                        Bits(0x2000_0001),
                        Sample(11),
                        Bits(1),
                        Zero,
                        Zero,
                    ],
                ),
                Answer(0x0060_d5e0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(15)]),
                Answer(0x005a_c740, &[Bits(1)]),
                Answer(0x0060_fd70, &[Bits(1)]),
                Answer(0x0070_6f30, &[Sample(18)]),
                Answer(0x005c_bb50, &[Zero]),
                Answer(0x004f_d380, &[Bits(0x0001_0000), Sample(23)]),
                Answer(0x0060_c9c0, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0095_2a20,
        actor_state::playercharacter_update_frame_bytes(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[Zero]),
                Answer(0x0044_edb0, &[Zero, Sample(10), Sample(12), Zero]),
                Answer(0x005d_43e0, &[Bits(1), At(13)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 8),
                Region(6, 4),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2)]),
                Answer(0x0044_edb0, &[Zero, Bits(1), Sample(10), Sample(12), Zero]),
                Answer(0x005d_43e0, &[Bits(1), At(13)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 4),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1000_0001)),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2)]),
                Answer(0x0044_edb0, &[Zero, Bits(1), Sample(10), Sample(12), Zero]),
                Answer(0x005d_43e0, &[Bits(1), At(13)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 8),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1020_0001)),
                Set32(Member(6, 4), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2)]),
                Answer(0x0044_edb0, &[Zero, Zero, Sample(10), Sample(12), Zero]),
                Answer(0x005d_43e0, &[Bits(1), At(13)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1020_0001)),
                Set32(Member(6, 4), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2)]),
                Answer(0x0044_edb0, &[Zero, Zero, Sample(10), Zero]),
                Answer(0x005d_43e0, &[Zero]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 4),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1000_0001)),
                Set32(Member(13, 4), Bits(0x0400_0000)),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2)]),
                Answer(
                    0x0044_edb0,
                    &[Bits(0x0080_0000), Zero, Sample(10), Sample(12), Zero],
                ),
                Answer(0x005d_43e0, &[Bits(0x0040_0000), At(13)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 8),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1002_0001)),
                Set32(Member(6, 4), Zero),
                Set32(Member(13, 4), Bits(0x0400_0000)),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2), Sample(16)]),
                Answer(
                    0x0044_edb0,
                    &[Bits(0x0080_0000), Zero, Zero, Sample(10), Sample(12), Zero],
                ),
                Answer(0x005d_43e0, &[Bits(0x0040_0000), At(13)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
                Answer(0x005e_c500, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0001)]),
                Region(2, 8),
                Region(6, 8),
                Region(13, 8),
                Region(0, 0x6bc),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(0x1002_0001)),
                Set32(Member(6, 4), Zero),
                Set32(Member(13, 4), Bits(0x0400_0000)),
                Set32(Member(13, 0), Zero),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x0079_bc30, &[At(2), Sample(16)]),
                Answer(
                    0x0044_edb0,
                    &[
                        Bits(0x0080_0000),
                        Zero,
                        Zero,
                        Sample(10),
                        Sample(12),
                        Bits(0x0001_0000),
                    ],
                ),
                Answer(0x005d_43e0, &[Bits(0x0040_0000), At(13)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_can_execute_paths() {
    Diff::new(
        entry!(0x0097_9e90, actor_state::combat_action_can_execute(Ptr, u32, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0071_7e50, &[Zero]),
                Answer(0x0097_9f50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 4),
                Region(9, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0062_d990, &[At(9), Zero]),
                Answer(0x0097_9f50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 4),
                Region(9, 4),
                Region(10, 8),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Zero),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0062_d990, &[At(9), Zero]),
                Answer(0x009a_adc0, &[Bits(1)]),
                Answer(0x0097_9f50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 4),
                Region(9, 4),
                Region(10, 8),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Bits(u32::MAX)),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0062_d990, &[At(9), Zero]),
                Answer(0x009a_adc0, &[Bits(1)]),
                Answer(0x0097_9f50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 4),
                Region(9, 4),
                Region(10, 8),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Bits(u32::MAX)),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0062_d990, &[At(9)]),
                Answer(0x009a_adc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 4),
                Region(9, 4),
                Region(10, 8),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Bits(u32::MAX)),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0062_d990, &[At(9), Zero]),
                Answer(0x009a_adc0, &[Bits(0x80)]),
                Answer(0x0097_9f50, &[Bits(2)]),
                Answer(0x005e_3fc0, &[Sample(16)]),
                Answer(0x0097_9f70, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combataction_update_operator_new_paths() {
    Diff::new(entry!(
        0x0097_ab30,
        actor_state::combataction_update_operator_new(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Set32(Global(0x011f_13d4), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Set32(Global(0x011f_13d4), Bits(1)),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Set32(Global(0x011f_13d4), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0096_a2d0, &[Sample(4)]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_goal_is_active_paths() {
    Diff::new(entry!(0x0098_43b0, actor_state::combat_goal_is_active(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0071_7e50, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1)]),
                    Answer(0x0062_d990, &[At(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Region(10, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Member(10, 0), Bits(0x15)),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1), Bits(1)]),
                    Answer(0x0062_d990, &[At(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Region(10, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Member(10, 0), Bits(0x15)),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1), Zero]),
                    Answer(0x0062_d990, &[At(9), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Region(10, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Member(10, 0), Bits(0x815)),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1)]),
                    Answer(0x0062_d990, &[At(9), Zero]),
                    Answer(0x009a_adc0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Region(10, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Member(10, 0), Bits(0x16)),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1), Zero]),
                    Answer(0x0062_d990, &[At(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(3, 8),
                    Region(9, 4),
                    Region(10, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x16)),
                    Set32(Member(9, 0), At(10)),
                    Set32(Member(10, 0), Bits(0x0004_0016)),
                    Answer(0x0071_7e50, &[At(2)]),
                    Answer(0x0098_4470, &[Bits(1)]),
                    Answer(0x0062_d990, &[At(9)]),
                    Answer(0x009a_adc0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_cover_search_info_update_word_count_paths() {
    Diff::new(entry!(
        0x0099_7520,
        actor_state::combat_cover_search_info_update_word_count(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0099_75c0, &[Sample(2)])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x39),
                Region(0, 0x39),
                Answer(0x009a_3780, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_test_time_stamp_elapsed_paths() {
    Diff::new(
        entry!(0x0099_ab50, actor_state::combatstate_test_time_stamp_elapsed(Ptr, Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c8),
                Answer(0x0040_30b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c8),
                Set32(Global(0x0107_18b8), Bits(0x9000_0000)),
                Set32(Global(0x0107_18bc), Bits(0xe808_0210)),
                Answer(0x0040_30b0, &[Bits(0x0001_0000)]),
                Answer(0x0043_5e00, &[Bits(0x3f80_0240)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c8),
                Region(1, 0xc),
                Set32(Global(0x0107_18b8), Bits(0x9000_0000)),
                Set32(Global(0x0107_18bc), Bits(0x6808_0210)),
                Answer(0x0040_30b0, &[Bits(0x0001_0000)]),
                Answer(0x0043_5e00, &[Bits(0x3f80_0240)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_test_frame_bytes_paths() {
    Diff::new(entry!(0x0099_cb00, actor_state::combatstate_test_frame_bytes(u32, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0xc),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0xc),
                    Region(3, 0xc),
                    Region(8, 0xc),
                    Set32(Member(1, 8), Bits(0x8000_0000)),
                    Answer(0x006a_7af0, &[At(3), At(8)]),
                    Answer(0x0099_cc60, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn pathing_cover_location_test_operator_new_paths() {
    Diff::new(entry!(0x0099_e060, actor_state::pathing_cover_location_test_operator_new(Ptr, u32, u32, u32, f32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0xec), Answer(0x009a_0470, &[Sample(6), Sample(12)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x006d_3150, &[Bits(1)]), Answer(0x0097_ee20, &[Sample(10)]), Answer(0x0099_d030, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0xec), Answer(0x009a_0470, &[Sample(6), Sample(12)]), Answer(0x0040_1000, &[Zero]), Answer(0x0097_ee20, &[Sample(10)]), Answer(0x0099_d030, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0xec), Region(8,0x70), Answer(0x009a_0470, &[Sample(6)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x006d_3150, &[At(8)]), Answer(0x0097_ee20, &[Sample(10)]), Answer(0x0099_d030, &[Bits(2)]), Answer(0x006e_4570, &[Sample(13)]), Answer(0x006e_4740, &[Sample(15)]), Answer(0x006e_4430, &[Sample(17)])]], true).run().assert_same();
}

#[test]
fn update_list_remove_paths() {
    Diff::new(entry!(
        0x009a_a340,
        actor_state::update_list_remove(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Region(2, 4),
                Region(6, 4),
                Region(7, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0), Bits(1)),
                Answer(0x0062_d990, &[At(6)]),
                Answer(0x0090_5330, &[Sample(9)]),
                Answer(0x0040_1030, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Region(6, 4),
                Region(7, 4),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0), Bits(1)),
                Answer(0x0062_d990, &[At(6)]),
                Answer(0x0090_5330, &[Sample(9)]),
                Answer(0x0040_1030, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn test_node_next_paths() {
    Diff::new(entry!(0x009a_a3b0, actor_state::test_node_next(Ptr, u32, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Sample(2)])],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 4),
                    Region(5, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Set32(Member(5, 0), Bits(0x1000_0000)),
                    Answer(0x009a_a250, &[Zero, Bits(1)]),
                    Answer(0x0062_d990, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 4),
                    Region(5, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x009a_a250, &[Zero]),
                    Answer(0x0062_d990, &[At(5), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_node_next_2_paths() {
    Diff::new(entry!(0x009a_a410, actor_state::test_node_next_2(Ptr, u32, u32) -> bool))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1), Zero])],
                &[
                    Arguments(&[At(0), Zero, At(2)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(7, 4),
                    Region(8, 8),
                    Region(2, 4),
                    Set32(Member(0, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x0004_0000)),
                    Set32(Member(7, 0), At(8)),
                    Set32(Member(8, 0), Zero),
                    Answer(0x0062_d990, &[At(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Bits(0x3432_0000)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), At(3)),
                    Set32(Member(3, 0), Bits(0x0004_0000)),
                    Set32(Member(7, 0), Zero),
                    Answer(0x0062_d990, &[At(7), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_state_value_paths() {
    Diff::new(entry!(
        0x009a_ae10,
        actor_state::invoke_state_value(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Set8(Global(0x011a_55bc), Bits(1)),
                Answer(0x005b_d5c0, &[Sample(4)]),
                Answer(0x009a_ad00, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Set8(Global(0x011a_55bc), Zero),
                Answer(0x009a_ad00, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn fired_projectile_paths() {
    Diff::new(entry!(0x009d_33e0, actor_state::fired_projectile(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(1)),
                    Answer(0x0098_0070, &[Sample(4)]),
                    Answer(0x009d_32e0, &[Sample(5)]),
                    Answer(0x008d_7f40, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(2)),
                    Answer(0x0099_6de0, &[Sample(7)]),
                    Answer(0x008b_3ab0, &[Sample(8)]),
                    Answer(0x0099_6ea0, &[Sample(9)]),
                    Answer(0x0098_0070, &[Sample(10)]),
                    Answer(0x009d_3340, &[Sample(11)]),
                    Answer(0x008d_7f40, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn virtual_actor_path_handler_get_node_location_paths() {
    Diff::new(entry!(0x009e_b230, actor_state::virtual_actor_path_handler_get_node_location(Ptr, u32, u32) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero, Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0), Bits(0x8000_0000), Zero]), Region(0,0x10), Set32(Member(0,0xc),Bits(1)), Answer(0x005a_4320, &[Bits(1)])], &[Arguments(&[At(0), Bits(0x8000_0000), At(2)]), Region(0,0x10), Region(7,0xc), Region(2,0xc), Set32(Member(0,0xc),Bits(1)), Answer(0x005a_4320, &[Bits(0x8000_0001)]), Answer(0x006e_78b0, &[Sample(5)]), Answer(0x0071_7e50, &[Sample(6)]), Answer(0x005c_3420, &[At(7)])]], false).run().assert_same();
}

#[test]
fn alarmpackage_invoke_package_copy_paths() {
    Diff::new(entry!(
        0x009e_c780,
        actor_state::alarmpackage_invoke_package_copy(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0061_30e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(8, 4),
                Set32(Member(5, 0), Bits(0x40)),
                Set32(Member(5, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0061_30e0, &[At(5)]),
                Answer(0x005a_e3d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn alarm_package_save_game_paths() {
    Diff::new(entry!(
        0x009e_cec0,
        actor_state::alarm_package_save_game(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ff80), Sample(1)]),
                Answer(0x0086_5f20, &[Sample(2)]),
                Answer(0x0086_5ff0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x88),
                Region(3, 8),
                Region(8, 8),
                Set32(Member(0, 0x80), At(3)),
                Set32(Member(0, 0x84), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x0086_5f20, &[Sample(2)]),
                Answer(0x0097_2740, &[Sample(5)]),
                Answer(0x0086_5e50, &[Sample(6), Sample(7)]),
                Answer(0x0086_5ff0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_get_procedure_types_paths() {
    Diff::new(entry!(0x009f_4640, actor_state::sandboxpackage_get_procedure_types(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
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
                    Set32(Member(0, 8), Bits(0xc000_0001)),
                    Set32(Global(0x0109_35e0), Sample(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_package_update_package_copy_paths() {
    Diff::new(entry!(
        0x009f_7500,
        actor_state::tes_package_update_package_copy(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(3, 0xac),
                Region(0, 0xa0),
                Set32(Member(3, 0xa8), Bits(0x8000_0001)),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x009f_8b30, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(3, 0xac),
                Region(0, 0xa0),
                Set32(Member(3, 0xa8), Bits(2)),
                Answer(0x0067_3290, &[Sample(2)]),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x009f_8b30, &[Sample(21)]),
                Answer(
                    0x009f_8a80,
                    &[Sample(22), Sample(23), Sample(25), Sample(26)],
                ),
                Answer(0x009f_7630, &[Sample(24), Sample(27)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_query_allocate_paths() {
    Diff::new(entry!(0x009f_8570, actor_state::spectatorpackage_query_allocate(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Set32(Member(0, 0xa8), Bits(0x8000_0002)),
                    Answer(0x00aa_13e0, &[Bits(0x1000)]),
                    Answer(0x006e_3850, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Set32(Member(0, 0xa8), Bits(0x8000_0002)),
                    Answer(0x00aa_13e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Region(2, 0xc),
                    Set32(Member(0, 0xa8), Bits(2)),
                    Answer(0x00aa_13e0, &[Bits(0x1000)]),
                    Answer(0x006e_3850, &[At(2)]),
                    Answer(0x009f_8a80, &[Sample(4), Sample(9)]),
                    Answer(0x006e_3ad0, &[Sample(6), Sample(10)]),
                    Answer(0x006a_1400, &[Sample(7), Sample(11)]),
                    Answer(0x009f_6f30, &[Sample(8), Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_construct_paths() {
    Diff::new(entry!(0x0097_9bd0, actor_state::combat_action_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2c),
                Set32(Global(0x011a_4294), Sample(8)),
                Answer(0x0068_0890, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_location_initialize_word_count_paths() {
    Diff::new(entry!(
        0x0099_73a0,
        actor_state::combat_location_initialize_word_count(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x20), Region(0, 0x20)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_cover_location_update_count_paths() {
    Diff::new(entry!(
        0x0099_7480,
        actor_state::combat_cover_location_update_count(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x76),
            Region(0, 0x76),
            Answer(0x006e_4430, &[Sample(16)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn pathing_cover_location_pathing_cover_location_paths() {
    Diff::new(
        entry!(0x0099_aa80, actor_state::pathing_cover_location_pathing_cover_location(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x53),
            Region(1, 0x53),
            Answer(0x006d_cc40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_initialize_step_paths() {
    Diff::new(entry!(
        0x0099_e010,
        actor_state::combatstate_initialize_step(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0xec)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn detailedactorpathhandler_initialize_word_count_paths() {
    Diff::new(entry!(0x009e_6870, actor_state::detailedactorpathhandler_initialize_word_count(Ptr, Ptr, f32, f32, u32) -> Ptr)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]), Region(1,0xc), Region(0,0x24)]], true).run().assert_same();
}

#[test]
fn player_mover_revert_paths() {
    Diff::new(entry!(
        0x009e_a6a0,
        actor_state::player_mover_revert(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xa0),
            Set32(Global(0x011f_426c), Sample(3)),
            Set32(Global(0x011f_4270), Sample(5)),
            Set32(Global(0x011f_4274), Sample(7)),
            Set32(Global(0x0101_2054), Sample(10)),
            Answer(0x009d_fb80, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn spectator_package_spectator_package_paths() {
    Diff::new(entry!(0x009f_72f0, actor_state::spectator_package_spectator_package(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa0),
                Set32(Global(0x011f_426c), Sample(3)),
                Set32(Global(0x011f_4270), Sample(5)),
                Set32(Global(0x011f_4274), Sample(7)),
                Answer(0x0067_07c0, &[Sample(1)]),
                Answer(0x009f_8ae0, &[Sample(9)]),
                Answer(0x0063_3c90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0098_4f60, &[Sample(16)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn spectatorpackage_initialize_paths() {
    Diff::new(entry!(0x009f_7630, actor_state::spectatorpackage_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2e),
                Region(0, 0x2e),
                Answer(0x006e_5cc0, &[Sample(28)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn spectatorpackage_initialize_event_center_paths() {
    Diff::new(
        entry!(0x009f_8300, actor_state::spectatorpackage_initialize_event_center(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xa0), Region(1, 0xc)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_get_name_paths() {
    Diff::new(entry!(0x0097_9e20, actor_state::combat_action_get_name(Ptr) -> u32))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011a_428c), Sample(2)),
                Answer(0x0059_bb30, &[Bits(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_get_cost_paths() {
    Diff::new(entry!(0x0097_9e40, actor_state::combat_action_get_cost(Ptr, u32, u32) -> f32))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011a_4290), Sample(4)),
                Answer(0x0059_bb30, &[Bits(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_move_get_debug_text_paths() {
    Diff::new(entry!(
        0x0097_c520,
        actor_state::combat_action_move_get_debug_text(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1)]),
            Set32(Global(0x011a_5704), Sample(4)),
            Answer(0x0097_9e20, &[Sample(5)]),
            Answer(0x0040_6d00, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_draw_weapon_get_debug_text_paths() {
    Diff::new(entry!(
        0x0097_c990,
        actor_state::combat_action_draw_weapon_get_debug_text(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1)]),
            Set32(Global(0x0118_a8ac), Sample(4)),
            Answer(0x0097_9e20, &[Sample(5)]),
            Answer(0x0040_6d00, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_get_action_table_paths() {
    Diff::new(entry!(0x0098_2070, actor_state::combatcontroller_get_action_table(i32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011f_1424), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroup_get_strategy_table_paths() {
    Diff::new(entry!(0x0098_e980, actor_state::combatgroup_get_strategy_table(i32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011f_18b8), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_stride_paths() {
    Diff::new(entry!(0x0098_fdd0, actor_state::get_stride(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Set32(Global(0x011a_4ed4), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_stride_2_paths() {
    Diff::new(entry!(0x0099_4a80, actor_state::get_stride_2(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011f_17a4), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatplanner_get_step_lists_paths() {
    Diff::new(entry!(0x0099_57f0, actor_state::combatplanner_get_step_lists(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011f_13d4), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_stride_3_paths() {
    Diff::new(entry!(0x009a_a120, actor_state::get_stride_3(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Global(0x011a_55b8), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_stride_4_paths() {
    Diff::new(entry!(0x009a_a140, actor_state::get_stride_4(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011a_55b8), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn middle_high_process_get_char_controller_save_size_paths() {
    Diff::new(entry!(0x0092_6350, actor_state::middle_high_process_get_char_controller_save_size(Ptr, u32) -> u16)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,4), Region(1,4), Set32(Global(0x011d_e45c),Sample(6)), Slot(0,0x28c, &[Bits(2)]), Slot(1,0x22c, &[Zero]), Answer(0x0062_1270, &[Bits(0x800)]), Slot(1,0x100, &[Zero]), Answer(0x008d_f040, &[Zero])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,4), Slot(0,0x28c, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(0,4), Region(1,4), Set32(Global(0x011d_e45c),Sample(6)), Slot(0,0x28c, &[Bits(4)]), Slot(1,0x22c, &[Zero]), Answer(0x0062_1270, &[Zero]), Slot(1,0x100, &[Zero]), Answer(0x008d_f040, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(0,4), Region(1,4), Set32(Global(0x011d_e45c),Sample(6)), Slot(0,0x28c, &[Bits(4)]), Slot(1,0x22c, &[Zero]), Answer(0x0062_1270, &[Zero]), Slot(1,0x100, &[Bits(1)]), Answer(0x008d_f040, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(0,4), Region(1,4), Set32(Global(0x011d_e45c),Sample(6)), Slot(0,0x28c, &[Bits(4)]), Slot(1,0x22c, &[Zero]), Answer(0x0062_1270, &[Zero]), Slot(1,0x100, &[Bits(1)]), Answer(0x008d_f040, &[Bits(0x80)])]], false).run().assert_same();
}

#[test]
fn middle_high_process_save_char_controller_paths() {
    Diff::new(entry!(
        0x0092_6490,
        actor_state::middle_high_process_save_char_controller(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Slot(0, 0x28c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Slot(0, 0x28c, &[Bits(8)]),
                Slot(1, 0x22c, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e45c), Sample(4)),
                Slot(0, 0x28c, &[Bits(8)]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x00ca_9600, &[Sample(5)]),
                Answer(
                    0x0085_79b0,
                    &[
                        Sample(6),
                        Sample(7),
                        Sample(9),
                        Sample(11),
                        Sample(12),
                        Sample(13),
                        Sample(15),
                        Sample(20),
                        Sample(21),
                    ],
                ),
                Answer(0x0062_1270, &[Bits(0x800)]),
                Answer(0x0081_2b00, &[Sample(10)]),
                Answer(0x0066_ca00, &[Sample(14)]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x008d_f040, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e45c), Sample(4)),
                Slot(0, 0x28c, &[Bits(8)]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x00ca_9600, &[Sample(5)]),
                Answer(
                    0x0085_79b0,
                    &[
                        Sample(6),
                        Sample(7),
                        Sample(9),
                        Sample(12),
                        Sample(13),
                        Sample(15),
                        Sample(20),
                        Sample(21),
                    ],
                ),
                Answer(0x0062_1270, &[Zero]),
                Answer(0x0066_ca00, &[Sample(14)]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x008d_f040, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e45c), Sample(4)),
                Slot(0, 0x28c, &[Bits(8)]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x00ca_9600, &[Sample(5)]),
                Answer(
                    0x0085_79b0,
                    &[
                        Sample(6),
                        Sample(7),
                        Sample(9),
                        Sample(12),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(18),
                        Sample(19),
                    ],
                ),
                Answer(0x0062_1270, &[Zero]),
                Answer(0x0066_ca00, &[Sample(14)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x008d_f040, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e45c), Sample(4)),
                Slot(0, 0x28c, &[Bits(8)]),
                Slot(1, 0x22c, &[Zero]),
                Answer(0x00ca_9600, &[Sample(5)]),
                Answer(
                    0x0085_79b0,
                    &[
                        Sample(6),
                        Sample(7),
                        Sample(9),
                        Sample(12),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(18),
                        Sample(19),
                        Sample(23),
                        Sample(24),
                    ],
                ),
                Answer(0x0062_1270, &[Zero]),
                Answer(0x0066_ca00, &[Sample(14)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_clear_furniture_paths() {
    Diff::new(entry!(
        0x0092_87e0,
        actor_state::middle_high_process_clear_furniture(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x145),
                Region(1, 4),
                Set32(Member(0, 0x140), Bits(1)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0056_8020, &[Sample(4)]),
                Slot(1, 0x1e4, &[Bits(1), Sample(6)]),
                Answer(0x0049_8910, &[Sample(7)]),
                Slot(0, 0x4c0, &[Sample(8)]),
                Answer(0x0092_c680, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Slot(0, 0x4c0, &[Sample(8)]),
                Answer(0x0092_c680, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x145),
                Region(1, 4),
                Set32(Member(0, 0x140), Bits(1)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0056_8020, &[Sample(4)]),
                Slot(1, 0x1e4, &[Zero]),
                Slot(0, 0x4c0, &[Sample(8)]),
                Answer(0x0092_c680, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x145),
                Region(1, 4),
                Set32(Member(0, 0x140), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x0056_8020, &[Sample(4)]),
                Slot(1, 0x1e4, &[Zero]),
                Slot(0, 0x4c0, &[Sample(8)]),
                Answer(0x0050_98c0, &[Sample(10)]),
                Answer(0x0092_c680, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_patrol_paths() {
    Diff::new(entry!(
        0x0092_acd0,
        actor_state::middle_high_process_process_patrol(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x008d_0430, &[Zero]),
                Slot(0, 0x284, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
                Answer(0x008d_0430, &[Bits(0x2000)]),
                Slot(1, 0x214, &[Bits(0x2000_0000)]),
                Answer(0x009f_3390, &[Bits(1)]),
                Slot(1, 0x418, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 4),
                Region(2, 8),
                Set32(Member(2, 4), Bits(3)),
                Answer(0x008d_0430, &[At(2)]),
                Slot(1, 0x214, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(2, 8),
                Region(0, 4),
                Set32(Member(2, 4), Zero),
                Answer(0x008d_0430, &[At(2)]),
                Slot(1, 0x214, &[Zero]),
                Slot(0, 0x854, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(2, 8),
                Region(0, 4),
                Set32(Member(2, 4), Bits(1)),
                Answer(0x008d_0430, &[At(2)]),
                Slot(1, 0x214, &[Zero]),
                Slot(0, 0x85c, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(2, 8),
                Region(0, 4),
                Set32(Member(2, 4), Bits(2)),
                Answer(0x008d_0430, &[At(2)]),
                Slot(1, 0x214, &[Zero]),
                Slot(0, 0x864, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_patrol_start_travel_to_next_ref_paths() {
    Diff::new(entry!(
        0x0092_ae20,
        actor_state::middle_high_process_process_patrol_start_travel_to_next_ref(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Answer(0x009f_3390, &[Zero]),
                Slot(0, 0x284, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(3, 0x24),
                Region(2, 8),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x011c_a248), Zero),
                Answer(0x009f_3390, &[At(3)]),
                Slot(0, 0x12c, &[Sample(5)]),
                Answer(0x006e_25d0, &[Sample(6)]),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0067_6280, &[Sample(8)]),
                Answer(0x0040_4010, &[Sample(9)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x006e_2420, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Slot(3, 0x1f4, &[Sample(16)]),
                Answer(0x008b_3880, &[Sample(17)]),
                Answer(0x008e_7c50, &[Sample(18)]),
                Answer(0x008b_3630, &[Sample(23)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
                Slot(0, 0x860, &[Sample(26)]),
                Answer(0x006e_2620, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(3, 0x24),
                Region(2, 8),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x011c_a248), Zero),
                Answer(0x009f_3390, &[At(3)]),
                Slot(0, 0x12c, &[Sample(5)]),
                Answer(0x006e_25d0, &[Sample(6)]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x006e_2420, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Slot(3, 0x1f4, &[Sample(16)]),
                Answer(0x008b_3880, &[Sample(17)]),
                Answer(0x008e_7c50, &[Sample(18)]),
                Answer(0x008b_3630, &[Sample(23)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
                Slot(0, 0x860, &[Sample(26)]),
                Answer(0x006e_2620, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(3, 0x24),
                Region(20, 0xc),
                Region(2, 8),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x0101_7b78), Sample(12)),
                Answer(0x009f_3390, &[At(3)]),
                Slot(0, 0x12c, &[Sample(5)]),
                Answer(0x006e_25d0, &[Sample(6)]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x006e_2420, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Slot(3, 0x1f4, &[Sample(16)]),
                Answer(0x008b_3880, &[Sample(17)]),
                Answer(0x008e_7c50, &[Sample(18)]),
                Answer(0x0043_0830, &[At(20)]),
                Answer(0x008e_7c20, &[Sample(22)]),
                Answer(0x008b_3630, &[Sample(23)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
                Slot(0, 0x860, &[Sample(26)]),
                Answer(0x006e_2620, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(3, 0x24),
                Region(20, 0xc),
                Region(2, 8),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x0101_7b78), Sample(12)),
                Answer(0x009f_3390, &[At(3)]),
                Slot(0, 0x12c, &[Sample(5)]),
                Answer(0x006e_25d0, &[Sample(6)]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x006e_2420, &[Sample(13)]),
                Answer(0x0057_5d70, &[Sample(14)]),
                Answer(0x008d_6f30, &[Sample(15)]),
                Slot(3, 0x1f4, &[Sample(16)]),
                Answer(0x008b_3880, &[Sample(17)]),
                Answer(0x008e_7c50, &[Sample(18)]),
                Answer(0x0043_0830, &[At(20)]),
                Answer(0x008e_7c20, &[Sample(22)]),
                Answer(0x008b_3630, &[Sample(23)]),
                Answer(0x008b_3bb0, &[Zero]),
                Answer(0x006e_2620, &[Sample(27)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_patrol_start_at_ref_behavior_paths() {
    Diff::new(entry!(
        0x0092_b460,
        actor_state::middle_high_process_process_patrol_start_at_ref_behavior(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(5, 0x24),
                Region(0, 0x19c),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x19c),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[Zero]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Sample(2)]),
                Region(5, 0x24),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Sample(2)]),
                Region(5, 0x24),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Bits(0x1000_0000)]),
                Answer(0x0092_b550, &[Zero]),
                Answer(0x008d_0430, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2)]),
                Region(5, 0x24),
                Region(1, 0x6c),
                Region(12, 4),
                Set32(Member(1, 0x68), At(12)),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Bits(0x1000_0000)]),
                Answer(0x0092_b550, &[Bits(0x8000_0000)]),
                Slot(12, 0x30c, &[Bits(1)]),
                Answer(0x008d_0430, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(5, 0x24),
                Region(1, 0x6c),
                Region(12, 4),
                Region(0, 4),
                Set32(Member(1, 0x68), At(12)),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Bits(0x1000_0000)]),
                Answer(0x0092_b550, &[Bits(0x8000_0000)]),
                Slot(12, 0x30c, &[Zero]),
                Slot(0, 0x2a4, &[Sample(14)]),
                Answer(0x008d_0430, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x3431_0000), Sample(2)]),
                Region(5, 0x24),
                Answer(0x0091_2960, &[Sample(3)]),
                Answer(0x008b_3d30, &[Sample(4)]),
                Answer(0x009f_3390, &[At(5)]),
                Answer(0x0040_1170, &[Bits(0x30)]),
                Answer(0x005d_43c0, &[Sample(9)]),
                Answer(0x0041_fe90, &[Bits(0x1000_0000)]),
                Answer(0x0092_b550, &[Zero]),
                Answer(0x008d_0430, &[Bits(1)]),
                Answer(0x005a_c1e0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_get_weapon_condition_paths() {
    Diff::new(
        entry!(0x0092_b9e0, actor_state::middle_high_process_get_weapon_condition(Ptr, u32) -> u32),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x118),
                Set32(Member(0, 0x114), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x118),
                Region(2, 0xc),
                Set32(Member(0, 0x114), At(2)),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Global(0x0101_ffa0), Sample(9)),
                Set32(Global(0x0101_ffa4), Sample(10)),
                Answer(0x004b_cdb0, &[Sample(4)]),
                Answer(0x0046_e8c0, &[Zero]),
                Answer(0x004e_4430, &[Sample(11)]),
                Answer(0x00ec_62c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x118),
                Region(2, 0xc),
                Set32(Member(0, 0x114), At(2)),
                Set32(Member(2, 8), Zero),
                Set32(Global(0x0101_ffa0), Sample(9)),
                Set32(Global(0x0101_ffa4), Sample(10)),
                Answer(0x004b_cdb0, &[Sample(4)]),
                Answer(0x004e_4430, &[Sample(11)]),
                Answer(0x00ec_62c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x118),
                Region(2, 0xc),
                Set32(Member(0, 0x114), At(2)),
                Set32(Member(2, 8), Bits(0x4000_0000)),
                Set32(Global(0x0101_ffa0), Sample(9)),
                Set32(Global(0x0101_ffa4), Sample(10)),
                Answer(0x004b_cdb0, &[Sample(4)]),
                Answer(0x0046_e8c0, &[Bits(0x80)]),
                Answer(0x0052_2c30, &[Sample(6)]),
                Answer(0x0041_81e0, &[Sample(7)]),
                Slot(0, 0x39c, &[Sample(8)]),
                Answer(0x004e_4430, &[Sample(11)]),
                Answer(0x00ec_62c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x118),
                Region(2, 0xc),
                Set32(Member(0, 0x114), At(2)),
                Set32(Member(2, 8), Bits(0x4000_0000)),
                Set32(Global(0x0101_ffa0), Sample(9)),
                Set32(Global(0x0101_ffa4), Sample(10)),
                Answer(0x004b_cdb0, &[Sample(4)]),
                Answer(0x0046_e8c0, &[Bits(0x80)]),
                Answer(0x0052_2c30, &[Sample(6)]),
                Answer(0x0041_81e0, &[Sample(7)]),
                Slot(0, 0x39c, &[Sample(8)]),
                Answer(0x004e_4430, &[Sample(11)]),
                Answer(0x00ec_62c0, &[Bits(0x1000_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_is_package_done_paths() {
    Diff::new(
        entry!(0x0092_bf80, actor_state::middle_high_process_is_package_done(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(6, 0x14),
                Set32(Global(0x011a_3ff4), At(6)),
                Set32(Member(6, 0x10), Zero),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(0xffff_fffd), Bits(1)]),
                Slot(0, 0x280, &[Bits(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(6, 0x14),
                Set32(Global(0x011a_3ff4), At(6)),
                Set32(Member(6, 0x10), Bits(0x36)),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(0xffff_fffd), Bits(1)]),
                Slot(0, 0x280, &[Bits(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_update_array_clear_paths() {
    Diff::new(entry!(
        0x0098_ebe0,
        actor_state::combatgroup_update_array_clear(Ptr, u32, u32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0084_54f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0072_ba80, &[Sample(15)]),
                Answer(0x0042_fb60, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x006f_3170, &[Zero]),
                Answer(0x0072_ba80, &[Sample(15)]),
                Answer(0x0042_fb60, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x006f_3170, &[Bits(1)]),
                Answer(0x0086_9600, &[Sample(7)]),
                Slot(0, 4, &[Sample(8)]),
                Answer(0x0042_fb60, &[Sample(10), Sample(12)]),
                Answer(0x0072_ba80, &[Sample(11)]),
                Answer(0x006a_8500, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_update_array_release_paths() {
    Diff::new(entry!(
        0x009f_6200,
        actor_state::sandboxpackage_update_array_release(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Zero]),
                Answer(0x0084_54f0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Answer(0x0072_ba80, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x009f_6460, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xe000_0000), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x4000_0000)),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Answer(0x009f_6540, &[Sample(8)]),
                Answer(0x009f_6460, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x4000_0000)),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x009f_6460, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x4000_0000)),
                Set32(Member(0, 8), Bits(0x8000_0002)),
                Answer(0x0072_ba80, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(5)),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0072_ba80, &[Sample(10)]),
                Answer(0x009f_6540, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_invoke_threat_info_list_paths() {
    Diff::new(entry!(
        0x009f_7f20,
        actor_state::spectatorpackage_invoke_threat_info_list(Ptr, Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0xac),
                Region(4, 8),
                Region(5, 4),
                Region(1, 0x6c),
                Region(7, 4),
                Set32(Member(0, 0xa8), Bits(1)),
                Set32(Member(4, 4), At(5)),
                Set32(Member(1, 0x68), At(7)),
                Answer(0x009f_8aa0, &[At(4)]),
                Slot(5, 0x100, &[Bits(1)]),
                Slot(7, 0x628, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Zero]),
                Region(1, 0x6c),
                Region(7, 4),
                Set32(Member(1, 0x68), At(7)),
                Slot(7, 0x644, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80)]),
                Region(0, 0xac),
                Region(4, 8),
                Region(1, 0x6c),
                Region(7, 4),
                Set32(Member(0, 0xa8), Bits(1)),
                Set32(Member(4, 4), Zero),
                Set32(Member(1, 0x68), At(7)),
                Answer(0x009f_8aa0, &[At(4)]),
                Slot(7, 0x644, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spectatorpackage_update_threats_construct_paths() {
    Diff::new(entry!(
        0x009f_8b30,
        actor_state::spectatorpackage_update_threats_construct(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Zero]),
                Answer(0x009f_8d00, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x009f_8de0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_000a), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0009)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x009f_9040, &[Sample(8)]),
                Answer(0x009f_8de0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x009f_8de0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xe960_8004), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0xe960_8004)),
                Set32(Member(0, 8), Bits(0xf860_8006)),
                Answer(0x009f_8f60, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xe960_8004), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0xe960_8004)),
                Set32(Member(0, 8), Bits(0xf860_8006)),
                Answer(0x009f_8f60, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x0200_0000)),
                Set32(Member(0, 8), Bits(0xf860_8006)),
                Answer(0x009f_8f60, &[Sample(10)]),
                Answer(0x009f_9040, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_add_attached_arrow_paths() {
    Diff::new(entry!(
        0x0092_93b0,
        actor_state::middle_high_process_add_attached_arrow(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1b0),
                Set32(Member(0, 0x1ac), Bits(1)),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1b0),
                Set32(Member(0, 0x1ac), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0096_a2d0, &[Sample(4)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1b0),
                Set32(Member(0, 0x1ac), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1b0),
                Set32(Member(0, 0x1ac), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_remove_attached_arrow_paths() {
    Diff::new(entry!(
        0x0092_9470,
        actor_state::middle_high_process_remove_attached_arrow(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1b0),
                Set32(Member(0, 0x1ac), Bits(1)),
                Answer(0x0090_5330, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_creature_lip_synch_anim_paths() {
    Diff::new(entry!(
        0x0092_c2e0,
        actor_state::middle_high_process_set_creature_lip_synch_anim(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a4),
                Set32(Member(0, 0x1a0), Bits(1)),
                Answer(0x004d_5850, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a4),
                Set32(Member(0, 0x1a0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifier_list_adjust_modifier_paths() {
    Diff::new(entry!(
        0x0093_7480,
        actor_state::modifier_list_adjust_modifier(Ptr, u8, f32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Bits(0x7fb4_1b00), Sample(3)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x2000_0001)),
                Answer(0x0093_7760, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0093_7380, &[Sample(10)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Bits(0x7fb4_1b00), Sample(3)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x2000_0001)),
                Answer(0x0093_7760, &[Bits(0x0020_0000)]),
                Answer(0x006b_9130, &[Sample(11), Bits(0xff80_0001)]),
                Answer(0x0093_7810, &[Sample(12)]),
                Answer(0x004f_5d90, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x4076_09c8), Sample(3)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x400e_c139)),
                Set8(Member(0, 8), Zero),
                Answer(0x0093_7760, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x4076_09c8), Sample(3)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x400e_c139)),
                Set8(Member(0, 8), Bits(0x40)),
                Answer(0x0093_7760, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x0200_0000)]),
                Answer(0x0093_75b0, &[Sample(9)]),
                Answer(0x0093_7380, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x3fe0_51d1), Sample(3)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Bits(0x6000_0000)),
                Set32(Global(0x0101_2064), Bits(0xc7e0_0008)),
                Set8(Member(0, 8), Zero),
                Answer(0x0093_7760, &[Bits(0x8000_0000)]),
                Answer(0x006b_9130, &[Sample(11), Bits(0xff00_0043)]),
                Answer(0x0093_7810, &[Sample(12)]),
                Answer(0x004f_5d90, &[Sample(13)]),
                Answer(0x0093_7400, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_invoke_modifier_set_value_paths() {
    Diff::new(entry!(
        0x0093_75e0,
        actor_state::modifierlist_invoke_modifier_set_value(Ptr, u8, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Bits(0x8000)]),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x0040_0010)),
                Answer(0x0093_7760, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0093_7380, &[Sample(9)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Bits(0x8000)]),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x0040_0010)),
                Answer(0x0093_7760, &[Bits(0x10)]),
                Answer(0x004f_5d90, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3790_0000)),
                Set8(Member(0, 8), Zero),
                Answer(0x0093_7760, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3790_0000)),
                Set8(Member(0, 8), Bits(1)),
                Answer(0x0093_7760, &[Zero]),
                Answer(0x0040_1000, &[Bits(8)]),
                Answer(0x0093_75b0, &[Sample(8)]),
                Answer(0x0093_7380, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000)]),
                Region(0, 9),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3790_0000)),
                Set8(Member(0, 8), Zero),
                Answer(0x0093_7760, &[Bits(0x0400_0000)]),
                Answer(0x0093_7400, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn vats_get_player_update_mult_paths() {
    Diff::new(entry!(0x009c_8cc0, actor_state::vats_get_player_update_mult(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0200_0000)),
                    Answer(0x0058_d630, &[Zero]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x0010_0004)),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x1000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x7fe0_0405)),
                    Answer(0x0058_d630, &[Bits(0x10)]),
                    Answer(0x0063_9aa0, &[Bits(0x7fc0_0100)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x1000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0xbe30_0404)),
                    Answer(0x0058_d630, &[Bits(0x10)]),
                    Answer(0x0063_9aa0, &[Bits(0x8040_0100), Sample(7)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x1000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3e30_0404)),
                    Answer(0x0058_d630, &[Bits(0x10)]),
                    Answer(0x0063_9aa0, &[Bits(0x0040_0100)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x1000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x37d0_0000)),
                    Answer(0x0058_d630, &[Bits(0x10)]),
                    Answer(0x0063_9aa0, &[Bits(0x0008_0000)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn vats_get_target_update_mult_paths() {
    Diff::new(entry!(0x009c_8d60, actor_state::vats_get_target_update_mult(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x4000_0000)),
                    Set32(Global(0x0101_2060), Bits(0x2000_0001)),
                    Set32(Global(0x0101_2064), Bits(0x7ff0_0010)),
                    Answer(0x0058_d630, &[Bits(8)]),
                    Answer(0x0050_7b00, &[Bits(0x8000_2000)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0xc)),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0020_0000)),
                    Answer(0x0058_d630, &[Zero]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0020_0000)),
                    Set32(Global(0x0101_2060), Bits(0x2000_0001)),
                    Set32(Global(0x0101_2064), Bits(0x7ff2_0010)),
                    Answer(0x0058_d630, &[Bits(1)]),
                    Answer(0x0050_7b00, &[Bits(0xff80_2000)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0020_0000)),
                    Set32(Global(0x0101_2060), Bits(0x2000_0001)),
                    Set32(Global(0x0101_2064), Bits(0x3b00_8380)),
                    Answer(0x0058_d630, &[Bits(1)]),
                    Answer(0x0050_7b00, &[Bits(0x200f)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0020_0000)),
                    Set32(Global(0x0101_2060), Bits(0x2000_0001)),
                    Set32(Global(0x0101_2064), Bits(0xb780_0900)),
                    Answer(0x0058_d630, &[Bits(1)]),
                    Answer(0x0050_7b00, &[Bits(0x200f), Sample(7)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(4)),
                    Set32(Member(0, 0x10), Bits(0x0020_0000)),
                    Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                    Set32(Global(0x0101_2064), Bits(0x3d39_3880)),
                    Answer(0x0058_d630, &[Bits(1)]),
                    Answer(0x0050_7b00, &[Bits(0x29c9_c402)]),
                    Answer(0x0040_3e20, &[At(8)]),
                    Answer(0x0094_43f0, &[Sample(10)]),
                    Answer(0x0071_6440, &[Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn vats_read_global_paths() {
    Diff::new(entry!(0x009c_8ea0, actor_state::vats_read_global() -> bool))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x0088_8960, &[Bits(1)])],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_77c4), Zero),
                    Answer(0x0088_8960, &[Zero]),
                    Answer(0x009c_8ef0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_77c4), Bits(0x7f80_4000)),
                    Answer(0x0088_8960, &[Zero]),
                    Answer(0x009c_8ef0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_77c4), Bits(0x3f80_0500)),
                    Answer(0x0088_8960, &[Zero]),
                    Answer(0x009c_8ef0, &[Bits(0x0021_4910)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_77c4), Bits(0xc127_1040)),
                    Answer(0x0088_8960, &[Zero]),
                    Answer(0x009c_8ef0, &[Bits(0x8000_0000)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn spectatorpackage_update_threat_target_position_paths() {
    Diff::new(entry!(
        0x009f_6f30,
        actor_state::spectatorpackage_update_threat_target_position(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2e),
                Set8(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x2d), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2e),
                Region(8, 0x24),
                Region(1, 0x24),
                Set8(Member(0, 0x2c), Bits(0x10)),
                Set8(Member(0, 0x2d), Zero),
                Set32(Global(0x0101_6410), Sample(4)),
                Answer(0x009f_7050, &[Sample(9)]),
                Answer(0x0069_15d0, &[Bits(0x3438_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2e),
                Region(8, 0x24),
                Region(1, 0x24),
                Set8(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x2d), Bits(0x80)),
                Set32(Global(0x0101_6410), Sample(4)),
                Answer(0x009f_7080, &[Sample(11)]),
                Answer(0x0069_15d0, &[Bits(0x3438_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2e),
                Region(8, 0x24),
                Region(1, 0x24),
                Set8(Member(0, 0x2c), Bits(0x80)),
                Set8(Member(0, 0x2d), Bits(0x80)),
                Set32(Global(0x0101_6410), Sample(4)),
                Answer(0x009f_7080, &[Sample(6)]),
                Answer(0x009f_7050, &[Sample(7)]),
                Answer(0x009a_4e30, &[At(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_clear_paths() {
    Diff::new(entry!(
        0x0092_b7f0,
        actor_state::middlehighprocess_clear(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x220),
            Answer(0x0040_3d30, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_lighting_shader_property_paths() {
    Diff::new(entry!(
        0x0092_bf60,
        actor_state::middle_high_process_set_lighting_shader_property(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_construct_paths() {
    Diff::new(entry!(0x0092_c0c0, actor_state::middlehighprocess_construct(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0063_3c90, &[Sample(1), Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn detailedactorpathhandler_query_simple_array_grow_paths() {
    Diff::new(entry!(0x009e_99a0, actor_state::detailedactorpathhandler_query_simple_array_grow(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,8), Answer(0x0084_5460, &[Sample(2)]), Answer(0x009e_9a50, &[Sample(4)]), Answer(0x009e_99f0, &[Sample(5)])]], false).run().assert_same();
}
