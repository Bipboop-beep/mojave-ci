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
    ThreadLocal(u32),
}
use Location::*;
impl Location {
    fn addr(self, tls: u32) -> u32 {
        match self {
            Global(a) => a,
            Member(index, offset) => base(index) + offset,
            ThreadLocal(offset) => tls + offset,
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

fn regions(e: &mut Engine, steps: &[Setup], seed: u32, tls: u32) -> Vec<(u32, u32)> {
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
            Set8(ThreadLocal(offset), _)
            | Set32(ThreadLocal(offset), _)
            | SlotAt(ThreadLocal(offset), ..) => {
                allocations.push((tls + offset, WORD));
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
    let tls = e.tls();
    let regions = regions(e, steps, seed, tls);
    let mut args = Vec::new();
    for &step in steps {
        match step {
            Arguments(values) => args.extend(values.iter().map(|v| v.resolve(seed))),
            Region(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(tls), v.resolve(seed).to_le_bytes()[0]),
            Set32(at, v) => e.mem.set_u32(at.addr(tls), v.resolve(seed)),
            Answer(target, results) => reply(e, target, results, &regions, seed),
            Slot(id, slot, results) | SlotAt(_, id, slot, results) => {
                let object = match step {
                    SlotAt(at, ..) => at.addr(tls),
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

use engine_typed::cell_refs::{reference_queries, CELL_REFS};

#[test]
fn extra_x_target_compare_paths() {
    Diff::new(entry!(0x0043_53f0, reference_queries::extra_x_target_compare(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(2, 0x10),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn extra_emittance_source_compare_paths() {
    Diff::new(
        entry!(0x0043_54c0, reference_queries::extra_emittance_source_compare(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn extra_multi_bound_ref_compare_paths() {
    Diff::new(
        entry!(0x0043_5540, reference_queries::extra_multi_bound_ref_compare(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn extra_friend_hits_add_hit_paths() {
    Diff::new(entry!(
        0x0043_5d40,
        reference_queries::extra_friend_hits_add_hit(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 4),
                Region(6, 4),
                Set32(Member(0, 0x14), Bits(2)),
                Set32(Member(6, 0), Zero),
                Answer(0x0043_5e40, &[Sample(1)]),
                Answer(0x006a_7ad0, &[At(3)]),
                Answer(0x0043_5e00, &[Zero]),
                Answer(0x0040_3e20, &[At(6)]),
                Answer(0x0043_5dd0, &[Sample(8)]),
                Answer(0x0043_5de0, &[Sample(9)]),
                Answer(0x0043_8610, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x8000_0002)),
                Answer(0x0043_5e40, &[Sample(1)]),
                Answer(0x0043_5dd0, &[Sample(8)]),
                Answer(0x0043_5de0, &[Sample(9)]),
                Answer(0x0043_8610, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 4),
                Region(6, 4),
                Set32(Member(0, 0x14), Bits(2)),
                Set32(Member(6, 0), Bits(0x4382_0000)),
                Answer(0x0043_5e40, &[Sample(1)]),
                Answer(0x006a_7ad0, &[At(3)]),
                Answer(0x0043_5e00, &[Bits(0x8031_a0b8)]),
                Answer(0x0040_3e20, &[At(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn extra_primitive_compare_paths() {
    Diff::new(entry!(0x0043_7370, reference_queries::extra_primitive_compare(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(2, 0x10),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn attach_distant_3d_task_post_process_paths() {
    Diff::new(entry!(
        0x0043_fc40,
        reference_queries::attach_distant_3d_task_post_process(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x00a6_9e00, 0x00a6_aa40])
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0044_9130, &[Bits(0x10)]),
                Answer(0x0066_b0d0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(0x0080_0000)),
                Set32(ThreadLocal(0x264), Bits(0x0080_0000)),
                Set32(ThreadLocal(0x260), Sample(4)),
                Answer(0x0044_9130, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(2, 0x68),
                Region(5, 0x18),
                Set32(Member(0, 0x18), At(2)),
                Set32(ThreadLocal(0x264), Bits(0x0080_0000)),
                Set32(Member(2, 0x64), At(5)),
                Set32(Member(5, 0x14), Bits(1)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(2, 0x68),
                Set32(Member(0, 0x18), At(2)),
                Set32(ThreadLocal(0x264), Bits(0x0080_0000)),
                Set32(Member(2, 0x64), Zero),
                Set32(Global(0x011d_ea10), Sample(10)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0057_0f70, &[Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0045_1ef0, &[Sample(11)]),
                Answer(0x0056_5210, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_actor_queue_models_paths() {
    Diff::new(entry!(
        0x0044_12e0,
        reference_queries::queued_actor_queue_models(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(6, 0x2c),
                Set32(Member(6, 0x28), Zero),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x008c_2e50, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0042_e8c0, &[At(6)]),
                Answer(0x0043_cc60, &[Sample(7)]),
                Answer(0x0044_0050, &[Sample(26)]),
                Answer(0x0040_4ee0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x008c_2e50, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0042_e8c0, &[Zero]),
                Answer(0x0044_0050, &[Sample(26)]),
                Answer(0x0040_4ee0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(6, 0x2c),
                Region(9, 0x10),
                Region(11, 4),
                Region(15, 4),
                Region(18, 0x10),
                Region(20, 4),
                Region(23, 4),
                Set32(Member(6, 0x28), Bits(2)),
                Set32(Member(9, 0xc), Bits(2)),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Set32(Member(18, 0xc), Bits(2)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x008c_2e50, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0042_e8c0, &[At(6)]),
                Answer(0x0043_cc60, &[Sample(7)]),
                Answer(0x0044_1420, &[At(9), At(18)]),
                Answer(0x006a_7ad0, &[At(11), At(15), At(20), At(23)]),
                Answer(
                    0x0044_4d40,
                    &[Sample(14), Sample(17), Sample(22), Sample(25)],
                ),
                Answer(0x0044_0050, &[Sample(26)]),
                Answer(0x0040_4ee0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(6, 0x2c),
                Region(9, 0x10),
                Region(11, 4),
                Region(15, 4),
                Region(18, 0x10),
                Set32(Member(6, 0x28), Bits(2)),
                Set32(Member(9, 0xc), Bits(2)),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Set32(Member(18, 0xc), Zero),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x008c_2e50, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0042_e8c0, &[At(6)]),
                Answer(0x0043_cc60, &[Sample(7)]),
                Answer(0x0044_1420, &[At(9), At(18)]),
                Answer(0x006a_7ad0, &[At(11), At(15)]),
                Answer(0x0044_4d40, &[Sample(14), Sample(17)]),
                Answer(0x0044_0050, &[Sample(26)]),
                Answer(0x0040_4ee0, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_character_background_clone_paths() {
    Diff::new(
        entry!(0x0044_16c0, reference_queries::queued_character_background_clone(Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0044_0a90, &[Bits(1)]),
                Answer(0x005d_8710, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0044_0a90, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0044_0a90, &[Bits(1)]),
                Answer(0x005d_8710, &[Bits(1), Sample(5)]),
                Answer(0x0044_1780, &[Sample(7)]),
                Answer(0x0044_18b0, &[Sample(8)]),
                Answer(0x0044_17c0, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_character_finish_attach_paths() {
    Diff::new(entry!(
        0x0044_1820,
        reference_queries::queued_character_finish_attach(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0048_3710, &[Sample(3)]),
                Answer(0x005d_8710, &[Zero]),
                Answer(0x0044_18b0, &[Sample(5)]),
                Answer(0x0040_4ee0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0048_3710, &[Sample(3)]),
                Answer(0x005d_8710, &[Bits(1)]),
                Answer(0x0040_4ee0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_creature_queue_models_paths() {
    Diff::new(entry!(
        0x0044_19a0,
        reference_queries::queued_creature_queue_models(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0093_44a0, &[Bits(1)]),
                Answer(0x0044_1b00, &[Zero]),
                Answer(0x005f_1590, &[Zero]),
                Answer(0x005f_a0a0, &[Sample(8)]),
                Answer(0x0043_cc60, &[Sample(10), Sample(13)]),
                Answer(0x0044_5a10, &[Sample(12)]),
                Answer(0x0044_57d0, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0093_44a0, &[Zero]),
                Answer(0x005f_1590, &[Zero]),
                Answer(0x005f_a0a0, &[Sample(8)]),
                Answer(0x0043_cc60, &[Sample(10), Sample(13)]),
                Answer(0x0044_5a10, &[Sample(12)]),
                Answer(0x0044_57d0, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0093_44a0, &[Bits(1)]),
                Answer(0x0044_1b00, &[Bits(1)]),
                Answer(0x005f_1590, &[Zero]),
                Answer(0x005f_a0a0, &[Sample(8)]),
                Answer(0x0043_cc60, &[Sample(10), Sample(13)]),
                Answer(0x0044_5a10, &[Sample(12)]),
                Answer(0x0044_57d0, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0093_44a0, &[Zero]),
                Answer(0x005f_1590, &[Bits(1)]),
                Answer(0x005f_9e00, &[Sample(9)]),
                Answer(0x0043_cc60, &[Sample(10), Sample(13)]),
                Answer(0x0044_5a10, &[Sample(12)]),
                Answer(0x0044_57d0, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0093_44a0, &[Zero]),
                Answer(0x005f_1590, &[Zero]),
                Answer(0x005f_a0a0, &[Sample(8)]),
                Answer(0x0043_cc60, &[Sample(10), Sample(13)]),
                Answer(0x0044_5a10, &[Sample(12)]),
                Answer(0x0044_57d0, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_pointer_invoke_loader_get_tes_model_paths() {
    Diff::new(entry!(
        0x0044_4dc0,
        reference_queries::ni_pointer_invoke_loader_get_tes_model(Ptr, Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Bits(1),
                ]),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Answer(0x0044_6a60, &[Sample(6)]),
                Answer(0x0045_c6b0, &[Sample(7)]),
                Answer(0x0056_4e60, &[Zero]),
                Answer(0x0044_4ed0, &[Zero]),
                Answer(0x0052_8cb0, &[Sample(10)]),
                Answer(0x0056_4f00, &[Zero]),
                Answer(0x0044_3dc0, &[Sample(14)]),
                Answer(0x0092_c820, &[Sample(15)]),
                Answer(0x0044_cbf0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Answer(0x0044_6a60, &[Sample(6)]),
                Answer(0x0045_c6b0, &[Sample(7)]),
                Answer(0x0052_8cb0, &[Sample(10)]),
                Answer(0x0044_3dc0, &[Sample(14)]),
                Answer(0x0092_c820, &[Sample(15)]),
                Answer(0x0044_cbf0, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Bits(1),
                ]),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Answer(0x0044_6a60, &[Sample(6)]),
                Answer(0x0045_c6b0, &[Sample(7)]),
                Answer(0x0056_4e60, &[Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(10)]),
                Answer(0x0056_4f00, &[Zero]),
                Answer(0x0044_3dc0, &[Sample(14)]),
                Answer(0x0092_c820, &[Sample(15)]),
                Answer(0x0044_cbf0, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Bits(1),
                ]),
                Set32(Global(0x0101_6970), Sample(12)),
                Set32(Global(0x011c_3b3c), Sample(13)),
                Answer(0x0044_6a60, &[Sample(6)]),
                Answer(0x0045_c6b0, &[Sample(7)]),
                Answer(0x0056_4e60, &[Zero]),
                Answer(0x0044_4ed0, &[Zero]),
                Answer(0x0052_8cb0, &[Sample(10)]),
                Answer(0x0056_4f00, &[Bits(1)]),
                Answer(0x0044_3dc0, &[Sample(14)]),
                Answer(0x0092_c820, &[Sample(15)]),
                Answer(0x0044_cbf0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_cancel_references_for_cell_paths() {
    Diff::new(entry!(
        0x0044_5670,
        reference_queries::model_loader_cancel_references_for_cell(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x2000_0000)]),
                Answer(0x005e_3fc0, &[Bits(1)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(0x006e_bde0, &[Bits(1)]),
                Answer(0x0044_99c0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0xc),
                Answer(0x005e_3fc0, &[Bits(1)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(5), Sample(12)]),
                Answer(0x0090_6570, &[Zero, Bits(1)]),
                Answer(0x0044_cbf0, &[Sample(10), Sample(16)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0044_99c0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0xc),
                Answer(0x005e_3fc0, &[Bits(1)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(5), Sample(12)]),
                Answer(0x0090_6570, &[Bits(0x80), Bits(1)]),
                Answer(0x008d_6f30, &[Bits(0x2000_0000), Bits(1)]),
                Answer(0x0044_5570, &[Sample(9)]),
                Answer(0x0044_cbf0, &[Sample(10), Sample(16)]),
                Answer(0x0044_99c0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_point3_array_insert_paths() {
    Diff::new(entry!(
        0x0049_f270,
        reference_queries::ni_point3_array_insert(Ptr, u32, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0049_f210, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2aaa_aaac), At(2)]),
                Region(0, 0x10),
                Region(7, 8),
                Region(2, 0xc),
                Region(9, 0x1c),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), At(7)),
                Set32(Member(7, 4), Bits(0x00ff_3d00)),
                Set32(Member(0, 4), Zero),
                Answer(0x0043_8b90, &[Bits(1)]),
                Answer(0x009a_3910, &[Sample(6)]),
                Answer(0x00ff_3d00, &[At(9)]),
                Answer(0x006d_c6e0, &[Sample(11), Sample(13)]),
                Answer(0x0049_f8f0, &[Sample(12)]),
                Answer(0x006a_8500, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2aaa_aaac), At(2)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(9, 0x1c),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 4), Bits(0x3439_0000)),
                Answer(0x0043_8b90, &[Zero]),
                Answer(0x006d_c6e0, &[Sample(16)]),
                Answer(0x0049_f8f0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), At(2)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(9, 0x1c),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(0, 4), At(9)),
                Answer(0x0043_8b90, &[Zero]),
                Answer(0x006d_c6e0, &[Sample(16)]),
                Answer(0x0049_f8f0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsautowater_update_step_paths() {
    Diff::new(entry!(
        0x0049_f3c0,
        reference_queries::bgsautowater_update_step(Ptr, u32, u32, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x2000_0000), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0084_54f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x2000_0000), Bits(0x80)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Answer(0x006f_3170, &[Zero]),
                Answer(0x0072_ba80, &[Sample(17)]),
                Answer(0x006d_c6e0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x2000_0000), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Answer(0x0072_ba80, &[Sample(17)]),
                Answer(0x006d_c6e0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x2000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Region(8, 8),
                Set32(Member(0, 8), Bits(0x8000_0001)),
                Set32(Member(0, 0), At(8)),
                Set32(Member(8, 4), Bits(0x00ff_3d00)),
                Answer(0x006f_3170, &[Bits(0x80)]),
                Answer(0x0086_9600, &[Sample(7)]),
                Answer(0x00ff_3d00, &[Sample(10)]),
                Answer(0x006d_c6e0, &[Sample(12), Sample(14)]),
                Answer(0x0072_ba80, &[Sample(13)]),
                Answer(0x006a_8500, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsautowater_update_array_set_size_paths() {
    Diff::new(entry!(
        0x0049_f690,
        reference_queries::bgsautowater_update_array_set_size(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0049_faa0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0043_8b90, &[Zero]),
                Answer(0x006c_8bd0, &[Sample(16)]),
                Answer(0x0049_fb50, &[Sample(17)]),
                Answer(0x0049_f8b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x10),
                Region(7, 8),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), At(7)),
                Set32(Member(7, 4), Bits(0x00ff_3d00)),
                Answer(0x0043_8b90, &[Bits(0x80)]),
                Answer(0x009a_3910, &[Sample(6)]),
                Answer(0x00ff_3d00, &[Sample(9)]),
                Answer(0x006c_8bd0, &[Sample(11), Sample(13)]),
                Answer(0x0049_fb50, &[Sample(12)]),
                Answer(0x006a_8500, &[Sample(14)]),
                Answer(0x0049_f8b0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsautowater_update_array_set_size_2_paths() {
    Diff::new(entry!(
        0x0049_fbf0,
        reference_queries::bgsautowater_update_array_set_size_2(Ptr, u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
            &[
                Arguments(&[At(0), Zero, Bits(0x20)]),
                Region(0, 0x10),
                Region(6, 8),
                Set32(Member(0, 0), At(6)),
                Set32(Member(6, 4), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(8)]),
                Answer(0x0049_fb50, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdecalmanager_get_worldspace_paths() {
    Diff::new(entry!(0x004a_2c20, reference_queries::bgsdecalmanager_get_worldspace(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0044_1110, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0044_1110, &[Bits(0x4000_0000)]),
                ],
                &[Arguments(&[Bits(1)]), Answer(0x0044_1110, &[Bits(6)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_primitive_plane_build_paths() {
    Diff::new(entry!(
        0x004a_5300,
        reference_queries::bgs_primitive_plane_build(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00b4_e150, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(3)]),
                Answer(0x0043_8170, &[Sample(4)]),
                Answer(0x00a5_b950, &[Sample(6)]),
                Answer(0x0043_81b0, &[Sample(7)]),
                Answer(0x00a5_a040, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(3)]),
                Answer(0x0043_8170, &[Sample(4)]),
                Answer(0x00a5_b950, &[Sample(6)]),
                Answer(0x0043_81b0, &[Sample(7)]),
                Answer(0x00a5_a040, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_invoke_offset_paths() {
    Diff::new(entry!(
        0x004a_63f0,
        reference_queries::bgsprimitive_invoke_offset(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(4)]),
                Answer(0x0043_8170, &[Sample(5)]),
                Answer(0x00a5_b950, &[Sample(6)]),
                Answer(0x0043_81b0, &[Sample(7)]),
                Answer(0x00a5_a040, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00b4_e150, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
                Answer(0x0043_8170, &[Sample(5)]),
                Answer(0x00a5_b950, &[Sample(6)]),
                Answer(0x0043_81b0, &[Sample(7)]),
                Answer(0x00a5_a040, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_primitive_plane_is_inside_paths() {
    Diff::new(
        entry!(0x004a_6d90, reference_queries::bgs_primitive_plane_is_inside(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 0xc),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(1, 4), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), Bits(0xbf80_0000)),
                Set32(Member(1, 0), Bits(0xbf80_0000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 0xc),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(1, 0), Bits(0x3f80_0000)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(1, 4), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(1, 8), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn renderer_query_adapter_hal_info_offset_paths() {
    Diff::new(entry!(0x004d_c160, reference_queries::renderer_query_adapter_hal_info_offset(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,0x464), Answer(0x004d_c1c0, &[Zero])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x464), Answer(0x004d_c1c0, &[Bits(1)])], &[Arguments(&[At(0), Zero]), Region(0,0x468), Answer(0x004d_c1c0, &[Zero])]], false).run().assert_same();
}

#[test]
fn dof_trigger_paths() {
    Diff::new(
        entry!(0x0052_a150, reference_queries::dof_trigger(f32, f32, u32, f32, f32, f32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Set32(Global(0x0102_d270), Zero),
                Set32(Global(0x011d_ea10), Sample(10)),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0052_9fb0, &[Sample(8)]),
                Answer(0x0063_3c90, &[Sample(9)]),
                Answer(0x0043_b5d0, &[Sample(11)]),
                Answer(0x0052_a9b0, &[Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Set32(Global(0x011d_ea10), Sample(10)),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0063_3c90, &[Sample(9)]),
                Answer(0x0043_b5d0, &[Sample(11)]),
                Answer(0x0052_a9b0, &[Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Set32(Global(0x0102_d270), Bits(0x7f80_0001)),
                Set32(Global(0x011d_ea10), Sample(10)),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0052_9fb0, &[Sample(8)]),
                Answer(0x0063_3c90, &[Sample(9)]),
                Answer(0x0043_b5d0, &[Sample(11)]),
                Answer(0x0052_a9b0, &[Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn rb_trigger_paths() {
    Diff::new(entry!(0x0052_a440, reference_queries::rb_trigger(f32, f32, f32, f32, f32, Ptr, f32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Set32(Global(0x0102_d270),Zero), Set32(Global(0x011d_ea10),Sample(11)), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x0052_a290, &[Sample(9)]), Answer(0x0063_3c90, &[Sample(10)]), Answer(0x0043_b5d0, &[Sample(12)]), Answer(0x0052_a9b0, &[Sample(13)]), Answer(0x0045_cec0, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Set32(Global(0x011d_ea10),Sample(11)), Answer(0x00aa_13e0, &[Zero]), Answer(0x0063_3c90, &[Sample(10)]), Answer(0x0043_b5d0, &[Sample(12)]), Answer(0x0052_a9b0, &[Sample(13)]), Answer(0x0045_cec0, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Set32(Global(0x0102_d270),Bits(0x7f80_0001)), Set32(Global(0x011d_ea10),Sample(11)), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x0052_a290, &[Sample(9)]), Answer(0x0063_3c90, &[Sample(10)]), Answer(0x0043_b5d0, &[Sample(12)]), Answer(0x0052_a9b0, &[Sample(13)]), Answer(0x0045_cec0, &[Sample(14)])]], true).run().assert_same();
}

#[test]
fn drb_trigger_paths() {
    Diff::new(entry!(0x0052_a780, reference_queries::drb_trigger(f32, f32, u32, f32, f32, f32, f32, f32, Ptr, f32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)]), Set32(Global(0x0102_d270),Zero), Set32(Global(0x011d_ea10),Sample(14)), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x0052_a590, &[Sample(12)]), Answer(0x0063_3c90, &[Sample(13)]), Answer(0x0043_b5d0, &[Sample(15)]), Answer(0x0052_a9b0, &[Sample(16)]), Answer(0x0045_cec0, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)]), Set32(Global(0x011d_ea10),Sample(14)), Answer(0x00aa_13e0, &[Zero]), Answer(0x0063_3c90, &[Sample(13)]), Answer(0x0043_b5d0, &[Sample(15)]), Answer(0x0052_a9b0, &[Sample(16)]), Answer(0x0045_cec0, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)]), Set32(Global(0x0102_d270),Bits(0x7f80_0001)), Set32(Global(0x011d_ea10),Sample(14)), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x0052_a590, &[Sample(12)]), Answer(0x0063_3c90, &[Sample(13)]), Answer(0x0043_b5d0, &[Sample(15)]), Answer(0x0052_a9b0, &[Sample(16)]), Answer(0x0045_cec0, &[Sample(17)])]], true).run().assert_same();
}

#[test]
fn tesland_get_p_loaded_data_paths() {
    Diff::new(entry!(0x0053_a5a0, reference_queries::tesland_get_p_loaded_data(Ptr, u8) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x81)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Region(2, 0x24),
                    Set32(Member(0, 0x28), At(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesland_get_p_loaded_data_2_paths() {
    Diff::new(
        entry!(0x0053_a700, reference_queries::tesland_get_p_loaded_data_2(Ptr, u8, u16) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(0xe001)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(0x10)),
            ],
            &[
                Arguments(&[At(0), Bits(6), Bits(0xe001)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(0x10)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x2c),
                Region(3, 0x34),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x30), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(4)]),
                Region(0, 0x2c),
                Region(3, 0x34),
                Region(4, 0x14),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x30), At(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesland_set_p_loaded_data_paths() {
    Diff::new(entry!(
        0x0053_a760,
        reference_queries::tesland_set_p_loaded_data(Ptr, u8, u16, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(0x8001), Sample(3)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(0x40)),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Bits(0x8001), Sample(3)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(0x40)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1), Sample(3)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(4), Sample(3)]),
                Region(0, 0x2c),
                Region(4, 0x34),
                Region(5, 0x14),
                Set32(Member(0, 0x28), At(4)),
                Set32(Member(4, 0x30), At(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_test_in_order_paths() {
    Diff::new(entry!(0x0054_9630, reference_queries::tesobjectcell_test_in_order(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0050_d1d0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0050_d1d0, &[Zero]),
                    Answer(0x0050_d1f0, &[Zero]),
                    Answer(0x0050_d210, &[Zero]),
                    Answer(0x0050_d230, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0050_d1d0, &[Zero]),
                    Answer(0x0050_d1f0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0050_d1d0, &[Zero]),
                    Answer(0x0050_d1f0, &[Zero]),
                    Answer(0x0050_d210, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0050_d1d0, &[Zero]),
                    Answer(0x0050_d1f0, &[Zero]),
                    Answer(0x0050_d210, &[Zero]),
                    Answer(0x0050_d230, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_update_reference_get_map_marker_data_paths() {
    Diff::new(entry!(
        0x0054_b830,
        reference_queries::tesobjectcell_update_reference_get_map_marker_data(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x0100_0000)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0100_0000)]),
                Region(3, 8),
                Region(9, 8),
                Region(10, 0x24),
                Set32(Member(3, 0), Zero),
                Set32(Global(0x011c_a224), Zero),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 0x20), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_9060, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(13)]),
                Answer(0x0054_1ae0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_reference_get_marker_data_228_paths() {
    Diff::new(entry!(
        0x0054_b8c0,
        reference_queries::tesobjectcell_update_reference_get_marker_data_228(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x0100_0000)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0100_0000)]),
                Region(3, 8),
                Region(9, 8),
                Region(10, 0x24),
                Set32(Member(3, 0), Zero),
                Set32(Global(0x011c_a228), Zero),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 0x20), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_9080, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(13)]),
                Answer(0x0054_1ae0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_add_furniture_to_list_paths() {
    Diff::new(entry!(
        0x0054_ca00,
        reference_queries::tes_object_cell_add_furniture_to_list(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x4000_0000)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x4000_0000)]),
                Region(3, 8),
                Region(8, 8),
                Region(9, 0xc),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Set32(Member(9, 8), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_8680, &[Zero, Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(12)]),
                Answer(0x0054_1ae0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x4000_0000)]),
                Region(3, 8),
                Region(8, 8),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_8680, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_cell_havok_world_paths() {
    Diff::new(entry!(
        0x0055_35f0,
        reference_queries::tesobjectcell_update_cell_havok_world(Ptr)
    ))
    .goes_by_address(&[0x0062_2590])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0045_43c0, &[Bits(1)]),
                Answer(0x0054_4c30, &[Sample(2)]),
                Answer(0x0054_4c60, &[Sample(3)]),
                Answer(0x0053_7b30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0054_4c30, &[Sample(2)]),
                Answer(0x0054_4c60, &[Sample(3)]),
                Answer(0x0053_7b30, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011a_9448), Sample(7)),
                Set32(Global(0x011a_944c), Sample(8)),
                Set32(Global(0x011a_9450), Sample(9)),
                Set32(Global(0x011a_9454), Sample(10)),
                Set32(Global(0x011a_9458), Sample(11)),
                Set32(Global(0x011a_945c), Sample(12)),
                Set32(Global(0x011a_9460), Sample(13)),
                Set32(Global(0x011a_9464), Sample(14)),
                Set32(Global(0x011a_9468), Sample(15)),
                Set32(Global(0x0101_6968), Sample(16)),
                Set32(Global(0x0101_696c), Sample(17)),
                Answer(0x0045_43c0, &[Bits(1)]),
                Answer(0x0054_4c30, &[Sample(2)]),
                Answer(0x0054_4c60, &[Sample(3)]),
                Answer(0x0053_7b30, &[Bits(1)]),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0047_6a80, &[Sample(6)]),
                Answer(0x0062_2590, &[Sample(18)]),
                Answer(0x0040_4ee0, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_adjust_coord_for_north_rotation_paths() {
    Diff::new(entry!(
        0x0055_5b10,
        reference_queries::tes_object_cell_adjust_coord_for_north_rotation(Ptr, Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2), Bits(4)]),
                Region(1, 0xc),
                Region(2, 0xc),
                Set32(Global(0x0101_2054), Bits(0x82)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x0055_5ad0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, At(2), Zero]),
                Region(24, 0xc),
                Region(2, 0xc),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3ff0_0000)),
                Set32(Global(0x011a_9448), Sample(14)),
                Set32(Global(0x011a_944c), Sample(15)),
                Set32(Global(0x011a_9450), Sample(16)),
                Set32(Global(0x011a_9454), Sample(17)),
                Set32(Global(0x011a_9458), Sample(18)),
                Set32(Global(0x011a_945c), Sample(19)),
                Set32(Global(0x011a_9460), Sample(20)),
                Set32(Global(0x011a_9464), Sample(21)),
                Set32(Global(0x011a_9468), Sample(22)),
                Answer(0x0055_5ad0, &[Zero]),
                Answer(0x004a_0c90, &[Sample(23)]),
                Answer(0x004b_3ae0, &[At(24)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_initialize_stride_paths() {
    Diff::new(entry!(
        0x0055_9a00,
        reference_queries::tesobjectcell_initialize_stride(Ptr, i32, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0002), Zero])],
            &[
                Arguments(&[At(0), Bits(2), At(2)]),
                Region(2, 4),
                Region(0, 8),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_save_position_paths() {
    Diff::new(entry!(
        0x0055_fe70,
        reference_queries::tesobjectrefr_update_save_position(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x0040_0000), Bits(0x803)]),
                Region(6, 4),
                Set32(Global(0x011d_e45c), Sample(2)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x3750_0600)),
                Set32(Global(0x011c_3c08), Sample(5)),
                Answer(0x0082_5c00, &[At(6)]),
                Answer(0x0085_79b0, &[Sample(7)]),
                Answer(0x004f_05a0, &[Bits(2)]),
                Answer(0x0049_5d00, &[Bits(0x1000), Zero]),
                Answer(0x0049_5d20, &[Bits(0x0200_0000)]),
                Answer(0x0080_41a0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x400), Bits(0x8000)]),
                Region(6, 4),
                Set32(Global(0x011d_e45c), Sample(2)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x0100_4000)),
                Answer(0x0082_5c00, &[At(6)]),
                Answer(0x0085_79b0, &[Sample(7), Sample(15), Sample(18)]),
                Answer(0x004f_05a0, &[Bits(8)]),
                Answer(0x0049_5d00, &[Bits(2), Bits(4), Bits(1)]),
                Answer(0x0049_5d20, &[Bits(0x0800_0000), Zero]),
                Answer(0x0080_41a0, &[Bits(0x8000_0000)]),
                Answer(0x0041_3f40, &[Sample(12), Sample(16)]),
                Answer(0x0043_b1b0, &[Sample(13), Sample(17)]),
                Answer(0x0044_a670, &[Sample(14)]),
                Answer(0x004e_fb20, &[Sample(19)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Region(6, 4),
                Set32(Global(0x011d_e45c), Sample(2)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x0100_4000)),
                Answer(0x0082_5c00, &[At(6)]),
                Answer(0x0085_79b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x0800_0000), Bits(0x8000_0000)]),
                Region(6, 4),
                Set32(Global(0x011d_e45c), Sample(2)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x0100_4000)),
                Answer(0x0082_5c00, &[At(6)]),
                Answer(0x0085_79b0, &[Sample(7)]),
                Answer(0x004f_05a0, &[Bits(8)]),
                Answer(0x0049_5d00, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_test_argument_paths() {
    Diff::new(entry!(0x0057_b460, reference_queries::tesobjectrefr_test_argument(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x1c)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_test_argument_2_paths() {
    Diff::new(entry!(0x0057_b4b0, reference_queries::tesobjectrefr_test_argument_2(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x1c)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queued_character_queue_models_paths() {
    Diff::new(entry!(
        0x0044_1560,
        reference_queries::queued_character_queue_models(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Slot(3, 0x1e8, &[Zero]),
                Answer(0x0060_55f0, &[Zero]),
                Answer(0x0043_cc60, &[Sample(13)]),
                Answer(0x0044_5a10, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Slot(3, 0x1e8, &[Bits(1)]),
                Answer(0x0060_6540, &[Sample(7)]),
                Answer(0x0043_cc60, &[Sample(8), Sample(10), Sample(13)]),
                Answer(0x004a_bd30, &[Sample(9)]),
                Answer(0x0044_4fe0, &[Sample(12)]),
                Answer(0x0044_5a10, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(3, 0x24),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x20), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Slot(3, 0x1e8, &[Zero]),
                Answer(0x0060_55f0, &[Zero]),
                Answer(0x0043_cc60, &[Sample(13)]),
                Answer(0x0044_5a10, &[Sample(14)]),
                Answer(0x0044_12e0, &[Sample(15)]),
                Answer(0x0040_4ee0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_cancel_replacement_kf_list_paths() {
    Diff::new(entry!(
        0x0044_5430,
        reference_queries::model_loader_cancel_replacement_kf_list(Ptr, u32)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 4),
                Set32(Member(0, 0x14), At(2)),
                Set32(Global(0x0120_2d98), Sample(5)),
                Answer(0x0052_8cb0, &[Sample(3)]),
                Slot(2, 8, &[Bits(1)]),
                Answer(0x0044_ac40, &[Sample(6)]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 4),
                Set32(Member(0, 0x14), At(2)),
                Answer(0x0052_8cb0, &[Sample(3)]),
                Slot(2, 8, &[Zero]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_p_queued_anim_idle_map_paths() {
    Diff::new(entry!(
        0x0044_54d0,
        reference_queries::modelloader_invoke_p_queued_anim_idle_map(Ptr, u32)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Set32(Global(0x0120_2d98), Sample(5)),
                Answer(0x0052_8cb0, &[Sample(3)]),
                Slot(2, 8, &[Bits(1)]),
                Answer(0x0044_ac40, &[Sample(6)]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Answer(0x0052_8cb0, &[Sample(3)]),
                Slot(2, 8, &[Zero]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_cancel_reference_paths() {
    Diff::new(entry!(
        0x0044_5570,
        reference_queries::model_loader_cancel_reference(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(3, 4),
                Region(7, 4),
                Region(9, 4),
                Set32(Member(0, 8), At(3)),
                Set32(Global(0x0120_2d98), Sample(5)),
                Set32(Member(0, 0xc), At(7)),
                Set32(Member(0, 0x18), At(9)),
                Answer(0x0052_8cb0, &[Sample(2), Sample(10)]),
                Slot(3, 8, &[Bits(1)]),
                Answer(0x0044_ac40, &[Sample(6)]),
                Slot(7, 0x14, &[Sample(8)]),
                Slot(9, 8, &[Zero]),
                Answer(0x0044_cbf0, &[Sample(13), Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 8), At(3)),
                Set32(Member(0, 0x18), At(9)),
                Answer(0x0052_8cb0, &[Sample(2), Sample(10)]),
                Slot(3, 8, &[Zero]),
                Slot(9, 8, &[Zero]),
                Answer(0x0044_cbf0, &[Sample(13), Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 8), At(3)),
                Set32(Global(0x0120_2d98), Sample(5)),
                Set32(Member(0, 0x18), At(9)),
                Answer(0x0052_8cb0, &[Sample(2), Sample(10)]),
                Slot(3, 8, &[Zero]),
                Slot(9, 8, &[Bits(1)]),
                Answer(0x0044_ac40, &[Sample(12)]),
                Answer(0x0044_cbf0, &[Sample(13), Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_has_queued_reference_paths() {
    Diff::new(
        entry!(0x0044_5750, reference_queries::model_loader_has_queued_reference(Ptr, Ptr) -> u8),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xc),
            Region(3, 4),
            Set32(Member(0, 8), At(3)),
            Answer(0x0052_8cb0, &[Sample(2)]),
            Slot(3, 8, &[Sample(4)]),
            Answer(0x0044_cbf0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_task_manager_before_cancel_paths() {
    Diff::new(entry!(
        0x0044_8420,
        reference_queries::modelloader_invoke_task_manager_before_cancel(Ptr)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(0x006e_bde0, &[Bits(1), Bits(4), Bits(1)]),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1), Bits(4), Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(6), Sample(11)]),
                Answer(0x0090_6570, &[Zero, Bits(2)]),
                Answer(0x0044_cbf0, &[Sample(9), Sample(14)]),
                Answer(0x0044_ac40, &[Sample(13)]),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(
                    0x006e_bde0,
                    &[Zero, Zero, Bits(1), Zero, Zero, Bits(1), Bits(1)],
                ),
                Answer(
                    0x0052_8cb0,
                    &[Sample(6), Sample(11), Sample(21), Sample(26)],
                ),
                Answer(0x0090_6570, &[Zero, Bits(2), Bits(8), Bits(2)]),
                Answer(
                    0x0044_cbf0,
                    &[Sample(9), Sample(14), Sample(24), Sample(29)],
                ),
                Answer(0x0044_ac40, &[Sample(13), Sample(23), Sample(28)]),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(
                    0x006e_bde0,
                    &[Zero, Zero, Bits(1), Zero, Zero, Bits(1), Bits(1)],
                ),
                Answer(
                    0x0052_8cb0,
                    &[Sample(6), Sample(11), Sample(21), Sample(26)],
                ),
                Answer(0x0090_6570, &[Zero, Bits(2), Bits(8), Zero]),
                Answer(
                    0x0044_cbf0,
                    &[Sample(9), Sample(14), Sample(24), Sample(29)],
                ),
                Answer(0x0044_ac40, &[Sample(13), Sample(23)]),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(
                    0x006e_bde0,
                    &[
                        Zero,
                        Zero,
                        Bits(1),
                        Zero,
                        Zero,
                        Bits(1),
                        Zero,
                        Zero,
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0052_8cb0,
                    &[
                        Sample(6),
                        Sample(11),
                        Sample(21),
                        Sample(26),
                        Sample(34),
                        Sample(39),
                    ],
                ),
                Answer(
                    0x0090_6570,
                    &[Zero, Bits(2), Bits(8), Zero, Bits(1), Bits(1)],
                ),
                Answer(
                    0x0044_cbf0,
                    &[
                        Sample(9),
                        Sample(14),
                        Sample(24),
                        Sample(29),
                        Sample(37),
                        Sample(42),
                    ],
                ),
                Answer(
                    0x0044_ac40,
                    &[Sample(13), Sample(23), Sample(36), Sample(41)],
                ),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Answer(0x00c3_e310, &[Sample(2)]),
                Answer(0x0044_cc10, &[Sample(3)]),
                Answer(
                    0x006e_bde0,
                    &[
                        Zero,
                        Zero,
                        Bits(1),
                        Zero,
                        Zero,
                        Bits(1),
                        Zero,
                        Zero,
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0052_8cb0,
                    &[
                        Sample(6),
                        Sample(11),
                        Sample(21),
                        Sample(26),
                        Sample(34),
                        Sample(39),
                    ],
                ),
                Answer(0x0090_6570, &[Zero, Bits(2), Bits(8), Zero, Bits(1), Zero]),
                Answer(
                    0x0044_cbf0,
                    &[
                        Sample(9),
                        Sample(14),
                        Sample(24),
                        Sample(29),
                        Sample(37),
                        Sample(42),
                    ],
                ),
                Answer(0x0044_ac40, &[Sample(13), Sample(23), Sample(36)]),
                Answer(0x0052_8e40, &[Sample(17)]),
                Answer(0x0044_cc50, &[Sample(18)]),
                Answer(0x0044_cc90, &[Sample(31)]),
                Slot(1, 0x54, &[Sample(44)]),
                Answer(0x00c3_e340, &[Sample(45)]),
                Answer(0x0044_9a00, &[Sample(46)]),
                Answer(0x0044_99e0, &[Sample(47)]),
                Answer(0x0044_99c0, &[Sample(48)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn biped_anim_remove_biped_weapon_paths() {
    Diff::new(entry!(
        0x004a_b5b0,
        reference_queries::biped_anim_remove_biped_weapon(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x1bc), Zero),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Answer(0x004a_b730, &[Zero]),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x1bc), Zero),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Bits(1)),
                Set32(Member(0, 0x1bc), Zero),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(0x0045_0f90, &[Sample(4)]),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Zero),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x0008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0000)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x100)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(1)),
                Set32(Member(0, 0x22c), Bits(1)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(4)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 4),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x0008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0000)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1100)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(1)),
                Set32(Member(0, 0x22c), Bits(1)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x0008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0000)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1100)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(1)),
                Set32(Member(0, 0x22c), Bits(1)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Zero),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(0x40)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x0008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0100)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1100)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(1)),
                Set32(Member(0, 0x22c), Bits(1)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(8)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Set32(Global(0x011d_e45c), Sample(51)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x0008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0100)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1100)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(0x2000_0001)),
                Set32(Member(0, 0x22c), Bits(1)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(8)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Set32(Global(0x011d_e45c), Sample(51)),
                Set32(Global(0x011d_ea3c), Sample(53)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0095_0b00, &[Zero]),
                Answer(0x008b_0b00, &[Sample(55)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x8008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x0001_0100)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1900)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(0x2000_0001)),
                Set32(Member(0, 0x22c), Bits(0x801)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(8)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Set32(Global(0x011d_e45c), Sample(51)),
                Set32(Global(0x011d_ea3c), Sample(53)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0095_0b00, &[Bits(0x3430_0000)]),
                Answer(0x004a_ae30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2b4),
                Region(46, 0x6c),
                Region(58, 4),
                Set32(Member(0, 0x7c), Bits(0x0002_0000)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0x1bc), Bits(0x0008_0200)),
                Set32(Member(0, 0x16c), Bits(0x8008_0000)),
                Set32(Member(0, 0x17c), Bits(0x4000_0080)),
                Set32(Member(0, 0x18c), Bits(0x8001_0100)),
                Set32(Member(0, 0x19c), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ac), Bits(0x0008_8000)),
                Set32(Member(0, 0x1cc), Bits(0x1900)),
                Set32(Member(0, 0x1dc), Bits(0x0008_0200)),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Member(0, 0x1fc), Bits(0x0008_0200)),
                Set32(Member(0, 0x20c), Bits(0x0008_0200)),
                Set32(Member(0, 0x21c), Bits(0x2000_0001)),
                Set32(Member(0, 0x22c), Bits(0x801)),
                Set32(Member(0, 0x23c), Bits(0x400)),
                Set32(Member(0, 0x24c), Bits(0x0008_0200)),
                Set32(Member(0, 0x25c), Bits(0x404)),
                Set32(Member(0, 0x26c), Bits(0x0008_0200)),
                Set32(Member(0, 0x27c), Bits(0x0008_0200)),
                Set32(Member(0, 0x28c), Bits(0x0008_0200)),
                Set32(Member(0, 0x29c), Bits(0x0800_8000)),
                Set32(Member(0, 0x2b0), At(46)),
                Set32(Member(46, 0x68), Bits(8)),
                Set32(Global(0x011c_3f2c), Sample(49)),
                Set32(Global(0x011d_e45c), Sample(51)),
                Set32(Global(0x011d_ea3c), Sample(53)),
                Answer(0x004a_b730, &[Bits(0x80)]),
                Answer(
                    0x004a_b020,
                    &[
                        Sample(13),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(26),
                        Sample(34),
                        Sample(38),
                        Sample(40),
                        Sample(42),
                    ],
                ),
                Answer(0x004a_aff0, &[Sample(45)]),
                Slot(46, 0x100, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0095_0b00, &[Bits(0x3430_0000)]),
                Answer(0x004a_ae30, &[Bits(0x1000_0000)]),
                Answer(0x0096_11e0, &[At(58)]),
                Slot(58, 0xe8, &[Sample(59)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn test_combine_paths() {
    Diff::new(entry!(0x004d_5930, reference_queries::test_combine(Ptr, u32, f32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero, Bits(0x0022_1400)])],
                &[
                    Arguments(&[At(0), At(1), Bits(0x0022_1400)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Region(8, 8),
                    Region(11, 8),
                    Set32(Global(0x0101_df44), Sample(4)),
                    Set32(Member(0, 0), Bits(2)),
                    Set32(Member(0, 8), At(8)),
                    Set32(Member(0, 0xc), At(11)),
                    Set32(Global(0x0102_09a0), Sample(14)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x51a0_0000)),
                    Answer(0x004d_5a90, &[Sample(3)]),
                    Answer(0x0040_ebd0, &[Sample(5)]),
                    Slot(1, 0xb8, &[Sample(6)]),
                    Answer(
                        0x0040_1460,
                        &[Sample(10), Sample(13), Sample(18), Sample(20)],
                    ),
                    Slot(1, 0xec, &[Sample(15), Sample(21)]),
                    Slot(1, 0xf0, &[Sample(16), Sample(22)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x0022_1400)]),
                    Region(1, 4),
                    Region(0, 4),
                    Set32(Global(0x0101_df44), Sample(4)),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x51a0_0000)),
                    Answer(0x004d_5a90, &[Sample(3)]),
                    Answer(0x0040_ebd0, &[Sample(5)]),
                    Slot(1, 0xb8, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x0022_1400)]),
                    Region(1, 4),
                    Region(0, 4),
                    Set32(Global(0x0101_df44), Sample(4)),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x11a0_0000)),
                    Answer(0x004d_5a90, &[Sample(3)]),
                    Answer(0x0040_ebd0, &[Sample(5)]),
                    Slot(1, 0xb8, &[Sample(6)]),
                    Slot(1, 0xf4, &[Sample(25), Sample(26)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_water_system_add_tes_object_to_water_group_paths() {
    Diff::new(entry!(
        0x004e_5c80,
        reference_queries::tes_water_system_add_tes_object_to_water_group(Ptr, u32, u32, f32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Bits(1), Sample(3)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), Bits(1), Sample(3)]),
                Answer(0x004e_59f0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(2, 4),
                Set32(Member(5, 0x30), Zero),
                Answer(0x004e_59f0, &[At(5)]),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0049_c680, &[Bits(1)]),
                Answer(0x0045_2370, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(11, 0), Zero),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0049_c680, &[Bits(1)]),
                Answer(0x0045_2370, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), Bits(0x3432_0000), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3432_0000)),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8)]),
                Answer(0x0063_17a0, &[At(8)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3c32_0000)),
                Set32(Member(11, 0), Zero),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0076_b660, &[Sample(16)]),
                Answer(0x0045_2370, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3c32_0000)),
                Set32(Member(11, 0), Zero),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Bits(4)]),
                Answer(0x0049_c680, &[Zero]),
                Answer(0x0076_b660, &[Sample(15)]),
                Answer(0x0045_2370, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3c32_0000)),
                Set32(Member(11, 0), Zero),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Bits(4)]),
                Answer(0x0049_c680, &[Zero]),
                Answer(0x0076_b660, &[Sample(15)]),
                Answer(0x0045_2370, &[Bits(0x80)]),
                Slot(2, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3c32_0010)),
                Set32(Member(11, 0), Bits(0x1000)),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Bits(4)]),
                Answer(0x0049_c680, &[Zero]),
                Answer(0x0076_b660, &[Sample(15)]),
                Answer(0x0045_2370, &[Bits(0x80)]),
                Slot(2, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0045_23e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0200_0000), At(2), Sample(3)]),
                Region(5, 0x34),
                Region(8, 4),
                Region(11, 4),
                Region(2, 4),
                Region(20, 4),
                Set32(Member(5, 0x30), Bits(8)),
                Set32(Member(8, 0), Bits(0x3c32_0010)),
                Set32(Member(11, 0), Bits(0x1000)),
                Answer(0x004e_59f0, &[At(5)]),
                Answer(0x007b_52d0, &[Bits(8), Zero]),
                Answer(0x0063_17a0, &[At(8), At(11)]),
                Slot(2, 0x100, &[Bits(4)]),
                Answer(0x0049_c680, &[Zero]),
                Answer(0x0076_b660, &[Sample(15)]),
                Answer(0x0045_2370, &[Bits(0x80)]),
                Slot(2, 0x1d0, &[Bits(0x8000_0000), At(20)]),
                Answer(0x0045_23e0, &[Bits(0x10)]),
                Slot(20, 0xc, &[Sample(21)]),
                Answer(0x0057_8170, &[Sample(22)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_water_system_initialize_grey_texture_paths() {
    Diff::new(entry!(0x004e_d290, reference_queries::tes_water_system_initialize_grey_texture(Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0)]), Region(6,4), Region(8,4), Region(15,4), Set32(Global(0x0101_6248),Sample(9)), Answer(0x0040_4eb0, &[Sample(1)]), Answer(0x0041_4430, &[Sample(2), Sample(10)]), Answer(0x004a_0e90, &[Sample(3), At(6), At(8), At(15)]), Answer(0x004a_0ea0, &[Sample(4)]), Answer(0x00b6_e110, &[Sample(5)]), Slot(6,0xb4, &[Sample(7)]), Slot(8,0xac, &[Sample(11)]), Answer(0x00b6_b260, &[Sample(12)]), Answer(0x00b6_b8d0, &[Sample(13)]), Answer(0x00b6_b790, &[Sample(14)]), Slot(15,0xac, &[Sample(16)]), Answer(0x0040_4ee0, &[Sample(17)])]], true).run().assert_same();
}

#[test]
fn tes_object_cell_save_edit_paths() {
    Diff::new(entry!(0x0054_1fd0, reference_queries::tes_object_cell_save_edit(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Global(0x0118_7020), Sample(4)),
                Slot(0, 0x2c, &[Sample(2)]),
                Answer(0x0047_2fe0, &[Sample(3)]),
                Answer(0x0047_3310, &[Sample(6)]),
                Answer(0x0054_2040, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_invoke_node_set_flag_bits_paths() {
    Diff::new(entry!(
        0x0054_6780,
        reference_queries::tesobjectcell_invoke_node_set_flag_bits(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x0043_b370, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x0043_b370, &[Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Slot(0, 0x78, &[Sample(6)]),
                Answer(0x004a_51d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x0043_b370, &[Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0054_6890, &[Sample(5)]),
                Slot(0, 0x78, &[Sample(6)]),
                Answer(0x004a_51d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x0043_b370, &[Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0054_6890, &[Sample(5)]),
                Slot(0, 0x78, &[Sample(6)]),
                Answer(0x004a_51d0, &[Sample(7)]),
                Answer(0x0063_f790, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_set_detach_time_paths() {
    Diff::new(entry!(
        0x0054_6b10,
        reference_queries::tes_object_cell_set_detach_time(Ptr, u32, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Zero]),
                Answer(0x0054_4c60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Zero]),
                Answer(0x0054_4c60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Zero]),
                Answer(0x0054_4c60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Bits(0x80)]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x4c, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8)]),
                Answer(0x0042_5fd0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Bits(0x8000_0000)]),
                Answer(0x0054_4c60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Bits(0x4000_0000)]),
                Answer(0x0054_4c60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Bits(0xffff_ff80)]),
                Answer(0x0054_4c60, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Bits(0xffff_ff80)]),
                Answer(0x0054_4c60, &[Bits(0x0800_0000)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80), Zero]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Sample(3)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0046_10d0, &[Sample(5)]),
                Answer(0x0042_1850, &[Sample(6)]),
                Slot(0, 0x48, &[Sample(8), Sample(12)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_4c30, &[Bits(0x7f)]),
                Answer(0x0054_4c60, &[Bits(0xffff_ff80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_create_canopy_shadow_mask_for_cell_paths() {
    Diff::new(entry!(0x0054_7830, reference_queries::tes_object_cell_create_canopy_shadow_mask_for_cell(Ptr, Ptr, Ptr) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS).with_paths(&[&[Arguments(&[Zero, At(1), Zero]), Region(1,4)], &[Arguments(&[Bits(4), At(1), Zero]), Region(1,4), Answer(0x0042_5fd0, &[Bits(8)])], &[Arguments(&[Bits(4), At(1), Zero]), Region(1,4), Answer(0x0042_5fd0, &[Zero]), Answer(0x004b_c3f0, &[Zero])], &[Arguments(&[Bits(4), At(1), At(2)]), Region(1,4), Region(2,4), Region(16,4), Region(17,4), Region(11,4), Region(15,8), Set8(Global(0x011f_4ac0),Sample(6)), Set32(Global(0x011a_b3c8),Sample(7)), Set8(Global(0x011a_b3c4),Sample(8)), Set32(Member(2,0),At(15)), Set32(Member(15,0),Bits(0xc020_0001)), Set32(Member(15,4),Zero), Answer(0x0042_5fd0, &[Zero]), Answer(0x004b_c3f0, &[Bits(0x8000_0000)]), Answer(0x0043_c4b0, &[Sample(9)]), Answer(0x0043_8170, &[Sample(10)]), Answer(0x00a7_fc00, &[At(11)]), Answer(0x0043_81b0, &[Sample(12)]), Answer(0x0046_10d0, &[Sample(13)]), Answer(0x0041_c490, &[Sample(14)]), Answer(0x0059_bb30, &[At(16)]), Slot(16,0x9c, &[At(17)]), Slot(17,0x4c, &[Sample(18)]), Slot(11,0x98, &[Bits(0x5e3d_5f0f)])], &[Arguments(&[Bits(4), At(1), At(2)]), Region(1,4), Region(2,4), Region(16,4), Region(17,4), Region(11,4), Region(15,8), Region(21,4), Set8(Global(0x011f_4ac0),Sample(6)), Set32(Global(0x011a_b3c8),Sample(7)), Set8(Global(0x011a_b3c4),Sample(8)), Set32(Member(2,0),At(15)), Set32(Member(15,0),Bits(0x4000_0006)), Set32(Member(15,4),At(21)), Answer(0x0042_5fd0, &[Zero]), Answer(0x004b_c3f0, &[Bits(0x8000_0000)]), Answer(0x0043_c4b0, &[Sample(9)]), Answer(0x0043_8170, &[Sample(10)]), Answer(0x00a7_fc00, &[At(11)]), Answer(0x0043_81b0, &[Sample(12)]), Answer(0x0046_10d0, &[Sample(13)]), Answer(0x0041_c490, &[Sample(14)]), Answer(0x0059_bb30, &[At(16)]), Slot(16,0x9c, &[At(17)]), Slot(17,0x4c, &[Sample(18)]), Slot(11,0x98, &[Bits(0x0aaa_aaab)])]], false).run().assert_same();
}

#[test]
fn tesobjectcell_update_cell_persistent_flag_paths() {
    Diff::new(entry!(
        0x0054_8740,
        reference_queries::tesobjectcell_update_cell_persistent_flag(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x24),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0055_16c0, &[Bits(1)]),
                Answer(0x0054_1ac0, &[Sample(4)]),
                Answer(0x0096_04f0, &[Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
                Answer(0x0054_1ae0, &[Sample(7)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_d390, &[Sample(9)]),
                Answer(0x0045_16b0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x24),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0055_16c0, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(15)]),
                Answer(0x0096_04f0, &[Sample(16)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
                Slot(1, 0x228, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(19)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0045_16b0, &[Bits(1)]),
                Answer(0x0057_28c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 4),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0055_16c0, &[Bits(0x80)]),
                Answer(0x0054_1ac0, &[Sample(4)]),
                Answer(0x0096_04f0, &[Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
                Answer(0x0054_1ae0, &[Sample(7)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_d390, &[Sample(9)]),
                Answer(0x0045_16b0, &[Zero]),
                Slot(0, 0xc8, &[Sample(12)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 0x24),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0055_16c0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0054_ca90, &[Sample(14)]),
                Answer(0x0054_1ac0, &[Sample(15)]),
                Answer(0x0096_04f0, &[Sample(16)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
                Slot(1, 0x228, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(19)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0045_16b0, &[Bits(1)]),
                Answer(0x0057_28c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 0x24),
                Set32(Member(1, 0x20), Bits(1)),
                Answer(0x0055_16c0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0054_ca90, &[Sample(14)]),
                Answer(0x0054_1ac0, &[Sample(15)]),
                Answer(0x0096_04f0, &[Sample(16)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
                Slot(1, 0x228, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(19)]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
                Answer(0x0057_28c0, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 4),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0055_16c0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0054_ca90, &[Sample(14)]),
                Answer(0x0054_1ac0, &[Sample(15)]),
                Answer(0x0096_04f0, &[Sample(16)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
                Slot(1, 0x228, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(19)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0045_16b0, &[Zero]),
                Slot(0, 0xc8, &[Sample(23)]),
                Answer(0x0057_28c0, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_save_game_test_paths() {
    Diff::new(entry!(
        0x0054_b5b0,
        reference_queries::tes_object_cell_save_game_test(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Zero),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x0100_0000)),
                Set32(Member(5, 8), Bits(0x20)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Zero),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5)]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0087_f3d0, &[Zero]),
                Answer(0x0056_9160, &[Zero]),
                Answer(0x0055_5c20, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0xffff_fffe)),
                Set32(Member(5, 8), Bits(0x20)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Zero),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5)]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0041_8520, &[Bits(0x0002_0000)]),
                Answer(0x004c_e380, &[Sample(8)]),
                Answer(0x0087_f3d0, &[Zero]),
                Answer(0x0056_9160, &[Zero]),
                Answer(0x0055_5c20, &[Sample(18)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x7fff_fffe)),
                Set32(Member(5, 8), Bits(0x20)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Bits(0x8000_0000)),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5), Zero]),
                Answer(0x005d_43c0, &[Sample(6), Sample(22)]),
                Answer(0x0041_8520, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x004c_e380, &[Sample(8), Sample(24)]),
                Answer(0x0087_f3d0, &[Zero]),
                Answer(0x0056_9160, &[Zero, Zero]),
                Answer(0x0055_5c20, &[Sample(18), Sample(33)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x7fff_fffe)),
                Set32(Member(5, 8), Zero),
                Set32(Global(0x0101_7b78), Sample(10)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Bits(0x8000_0000)),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5), Zero]),
                Answer(0x005d_43c0, &[Sample(6), Sample(22)]),
                Answer(0x0041_8520, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x004c_e380, &[Sample(8), Sample(24)]),
                Slot(5, 0x460, &[Sample(11)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(5, 0x22c, &[Bits(0x80)]),
                Answer(0x0056_9160, &[Zero, Zero]),
                Answer(0x0055_5c20, &[Sample(18), Sample(33)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x7fff_fffe)),
                Set32(Member(5, 8), Zero),
                Set32(Global(0x0101_7b78), Sample(10)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Bits(0x8000_0000)),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5), Zero]),
                Answer(0x005d_43c0, &[Sample(6), Sample(22)]),
                Answer(0x0041_8520, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x004c_e380, &[Sample(8), Sample(24)]),
                Slot(5, 0x460, &[Sample(11)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(5, 0x22c, &[Zero]),
                Slot(5, 0x424, &[Sample(14)]),
                Answer(0x0089_d900, &[Sample(15)]),
                Answer(0x0056_9160, &[Zero, Zero]),
                Answer(0x0055_5c20, &[Sample(18), Sample(33)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(5, 0xc),
                Region(19, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x7fff_fffe)),
                Set32(Member(5, 8), Zero),
                Set32(Global(0x0101_7b78), Sample(10)),
                Set32(Member(2, 4), At(19)),
                Set32(Member(19, 0), Bits(0x8000_0000)),
                Set32(Member(19, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x00ec_43fb, &[At(5), Zero]),
                Answer(0x005d_43c0, &[Sample(6), Sample(22)]),
                Answer(0x0041_8520, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x004c_e380, &[Sample(8), Sample(24)]),
                Slot(5, 0x460, &[Sample(11)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(5, 0x22c, &[Zero]),
                Slot(5, 0x424, &[Sample(14)]),
                Answer(0x0089_d900, &[Sample(15)]),
                Answer(0x0056_9160, &[Zero, Bits(0x0040_0000)]),
                Answer(0x0055_5c20, &[Sample(18), Sample(33)]),
                Answer(0x0056_92a0, &[Sample(32)]),
                Answer(0x0054_1ae0, &[Sample(35)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_reference_prepare_56_f700_paths() {
    Diff::new(entry!(
        0x0054_bc10,
        reference_queries::tesobjectcell_invoke_reference_prepare_56_f700(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_af40, &[Sample(1)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(30)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(16, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(16)),
                Set32(Member(16, 0), Zero),
                Set32(Member(16, 4), Zero),
                Answer(0x0054_af40, &[Sample(1)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0054_1ae0, &[Sample(30)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(16, 8),
                Region(17, 0x24),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(16, 4), Zero),
                Answer(0x0054_af40, &[Sample(1)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_f700, &[Sample(18)]),
                Answer(0x0054_9580, &[Bits(1)]),
                Slot(17, 0x1d0, &[Bits(1)]),
                Answer(0x0054_ddd0, &[Bits(1), Sample(23), Sample(26)]),
                Answer(0x0058_6170, &[Sample(24), Sample(27)]),
                Answer(0x006f_cfa0, &[Sample(25)]),
                Answer(0x0092_9260, &[Sample(28)]),
                Answer(0x0054_1ae0, &[Sample(30)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(4, 0x24),
                Region(16, 8),
                Region(17, 0x24),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(16, 4), Zero),
                Answer(0x0054_af40, &[Sample(1)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0056_f700, &[Sample(5), Sample(18)]),
                Answer(0x0054_9580, &[Zero, Bits(1)]),
                Slot(17, 0x1d0, &[Bits(1)]),
                Answer(0x0054_ddd0, &[Bits(1), Sample(23), Sample(26)]),
                Answer(0x0058_6170, &[Sample(24), Sample(27)]),
                Answer(0x006f_cfa0, &[Sample(25)]),
                Answer(0x0092_9260, &[Sample(28)]),
                Answer(0x0054_1ae0, &[Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_cell_fn_5576_c0_paths() {
    Diff::new(entry!(
        0x0054_cd20,
        reference_queries::tesobjectcell_update_cell_fn_5576_c0(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 4),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Zero),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(1), Bits(1)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Slot(6, 0x10, &[Sample(17)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 4),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Zero),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Zero, Bits(1)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Slot(6, 0x10, &[Sample(17)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 4),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40), Bits(1)]),
                Answer(0x0042_26e0, &[Bits(0x80)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Slot(6, 0x10, &[Sample(17)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 0x24),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Bits(1)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x23)]),
                Answer(0x0045_2440, &[Bits(1)]),
                Answer(0x0055_8ba0, &[Sample(22)]),
                Answer(0x0086_7f90, &[Sample(23)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 0x24),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Bits(1)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x23)]),
                Answer(0x0045_2440, &[Bits(1)]),
                Answer(0x0055_8ba0, &[Sample(22)]),
                Answer(0x0086_7f90, &[Sample(23)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 4),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40), Zero]),
                Answer(0x0042_26e0, &[Bits(0x80)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Slot(6, 0x228, &[Sample(18)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 0x24),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Zero),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0086_7f90, &[Sample(23)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 0x24),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Bits(0x0080_0000)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x8000_0023)]),
                Answer(0x0086_7f90, &[Sample(23)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xaa),
                Region(4, 8),
                Region(6, 0x24),
                Region(26, 8),
                Region(28, 4),
                Set32(Member(4, 4), Bits(0x0040_0000)),
                Set32(Member(4, 0), At(6)),
                Set32(Global(0x011d_ea3c), Bits(0x344c_0000)),
                Set32(Global(0x011c_3f2c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Bits(0x0080_0000)),
                Set32(Member(26, 4), Zero),
                Set32(Member(26, 0), At(28)),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0055_76c0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(4), Sample(24), At(26), Sample(29), Zero]),
                Answer(0x0055_16c0, &[Bits(0x40)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x23)]),
                Answer(0x0045_2440, &[Zero]),
                Answer(0x0086_7f90, &[Sample(23)]),
                Answer(0x0063_f7b0, &[Sample(25), Sample(30)]),
                Slot(28, 0x228, &[Sample(31)]),
                Answer(0x0054_1ae0, &[Sample(49)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_node_b_paths() {
    Diff::new(entry!(
        0x0055_4a20,
        reference_queries::tesobjectcell_invoke_cell_node_b(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(0x0043_b480, &[Zero, Zero]),
                Answer(0x0045_6fc0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 4),
                Region(8, 4),
                Region(12, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(1),
                        Bits(1),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[Sample(4), Sample(7), At(12), Zero, At(27), Zero],
                ),
                Answer(0x0056_f930, &[At(5), At(8)]),
                Slot(5, 0x2f0, &[Sample(6)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Bits(0x0200_0000)]),
                Slot(27, 0x14, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(12, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(1),
                        Bits(1),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[Sample(4), Sample(7), At(12), Zero, At(27), Zero],
                ),
                Answer(0x0056_f930, &[Zero, At(8)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Bits(0x0200_0000)]),
                Slot(27, 0x14, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(0x0043_b4a0, &[Sample(4), Sample(7), Zero, At(27), Zero]),
                Answer(0x0056_f930, &[Zero, At(8)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(27, 0x14, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(0x0043_b4a0, &[Sample(4), Sample(7), Zero, At(27), Zero]),
                Answer(0x0056_f930, &[Zero, At(8)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(27, 0x14, &[Zero]),
                Answer(0x0045_bad0, &[Bits(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(12, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(0x0043_b4a0, &[Sample(4), Sample(7), At(12), At(27), Zero]),
                Answer(0x0056_f930, &[Zero, At(8)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Zero]),
                Answer(0x0045_bad0, &[Zero, Bits(4)]),
                Slot(27, 0x14, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(12, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Zero,
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(0x0043_b4a0, &[Sample(4), Sample(7), At(12), At(27), Zero]),
                Answer(0x0056_f930, &[Zero, At(8)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Zero]),
                Answer(0x0045_bad0, &[Bits(0x80), Bits(4)]),
                Slot(27, 0x14, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(12, 4),
                Region(22, 4),
                Region(27, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(0x8000),
                        Bits(0x8000_0000),
                        Bits(1),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[
                        Sample(4),
                        Sample(7),
                        At(12),
                        Zero,
                        Bits(0x0008_0000),
                        At(27),
                        Zero,
                    ],
                ),
                Answer(0x0056_f930, &[Zero, At(8), At(22)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Zero]),
                Answer(0x0045_bad0, &[Bits(0x80), Bits(4)]),
                Slot(22, 0x100, &[Bits(1)]),
                Slot(22, 0x2f0, &[Sample(24)]),
                Slot(27, 0x14, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 4),
                Region(12, 4),
                Region(22, 4),
                Region(27, 4),
                Region(32, 4),
                Answer(0x0054_a050, &[Sample(2)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(2),
                        Bits(0x8000_0000),
                        Bits(0x8000),
                        Bits(0x8000_0000),
                        Bits(1),
                        Bits(9),
                        Bits(1),
                        Bits(1),
                        Bits(1),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[
                        Sample(4),
                        Sample(7),
                        At(12),
                        Zero,
                        Bits(0x0008_0000),
                        At(27),
                        Bits(0x0020_0000),
                    ],
                ),
                Answer(0x0056_f930, &[Zero, At(8), At(22), At(32)]),
                Slot(8, 0x2f0, &[Sample(9)]),
                Answer(0x0045_6fc0, &[Sample(10)]),
                Slot(12, 0x14, &[Zero]),
                Answer(0x0045_bad0, &[Bits(0x80), Bits(4)]),
                Slot(22, 0x100, &[Bits(1)]),
                Slot(22, 0x2f0, &[Sample(24)]),
                Slot(27, 0x14, &[Zero]),
                Slot(32, 0x100, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_child_node_paths() {
    Diff::new(entry!(
        0x0055_7990,
        reference_queries::tesobjectcell_invoke_cell_child_node(Ptr, u8, u32)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0045_6fc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0045_6fc0, &[Bits(0x0400_0000)]),
                Answer(0x0043_b480, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(4)]),
                Region(8, 0x24),
                Set32(Member(8, 0x20), Zero),
                Set32(Global(0x011c_a234), Bits(1)),
                Answer(0x0045_6fc0, &[Bits(0x0400_0000)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(0x4000_0000),
                        Bits(1),
                        Bits(3),
                        Bits(2),
                        Bits(3),
                        Zero,
                        Bits(2),
                    ],
                ),
                Answer(0x0043_b4a0, &[Bits(1), Bits(1), Zero, Bits(1)]),
                Answer(0x0056_f930, &[At(8)]),
                Answer(0x0040_1170, &[Bits(0x1e)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(4)]),
                Region(8, 0x24),
                Set32(Member(8, 0x20), Zero),
                Set32(Global(0x011c_a234), Bits(1)),
                Answer(0x0045_6fc0, &[Bits(0x0400_0000)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(0x4000_0000),
                        Bits(1),
                        Bits(3),
                        Bits(2),
                        Bits(3),
                        Bits(2),
                    ],
                ),
                Answer(0x0043_b4a0, &[Bits(1), Bits(1), Zero, Zero]),
                Answer(0x0056_f930, &[At(8)]),
                Answer(0x0040_1170, &[Bits(0x1e)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(4)]),
                Region(8, 0x24),
                Set32(Member(8, 0x20), Zero),
                Set32(Global(0x011c_a234), Bits(1)),
                Answer(0x0045_6fc0, &[Bits(0x0400_0000)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(0x4000_0000),
                        Bits(1),
                        Bits(3),
                        Bits(2),
                        Bits(3),
                        Bits(0x0010_0000),
                        Bits(1),
                        Bits(2),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[Bits(1), Bits(1), Zero, Bits(0x1000_0000), Bits(1)],
                ),
                Answer(0x0056_f930, &[At(8), Zero]),
                Answer(0x0040_1170, &[Bits(0x1e)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(4)]),
                Region(8, 0x24),
                Region(26, 0x24),
                Set32(Member(8, 0x20), Zero),
                Set32(Global(0x011c_a234), Bits(1)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0045_6fc0, &[Bits(0x0400_0000)]),
                Answer(
                    0x0043_b480,
                    &[
                        Bits(0x4000_0000),
                        Bits(1),
                        Bits(3),
                        Bits(2),
                        Bits(3),
                        Bits(0x0010_0000),
                        Bits(1),
                        Bits(2),
                    ],
                ),
                Answer(
                    0x0043_b4a0,
                    &[Bits(1), Bits(1), Zero, Bits(0x1000_0000), Bits(1)],
                ),
                Answer(0x0056_f930, &[At(8), At(26)]),
                Answer(0x0040_1170, &[Bits(0x1e), Bits(0x4000_001e)]),
                Slot(26, 0x1d0, &[Sample(29)]),
                Answer(0x0045_0f90, &[Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_offset_paths() {
    Diff::new(entry!(
        0x0055_93a0,
        reference_queries::tesobjectcell_update_offset(Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), At(2), Sample(3)]),
                Region(1, 4),
                Region(4, 8),
                Region(2, 4),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Bits(1)),
                Answer(0x0055_9900, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Sample(3)]),
                Region(1, 4),
                Region(4, 8),
                Region(2, 4),
                Region(0, 8),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(0x0600_0258)),
                Answer(0x0055_9900, &[Sample(7)]),
                Slot(0, 4, &[Bits(0x8600_024e)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Sample(3)]),
                Region(1, 4),
                Region(4, 8),
                Region(2, 4),
                Region(0, 0xc),
                Region(11, 0x1c),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(0x8600_0250)),
                Set32(Member(0, 8), At(11)),
                Set32(Member(11, 0x14), Zero),
                Set32(Member(11, 0x18), Bits(1)),
                Answer(0x0055_9900, &[Sample(7)]),
                Slot(0, 4, &[Bits(0x8000_0004)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_get_ref_persists_paths() {
    Diff::new(entry!(0x0055_e3f0, reference_queries::tesobjectrefr_query_get_ref_persists(Ptr, Ptr) -> u8)).with_paths(&[&[Arguments(&[Zero, Zero])], &[Arguments(&[Zero, At(1)]), Region(1,4), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Zero)], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x1c), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Bits(8)), Answer(0x0048_39c0, &[Sample(6)]), Answer(0x00ec_43fb, &[Bits(1)]), SlotAt(Member(0,0x18),128,0, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x1c), Region(10,4), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Zero), SlotAt(Member(0,0x18),128,0, &[At(10)]), Slot(10,0x38, &[Sample(11)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x1c), Region(10,4), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Bits(0x0100_0000)), SlotAt(Member(0,0x18),128,0, &[At(10)]), Slot(10,0x38, &[Sample(11)])], &[Arguments(&[Bits(0x3430_0000), At(1)]), Region(1,0x10), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Bits(8)), Answer(0x0048_39c0, &[Sample(6)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x1c), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Bits(8)), Answer(0x0048_39c0, &[Sample(6)]), Answer(0x00ec_43fb, &[Bits(0x2000_0000)]), SlotAt(Member(0,0x18),128,0, &[Bits(0x2000_0000)]), Answer(0x0056_53d0, &[Bits(1)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x1c), Set32(Member(1,0),Bits(2)), Set32(Global(0x0118_7020),Bits(2)), Set32(Member(1,0xc),Bits(8)), Answer(0x0048_39c0, &[Sample(6)]), Answer(0x00ec_43fb, &[Bits(0x2000_0000)]), SlotAt(Member(0,0x18),128,0, &[Bits(0x2000_0000)]), Answer(0x0056_53d0, &[Zero])]], false).run().assert_same();
}

#[test]
fn tes_object_refr_set_animation_paths() {
    Diff::new(
        entry!(0x0057_2e50, reference_queries::tes_object_refr_set_animation(Ptr, u32) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0002_0000)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Bits(0x80)]),
                Answer(0x0048_4b90, &[Sample(3)]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11), Sample(13)]),
                Answer(0x0041_8220, &[Zero]),
                Answer(0x0041_8c40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000)]),
                Region(0, 4),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Zero]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11), Sample(13)]),
                Answer(0x0041_8220, &[Zero]),
                Answer(0x0041_8c40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Bits(1)),
                Slot(0, 0xfc, &[Bits(2)]),
                Slot(0, 0x4c, &[Sample(4)]),
                Slot(5, 0x820, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Zero),
                Slot(0, 0xfc, &[Bits(2)]),
                Slot(0, 0x4c, &[Sample(4)]),
                Slot(5, 0x820, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Bits(0x0010_0000)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Bits(2)]),
                Answer(0x0048_4b90, &[Sample(3)]),
                Answer(0x0093_1920, &[Sample(7)]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11), Sample(13)]),
                Answer(0x0041_8220, &[Zero]),
                Answer(0x0041_8c40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Bits(0x8010_0000)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Bits(2)]),
                Answer(0x0048_4b90, &[Sample(3)]),
                Answer(0x0093_1920, &[Sample(7)]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11), Sample(13)]),
                Answer(0x0041_8220, &[Zero]),
                Answer(0x0041_8c40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x20)]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Bits(0x8010_0000)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Bits(2)]),
                Answer(0x0048_4b90, &[Sample(3)]),
                Answer(0x0093_1920, &[Sample(7)]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11)]),
                Answer(0x0041_8220, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6c),
                Region(5, 0x2c),
                Set32(Member(0, 0x68), At(5)),
                Set32(Member(5, 0x28), Bits(0x8010_0000)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Slot(0, 0xfc, &[Bits(2)]),
                Slot(0, 0x4c, &[Sample(4)]),
                Answer(0x0057_2fa0, &[Sample(10)]),
                Answer(0x005d_43c0, &[Sample(11), Sample(13)]),
                Answer(0x0041_8220, &[Bits(0x40)]),
                Answer(0x0041_adf0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_record_paths() {
    Diff::new(entry!(0x0057_6330, reference_queries::tesobjectrefr_query_record(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x100, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x100, &[Bits(1)]),
                    Slot(0, 0x390, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x100, &[Bits(1)]),
                    Slot(0, 0x390, &[Bits(1)]),
                    Answer(0x0043_fcd0, &[Sample(4)]),
                    Answer(0x004a_ae30, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_query_record_2_paths() {
    Diff::new(
        entry!(0x0057_6390, reference_queries::tesobjectrefr_query_record_2(Ptr, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x100, &[Bits(1)]),
                Slot(0, 0x390, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x100, &[Bits(1)]),
                Slot(0, 0x390, &[Bits(1)]),
                Answer(0x0043_fcd0, &[Sample(4)]),
                Answer(0x004a_ae30, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_terrain_lod_manager_init_grass_paths() {
    Diff::new(entry!(
        0x0057_cf00,
        reference_queries::tes_terrain_lod_manager_init_grass()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(1, 4),
                Region(7, 4),
                Region(8, 4),
                Region(11, 4),
                Region(16, 4),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Zero),
                Set32(Member(2, 0), Zero),
                Set32(Member(1, 0), Zero),
                Set32(Member(7, 0), Zero),
                Set32(Member(8, 0), Zero),
                Set32(Member(11, 0), Bits(0x4000)),
                Set32(Global(0x011c_a434), Sample(15)),
                Set32(Global(0x011c_a438), Sample(19)),
                Set8(Global(0x011c_a430), Sample(24)),
                Answer(0x0040_4eb0, &[Sample(0)]),
                Answer(0x0040_3e20, &[At(1), At(2), At(7), At(8)]),
                Answer(0x0043_d4d0, &[At(11)]),
                Answer(0x0045_0b80, &[At(16)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0057_d090, &[Sample(20)]),
                Answer(0x00a5_b950, &[Sample(21)]),
                Slot(16, 0xf8, &[Sample(22)]),
                Answer(0x00a5_a040, &[Sample(23)]),
                Answer(0x0040_4ee0, &[Sample(25)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(1, 4),
                Region(7, 4),
                Region(8, 4),
                Region(11, 4),
                Region(16, 4),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Zero),
                Set32(Member(2, 0), Zero),
                Set32(Member(1, 0), Zero),
                Set32(Member(7, 0), Zero),
                Set32(Member(8, 0), Zero),
                Set32(Member(11, 0), Bits(0x4000)),
                Set32(Global(0x011c_a434), Sample(15)),
                Set32(Global(0x011c_a438), Sample(19)),
                Set8(Global(0x011c_a430), Sample(24)),
                Answer(0x0040_4eb0, &[Sample(0)]),
                Answer(0x0040_3e20, &[At(1), At(2), At(7), At(8)]),
                Answer(0x0043_d4d0, &[At(11)]),
                Answer(0x0045_0b80, &[At(16)]),
                Answer(0x00aa_13e0, &[Bits(0x0400_0000)]),
                Answer(0x00a5_ecb0, &[Sample(18)]),
                Answer(0x0057_d090, &[Sample(20)]),
                Answer(0x00a5_b950, &[Sample(21)]),
                Slot(16, 0xf8, &[Sample(22)]),
                Answer(0x00a5_a040, &[Sample(23)]),
                Answer(0x0040_4ee0, &[Sample(25)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(1, 4),
                Region(11, 4),
                Region(16, 4),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Bits(0x3ff0_0000)),
                Set32(Member(2, 0), Bits(0x3f80_0000)),
                Set32(Member(1, 0), Bits(0x3f80_0000)),
                Set32(Member(11, 0), Bits(0x0004_b904)),
                Set32(Global(0x011c_a434), Sample(15)),
                Set32(Global(0x011c_a438), Sample(19)),
                Set8(Global(0x011c_a430), Sample(24)),
                Answer(0x0040_4eb0, &[Sample(0)]),
                Answer(0x0040_3e20, &[At(1), At(2)]),
                Answer(0x0043_d4d0, &[At(11)]),
                Answer(0x0045_0b80, &[At(16)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0057_d090, &[Sample(20)]),
                Answer(0x00a5_b950, &[Sample(21)]),
                Slot(16, 0xf8, &[Sample(22)]),
                Answer(0x00a5_a040, &[Sample(23)]),
                Answer(0x0040_4ee0, &[Sample(25)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(1, 4),
                Region(7, 4),
                Region(8, 4),
                Region(11, 4),
                Region(13, 4),
                Region(16, 4),
                Set32(Global(0x0101_1588), Zero),
                Set32(Global(0x0101_158c), Zero),
                Set32(Member(2, 0), Zero),
                Set32(Member(1, 0), Zero),
                Set32(Member(7, 0), Bits(0x3f80_0000)),
                Set32(Member(8, 0), Zero),
                Set32(Member(11, 0), Zero),
                Set32(Global(0x011c_a434), Sample(15)),
                Set32(Global(0x011c_a438), Sample(19)),
                Set8(Global(0x011c_a430), Sample(24)),
                Answer(0x0040_4eb0, &[Sample(0)]),
                Answer(0x0040_3e20, &[At(1), At(2), At(7), At(8)]),
                Answer(0x0043_d4d0, &[At(11), At(13)]),
                Answer(0x0045_0b80, &[At(16)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0057_d090, &[Sample(20)]),
                Answer(0x00a5_b950, &[Sample(21)]),
                Slot(16, 0xf8, &[Sample(22)]),
                Answer(0x00a5_a040, &[Sample(23)]),
                Answer(0x0040_4ee0, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_world_space_load_cell_paths() {
    Diff::new(
        entry!(0x0058_5b30, reference_queries::tes_world_space_load_cell(Ptr, i32, i32) -> Ptr),
    )
    .family(&LEAVES)
    .goes_by_address(&[0x0086_1640])
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Set32(Global(0x011c_3f34), Sample(5)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Bits(2)]),
                Answer(0x0055_1420, &[Bits(1)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Set32(Global(0x011c_3f34), Sample(5)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Set32(Global(0x011c_3f34), Sample(5)),
                Set32(Global(0x011d_e45c), Sample(18)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Bits(2)]),
                Answer(0x0048_4e60, &[Sample(8), Sample(26)]),
                Answer(0x0047_39b0, &[Bits(0x0008_0000), Bits(0x8000_0000)]),
                Answer(0x0058_54f0, &[Bits(4), Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4c90, &[Sample(15)]),
                Answer(0x0058_7670, &[Sample(16)]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0046_01d0, &[Bits(1)]),
                Answer(0x0055_0500, &[Zero]),
                Slot(0, 0x130, &[Sample(48)]),
                Answer(0x005b_5e40, &[Sample(49)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Set32(Global(0x011c_3f34), Sample(5)),
                Set32(Global(0x011d_e45c), Sample(18)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Bits(2)]),
                Answer(0x0048_4e60, &[Sample(8), Sample(26)]),
                Answer(0x0047_39b0, &[Bits(0x0008_0000), Zero]),
                Answer(0x0058_54f0, &[Bits(4)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4c90, &[Sample(15)]),
                Answer(0x0058_7670, &[Sample(16)]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0046_01d0, &[Bits(1)]),
                Answer(0x0055_0500, &[Zero]),
                Slot(0, 0x130, &[Sample(48)]),
                Answer(0x005b_5e40, &[Sample(49)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(38, 0xc),
                Region(30, 4),
                Set32(Global(0x011c_3f34), Sample(5)),
                Set32(Global(0x011d_e45c), Sample(18)),
                Set32(Member(38, 8), Bits(0x4000)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Bits(2)]),
                Answer(0x0048_4e60, &[Sample(8), Sample(26)]),
                Answer(0x0047_39b0, &[Bits(0x0008_0000), Bits(0x8000)]),
                Answer(0x0058_54f0, &[Bits(4), Bits(0x80)]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x0054_15b0, &[Bits(0x344e_0000)]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4c90, &[Sample(15)]),
                Answer(0x0058_7670, &[Sample(16)]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0046_01d0, &[Bits(1)]),
                Answer(0x0055_0500, &[Zero, Bits(1)]),
                Answer(0x0046_2270, &[At(38)]),
                Answer(0x0055_1440, &[Sample(42)]),
                Answer(0x0047_c850, &[Sample(43)]),
                Answer(0x0045_34f0, &[Sample(44), Sample(46)]),
                Slot(30, 0x88, &[Sample(45)]),
                Answer(0x0058_8150, &[Sample(47)]),
                Slot(0, 0x130, &[Sample(48)]),
                Answer(0x005b_5e40, &[Sample(49)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(30, 4),
                Set32(Global(0x011c_3f34), Sample(5)),
                Set32(Global(0x011d_e45c), Sample(18)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Bits(2)]),
                Answer(0x0048_4e60, &[Sample(8), Sample(26)]),
                Answer(0x0047_39b0, &[Bits(0x0008_0000), Bits(0x8000)]),
                Answer(0x0058_54f0, &[Bits(4), Bits(0x80)]),
                Answer(0x0040_1000, &[Zero, Bits(0x0020_0000)]),
                Answer(0x0054_4300, &[Sample(13), Sample(31)]),
                Answer(0x0054_4630, &[Sample(14), Sample(32)]),
                Answer(0x0054_4c90, &[Sample(15), Sample(33)]),
                Answer(0x0058_7670, &[Sample(16), Sample(34)]),
                Answer(0x0086_1640, &[Zero, Bits(1)]),
                Answer(0x0046_01d0, &[Bits(1), Zero]),
                Answer(0x0055_0500, &[Zero, Bits(1)]),
                Answer(0x0054_15b0, &[At(30)]),
                Slot(30, 0x128, &[Sample(36)]),
                Answer(0x0055_1440, &[Sample(42)]),
                Answer(0x0047_c850, &[Sample(43)]),
                Answer(0x0045_34f0, &[Sample(44), Sample(46)]),
                Slot(30, 0x88, &[Sample(45)]),
                Answer(0x0058_8150, &[Sample(47)]),
                Slot(0, 0x130, &[Sample(48)]),
                Answer(0x005b_5e40, &[Sample(49)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(38, 0xc),
                Region(30, 4),
                Set32(Global(0x011c_3f34), Sample(5)),
                Set32(Global(0x011d_e45c), Sample(18)),
                Set32(Member(38, 8), Zero),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0055_04e0, &[Bits(2)]),
                Answer(0x0048_4e60, &[Sample(8), Sample(26)]),
                Answer(0x0047_39b0, &[Bits(0x0008_0000), Bits(0x8000)]),
                Answer(0x0058_54f0, &[Bits(4), Bits(0x80)]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x0054_15b0, &[Bits(0x344e_0000)]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4c90, &[Sample(15)]),
                Answer(0x0058_7670, &[Sample(16)]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0046_01d0, &[Bits(1), Sample(40)]),
                Answer(0x0055_0500, &[Zero, Bits(1)]),
                Answer(0x0046_2270, &[At(38)]),
                Answer(0x0055_1440, &[Sample(42)]),
                Answer(0x0047_c850, &[Sample(43)]),
                Answer(0x0045_34f0, &[Sample(44), Sample(46)]),
                Slot(30, 0x88, &[Sample(45)]),
                Answer(0x0058_8150, &[Sample(47)]),
                Slot(0, 0x130, &[Sample(48)]),
                Answer(0x005b_5e40, &[Sample(49)]),
                Answer(0x0040_4ee0, &[Sample(50)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_player_queue_models_paths() {
    Diff::new(entry!(
        0x0044_1ba0,
        reference_queries::queued_player_queue_models(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Set32(Global(0x011d_ea3c), Sample(4)),
            Answer(0x0040_4eb0, &[Sample(2)]),
            Answer(0x0043_cc60, &[Sample(3)]),
            Answer(0x0095_f210, &[Sample(5)]),
            Answer(0x0044_1560, &[Sample(6)]),
            Answer(0x0040_4ee0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_queue_model_paths() {
    Diff::new(entry!(
        0x0044_3d30,
        reference_queries::model_loader_queue_model(Ptr, Ptr, u32, Ptr, u32, u8, u8, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
                Sample(7),
            ]),
            Answer(0x0052_8cb0, &[Sample(8)]),
            Answer(0x0044_3dc0, &[Sample(9)]),
            Answer(0x0044_cbf0, &[Sample(10)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_queue_model_by_name_paths() {
    Diff::new(entry!(
        0x0044_4040,
        reference_queries::model_loader_queue_model_by_name(Ptr, u32, u32, Ptr, u32, u8, u8, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
                Sample(7),
            ]),
            Answer(0x0052_8cb0, &[Sample(8)]),
            Answer(0x0044_40d0, &[Sample(9)]),
            Answer(0x0044_cbf0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0044_42c0,
        reference_queries::modelloader_invoke_frame_bytes(Ptr, u32, u32, u32, Ptr, u32, u8, u8, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
                Sample(7),
                Sample(8),
            ]),
            Answer(0x0052_8cb0, &[Sample(9)]),
            Answer(0x0044_4350, &[Sample(10)]),
            Answer(0x0044_cbf0, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_frame_bytes_2_paths() {
    Diff::new(entry!(
        0x0044_4540,
        reference_queries::modelloader_invoke_frame_bytes_2(Ptr, Ptr, Ptr, u32, Ptr, u32)
    ))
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
            Answer(0x0052_8cb0, &[Sample(6)]),
            Answer(0x0044_45c0, &[Sample(7)]),
            Answer(0x0044_cbf0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_invoke_frame_bytes_3_paths() {
    Diff::new(entry!(
        0x0044_4d40,
        reference_queries::modelloader_invoke_frame_bytes_3(Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x0052_8cb0, &[Sample(5)]),
            Answer(0x0044_4dc0, &[Sample(6)]),
            Answer(0x0044_cbf0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn biped_anim_remove_all_parts_paths() {
    Diff::new(entry!(
        0x004a_ae70,
        reference_queries::biped_anim_remove_all_parts(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011c_3b3c), Sample(1)),
            Answer(0x004a_aef0, &[Sample(2)]),
            Answer(0x0045_38a0, &[Sample(3)]),
            Answer(
                0x004a_aff0,
                &[
                    Sample(4),
                    Sample(6),
                    Sample(8),
                    Sample(10),
                    Sample(12),
                    Sample(14),
                    Sample(16),
                    Sample(18),
                    Sample(20),
                    Sample(22),
                    Sample(24),
                    Sample(26),
                    Sample(28),
                    Sample(30),
                    Sample(32),
                    Sample(34),
                    Sample(36),
                    Sample(38),
                    Sample(40),
                    Sample(42),
                ],
            ),
            Answer(
                0x004a_b020,
                &[
                    Sample(5),
                    Sample(7),
                    Sample(9),
                    Sample(11),
                    Sample(13),
                    Sample(15),
                    Sample(17),
                    Sample(19),
                    Sample(21),
                    Sample(23),
                    Sample(25),
                    Sample(27),
                    Sample(29),
                    Sample(31),
                    Sample(33),
                    Sample(35),
                    Sample(37),
                    Sample(39),
                    Sample(41),
                    Sample(43),
                ],
            ),
            Answer(0x0045_38c0, &[Sample(44)]),
            Answer(0x004a_af10, &[Sample(45)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_move_exterior_world_paths() {
    Diff::new(entry!(
        0x0055_46a0,
        reference_queries::tes_object_cell_move_exterior_world(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011c_a0d8), Sample(2)),
            Answer(0x0040_4eb0, &[Sample(1)]),
            Answer(0x0055_4720, &[Sample(3)]),
            Answer(0x0040_4ee0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_initialize_offset_paths() {
    Diff::new(
        entry!(0x004a_5250, reference_queries::bgsprimitive_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}
