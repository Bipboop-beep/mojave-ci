//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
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
    ThreadLocal(u32),
}
use Location::*;
impl Location {
    fn addr(self, tls: u32) -> u32 {
        match self {
            Global(a) => a,
            Member(index, offset) => base(index) + offset,
            Before(index, bytes) => base(index) - bytes,
            ThreadLocal(offset) => tls + offset,
        }
    }
}
#[derive(Clone, Copy)]
enum Setup {
    Arguments(&'static [Value]),
    Region(u32, u32),
    Prefix(u32, u32),
    Set8(Location, Value),
    Set16(Location, Value),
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
            Set8(ThreadLocal(offset), _)
            | Set16(ThreadLocal(offset), _)
            | Set32(ThreadLocal(offset), _)
            | SlotAt(ThreadLocal(offset), ..) => {
                allocations.push((tls + offset, WORD));
            }
            Set8(Global(at), _)
            | Set16(Global(at), _)
            | Set32(Global(at), _)
            | SlotAt(Global(at), ..) => {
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
            Region(..) | Prefix(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(tls), v.resolve(seed).to_le_bytes()[0]),
            Set16(at, v) => {
                let [a, b, _, _] = v.resolve(seed).to_le_bytes();
                e.mem.set_u16(at.addr(tls), u16::from_le_bytes([a, b]));
            }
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

use engine_typed::havok::{constraint_context, HAVOK};

#[test]
fn bhk_stiff_spring_constraint_create_clone_paths() {
    Diff::new(
        entry!(0x00cc_5b90, constraint_context::bhk_stiff_spring_constraint_create_clone(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8188), Sample(8)),
                Set32(Global(0x0126_85f4), Sample(9)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[At(4)]),
                Answer(0x00c8_7c30, &[Sample(5)]),
                Answer(0x00c8_9730, &[Sample(10)]),
                Answer(0x00c8_7700, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x00c8_9730, &[Sample(10)]),
                Answer(0x00c8_7700, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_stiff_spring_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cc_5c70, constraint_context::bhk_stiff_spring_constraint_create_cinfo(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[At(5)]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00aa_3e40, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_limits_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cc_6310, constraint_context::bhk_ragdoll_limits_constraint_create_cinfo(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[At(5)]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00aa_3e40, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_constraint_create_cinfo_paths() {
    Diff::new(entry!(0x00cc_6ab0, constraint_context::bhk_ragdoll_constraint_create_cinfo(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[At(5)]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00aa_3e40, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_prismatic_constraint_create_cinfo_paths() {
    Diff::new(entry!(0x00cc_7970, constraint_context::bhk_prismatic_constraint_create_cinfo(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[At(5)]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00aa_3e40, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_fixed_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cc_83b0, constraint_context::bhk_fixed_constraint_create_cinfo(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[At(5)]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00aa_3e40, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_hinge_limits_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cc_8850, constraint_context::bhk_hinge_limits_constraint_create_cinfo(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[At(5)]),
                Answer(0x00c8_9c80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(5, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00aa_3e40, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkmoppbvtreeshape_construct_paths() {
    Diff::new(entry!(0x00cc_9e60, constraint_context::bhkmoppbvtreeshape_construct() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x14),
                    Set32(Global(0x0126_80f8), Sample(5)),
                    Set32(Global(0x0126_82cc), Sample(6)),
                    Set32(Global(0x0126_8654), Sample(7)),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00c8_7c30, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_create_cinfo_paths() {
    Diff::new(entry!(0x00cc_a2a0, constraint_context::bhk_mopp_bv_tree_shape_create_cinfo(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00aa_3e40, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x10),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00aa_3e40, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00cc_9df0, &[Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_post_init_paths() {
    Diff::new(entry!(
        0x00cc_a450,
        constraint_context::bhk_mopp_bv_tree_shape_post_init(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 8), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
                Answer(0x00c8_76d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 8), Zero),
                Answer(0x00c8_76d0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkextendedmeshshape_construct_paths() {
    Diff::new(entry!(0x00cc_b9a0, constraint_context::bhkextendedmeshshape_construct() -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a5_d3a0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_memory_deallocate_paths() {
    Diff::new(entry!(
        0x00cc_bb50,
        constraint_context::update_memory_deallocate(u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_4060, &[Sample(3), Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_4060, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(6, 4),
                Prefix(6, 1),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), At(6)),
                Answer(0x00aa_4060, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkextendedmeshshape_destruct_paths() {
    Diff::new(entry!(
        0x00cc_c720,
        constraint_context::bhkextendedmeshshape_destruct(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(3, 4),
                Prefix(3, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Answer(0x00ec_5fce, &[Sample(5)]),
                Answer(0x00aa_4060, &[Sample(6)]),
                Answer(0x00a5_d3d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00a5_d3d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_invoke_withdraw_object_paths() {
    Diff::new(entry!(
        0x00cd_1f60,
        constraint_context::hkpphysicscontext_invoke_withdraw_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x50),
                Set32(Before(0, 0x50), Bits(1)),
                Answer(0x00cd_10a0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x50),
                Set32(Before(0, 0x50), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_invoke_withdraw_object_2_paths() {
    Diff::new(entry!(
        0x00cd_1fa0,
        constraint_context::hkpphysicscontext_invoke_withdraw_object_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x54),
                Set32(Before(0, 0x54), Bits(1)),
                Answer(0x00cd_10a0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x54),
                Set32(Before(0, 0x54), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_invoke_withdraw_object_4_paths() {
    Diff::new(entry!(
        0x00cd_2040,
        constraint_context::hkpphysicscontext_invoke_withdraw_object_4(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x5c),
                Set32(Before(0, 0x5c), Bits(1)),
                Answer(0x00cd_10a0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Prefix(0, 0x5c),
                Set32(Before(0, 0x5c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_shape_collection_get_viewer_strings_paths() {
    Diff::new(entry!(
        0x00cd_2fd0,
        constraint_context::bhk_shape_collection_get_viewer_strings(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_86d4), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x2008)),
                Set16(Member(1, 8), Bits(0x2008)),
                Set16(Member(1, 0xe), Bits(0x80)),
                Answer(0x00c8_51c0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ad30, &[Sample(9)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_86d4), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x2008)),
                Set16(Member(1, 8), Bits(0xa008)),
                Answer(0x00c8_51c0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_d330])
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_is_ok_paths() {
    Diff::new(entry!(0x00cd_4af0, constraint_context::hk_matrix3_is_ok(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(2, 4),
                Region(5, 4),
                Region(7, 4),
                Region(1, 4),
                Set8(Member(2, 0), Bits(1)),
                Set8(Member(5, 0), Bits(1)),
                Set8(Member(7, 0), Zero),
                Answer(0x00c7_f4e0, &[At(2), At(5), At(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkmatrix3_query_x87_sqrt_2_paths() {
    Diff::new(entry!(0x00cd_53a0, constraint_context::hkmatrix3_query_x87_sqrt_2(Ptr) -> f64))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Answer(0x00ec_6040, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_step_paths() {
    Diff::new(entry!(
        0x00ce_9840,
        constraint_context::initialize_step(Ptr, Ptr, i32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 0x60),
                Region(0, 0x60),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x3431_0000),
                Bits(0x8000_0001),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_spring_damper_constraint_motor_get_viewer_strings_paths() {
    Diff::new(entry!(
        0x00cf_46e0,
        constraint_context::bhk_spring_damper_constraint_motor_get_viewer_strings(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8740), Sample(3)),
                Set16(Member(1, 0xa), Bits(0x1004)),
                Set16(Member(1, 8), Bits(0x1004)),
                Set16(Member(1, 0xe), Bits(0x100)),
                Answer(0x00a7_d330, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(8)]),
                Answer(0x0096_ae90, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8740), Sample(3)),
                Set16(Member(1, 0xa), Bits(0x1004)),
                Set16(Member(1, 8), Bits(0x9004)),
                Answer(0x00a7_d330, &[Sample(4)]),
                Answer(0x0096_ae90, &[Sample(9)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_d330])
    .run()
    .assert_same();
}

#[test]
fn hkstatisticscollectorutil_update_member_get_struct_class_paths() {
    Diff::new(entry!(0x00cf_62b0, constraint_context::hkstatisticscollectorutil_update_member_get_struct_class(u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,0x12), Region(0,4), Set16(Member(1,0x10),Bits(0x200))], &[Arguments(&[At(0), At(1)]), Region(1,0x12), Region(0,4), Set16(Member(1,0x10),Zero), Set8(Member(1,0xc),Bits(0x33))], &[Arguments(&[At(0), At(1)]), Region(1,0x12), Region(0,4), Set16(Member(1,0x10),Zero), Set8(Member(1,0xc),Bits(0x15))], &[Arguments(&[Bits(0x3430_0000), At(1)]), Region(1,0x12), Set16(Member(1,0x10),Zero), Set8(Member(1,0xc),Bits(0x19)), Answer(0x00d8_6910, &[Sample(5)]), Answer(0x00cf_6380, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn hkstatisticscollectorutil_update_class_get_num_declared_members_paths() {
    Diff::new(entry!(0x00cf_6330, constraint_context::hkstatisticscollectorutil_update_class_get_num_declared_members(u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(4,4), Region(7,4), Region(0,4), Set8(Member(4,0),Bits(0x20)), Set8(Member(7,0),Zero), Answer(0x00d4_6f70, &[Bits(2)]), Answer(0x00d4_6f80, &[Sample(3), Sample(6)]), Answer(0x00cf_62b0, &[At(4), At(7)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x00d4_6f70, &[Bits(0x8000_0001)])], &[Arguments(&[At(0), Sample(1)]), Region(4,4), Region(0,4), Set8(Member(4,0),Bits(0x20)), Answer(0x00d4_6f70, &[Bits(1)]), Answer(0x00d4_6f80, &[Sample(3)]), Answer(0x00cf_62b0, &[At(4)])]], false).run().assert_same();
}

#[test]
fn hkpmultithreadedsimulation_get_offset_paths() {
    Diff::new(
        entry!(0x00d0_2160, constraint_context::hkpmultithreadedsimulation_get_offset(u32, u32) -> bool),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Region(2, 0xf8),
                Region(3, 0x118),
                Set32(Member(0, 0), At(2)),
                Set32(Member(1, 0), At(3)),
                Set8(Member(2, 5), Bits(0x10)),
                Set8(Member(2, 0x20), Bits(0x10)),
                Set32(Member(2, 0xf4), Zero),
                Set8(Member(3, 5), Bits(0x30)),
                Set8(Member(3, 0x40), Bits(0x10)),
                Set32(Member(3, 0x114), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Region(2, 0xf8),
                Region(3, 0x118),
                Set32(Member(0, 0), At(2)),
                Set32(Member(1, 0), At(3)),
                Set8(Member(2, 5), Bits(0x10)),
                Set8(Member(2, 0x20), Bits(0x10)),
                Set32(Member(2, 0xf4), Bits(0x4000_0000)),
                Set8(Member(3, 5), Bits(0x30)),
                Set8(Member(3, 0x40), Bits(0x10)),
                Set32(Member(3, 0x114), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 0xf8),
                Region(3, 0x118),
                Region(10, 0x138),
                Region(11, 0x158),
                Set32(Member(0, 0), At(2)),
                Set32(Member(1, 0), At(3)),
                Set8(Member(2, 5), Bits(0x10)),
                Set8(Member(2, 0x20), Bits(0x10)),
                Set32(Member(2, 0xf4), Bits(0x0140_0900)),
                Set8(Member(3, 5), Bits(0x30)),
                Set8(Member(3, 0x40), Bits(0x10)),
                Set32(Member(3, 0x114), Bits(0x0140_0900)),
                Set32(Member(0, 4), At(10)),
                Set32(Member(1, 4), At(11)),
                Set8(Member(10, 5), Bits(0x50)),
                Set8(Member(10, 0x60), Bits(0x10)),
                Set8(Member(11, 5), Bits(0x70)),
                Set8(Member(11, 0x80), Bits(0x10)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_broad_phase_border_max_position_exceeded_callback_paths() {
    Diff::new(entry!(
        0x00d0_b5f0,
        constraint_context::hkp_broad_phase_border_max_position_exceeded_callback(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x34),
                Region(1, 0xc),
                Set32(Member(0, 0x30), Bits(2)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(1, 8), Zero),
                Answer(0x00c9_1620, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x34),
                Region(1, 0xc),
                Set32(Member(0, 0x30), Bits(2)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(1, 8), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Answer(0x00ca_8420, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0x4000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_continuous_simulation_warp_time_paths() {
    Diff::new(entry!(
        0x00d0_bd00,
        constraint_context::hkp_continuous_simulation_warp_time(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0xc),
                Region(3, 0x38),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 8), At(3)),
                Set32(Member(3, 0x34), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0xc),
                Region(3, 0x38),
                Region(5, 0x74),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 8), At(3)),
                Set32(Member(3, 0x34), Bits(2)),
                Set32(Member(3, 0x30), At(5)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_aabb_tree_query_utils_pair_collector_add_hit_paths() {
    Diff::new(entry!(0x00d1_bcb0, constraint_context::hk_aabb_tree_query_utils_pair_collector_add_hit(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,8), Region(4,0x14), Region(3,0xc), Set32(Member(0,4),At(3)), Set32(Member(3,8),Zero), Set32(Member(3,4),Zero), Set32(Member(3,0),Zero), Answer(0x00c8_5750, &[At(4)]), Answer(0x00c9_0940, &[Sample(8)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,8), Region(4,0x14), Region(3,0xc), Set32(Member(0,4),At(3)), Set32(Member(3,8),Zero), Set32(Member(3,4),Bits(0x0040_0000)), Set32(Member(3,0),Bits(0xfe00_0000)), Answer(0x00c8_5750, &[At(4)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,8), Region(4,0x14), Region(3,0xc), Region(9,0x18), Set32(Member(0,4),At(3)), Set32(Member(3,8),Bits(0x0dbf_be70)), Set32(Member(3,4),Bits(2)), Set32(Member(3,0),At(9)), Answer(0x00c8_5750, &[At(4)])]], false).run().assert_same();
}

#[test]
fn hkp_sphere_motion_set_inertia_inv_local_paths() {
    Diff::new(entry!(
        0x00d1_e320,
        constraint_context::hkp_sphere_motion_set_inertia_inv_local(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0xc008_0000)),
                Set32(Member(1, 0x14), Bits(0x0080_0001)),
                Set32(Member(1, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x5001_0891)),
                Set32(Member(1, 0x14), Bits(0x2081_1222)),
                Set32(Member(1, 0x28), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_motion_set_inertia_local_paths() {
    Diff::new(entry!(
        0x00d1_ed40,
        constraint_context::hkp_character_motion_set_inertia_local(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x0688_0001)),
                Set32(Member(1, 0x14), Bits(0x9301_0000)),
                Set32(Member(1, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x6040_0001)),
                Set32(Member(1, 0x14), Bits(0x70c0_0000)),
                Set32(Member(1, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0xd000_0005)),
                Set32(Member(1, 0x14), Bits(0x8080_0001)),
                Set32(Member(1, 0x28), Bits(0x0800_8000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0xc000_0005)),
                Set32(Member(1, 0x14), Bits(0xc080_0004)),
                Set32(Member(1, 0x28), Bits(0x8000_8002)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_motion_set_inertia_inv_local_paths() {
    Diff::new(entry!(
        0x00d1_edd0,
        constraint_context::hkp_character_motion_set_inertia_inv_local(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x0801_0000)),
                Set32(Member(1, 0x14), Bits(0x2080_0001)),
                Set32(Member(1, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x7f84_0002)),
                Set32(Member(1, 0x14), Bits(0x0080_4000)),
                Set32(Member(1, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x2c),
                Region(0, 0xcc),
                Set32(Member(1, 0), Bits(0x7f84_1802)),
                Set32(Member(1, 0x14), Bits(0x9000_5800)),
                Set32(Member(1, 0x28), Bits(0x1001)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_sampled_height_field_shape_cast_sphere_paths() {
    Diff::new(entry!(
        0x00d2_6120,
        constraint_context::hk_sampled_height_field_shape_cast_sphere(Ptr, Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x38),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Bits(0x00c0_0000)),
                Answer(0x00d2_4b50, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x38),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Zero),
                Answer(0x00d2_4b50, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn nearest_hit_collector_add_ray_hit_paths() {
    Diff::new(entry!(
        0x00d2_61b0,
        constraint_context::nearest_hit_collector_add_ray_hit(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x18),
                Region(0, 0x10),
                Region(5, 0x44),
                Set32(Member(2, 0x10), Bits(0xd002_8c80)),
                Set32(Member(0, 4), Bits(0x1082_8c81)),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(5, 0x40), Bits(4)),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x14),
                Region(0, 8),
                Set32(Member(2, 0x10), Bits(0x5002_8c80)),
                Set32(Member(0, 4), Bits(0x1082_8c81)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_cpu_job_thread_pool_process_all_jobs_paths() {
    Diff::new(entry!(
        0x00d2_cde0,
        constraint_context::hk_cpu_job_thread_pool_process_all_jobs(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x13d),
                Set32(Member(0, 0x130), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x13d),
                Set32(Member(0, 0x130), Bits(2)),
                Answer(0x00d0_4390, &[Sample(6), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_2_paths() {
    Diff::new(entry!(0x00d3_3670, constraint_context::initialize_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x3084),
                    Region(0, 0x1080),
                    Set32(Global(0x0104_da48), Sample(3)),
                    Set32(Member(1, 0x3080), Bits(1)),
                    Answer(0x00ec_44d0, &[Sample(58)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x3084),
                    Region(0, 0x1080),
                    Set32(Global(0x0104_da48), Sample(3)),
                    Set32(Member(1, 0x3080), Zero),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn array_stream_writer_write_paths() {
    Diff::new(
        entry!(0x00d4_6920, constraint_context::array_stream_writer_write(Ptr, u32, i32) -> i32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x2e)]),
                Region(0, 0x10),
                Region(3, 0xc),
                Region(6, 0x14),
                Region(10, 0x11),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 4), Bits(8)),
                Set32(Member(0, 0xc), Bits(0xffff_ffe2)),
                Set32(Member(3, 8), Bits(9)),
                Set32(Member(3, 0), At(10)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Answer(0x00cb_1260, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xe9ac_d966)]),
                Region(0, 0x10),
                Region(3, 0xc),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 4), Bits(0x7681_0022)),
                Set32(Member(0, 0xc), Bits(0x1653_26aa)),
                Set32(Member(3, 8), Bits(0x3682_002d)),
                Set32(Member(3, 0), Zero),
                Answer(0x00cb_1260, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xe9ac_d966)]),
                Region(0, 0x10),
                Region(3, 0xc),
                Region(6, 0x14),
                Region(10, 0x11),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 4), Bits(0xf681_0022)),
                Set32(Member(0, 0xc), Bits(0x1653_26aa)),
                Set32(Member(3, 8), Bits(0x3682_002d)),
                Set32(Member(3, 0), At(10)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00cb_1260, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xe93c_d186)]),
                Region(0, 0x10),
                Region(3, 0xc),
                Region(6, 0x14),
                Region(10, 0x11),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 4), Bits(0xf701_0802)),
                Set32(Member(0, 0xc), Bits(0x16c3_2e8a)),
                Set32(Member(3, 8), Bits(5)),
                Set32(Member(3, 0), At(10)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Answer(0x00cb_1260, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x611c_5186)]),
                Region(0, 0x10),
                Region(3, 0xc),
                Region(10, 0x21),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 4), Bits(0x20)),
                Set32(Member(0, 0xc), Bits(0x9ee3_ae8a)),
                Set32(Member(3, 8), Bits(0x2000_0005)),
                Set32(Member(3, 0), At(10)),
                Answer(0x00cb_1260, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn array_stream_writer_seek_paths() {
    Diff::new(
        entry!(0x00d4_6b30, constraint_context::array_stream_writer_seek(Ptr, i32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x1023_e190), Zero]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9023_e192)),
                Set32(Member(4, 8), Bits(0x2811_f0c9)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1030_e110), Bits(1)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x0072_a19c)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x90a3_82ba)),
                Set32(Member(4, 8), Bits(0x2853_8157)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x801f_8930), Bits(2)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x7fe2_a89c)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9022_2bde)),
                Set32(Member(4, 8), Bits(0x2051_815f)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x801f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x1442_a2b8)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9462_2bd8)),
                Set32(Member(4, 8), Bits(0x2631_815e)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x801f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x9042_a2b8)),
            ],
            &[
                Arguments(&[At(0), Bits(0x001f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Region(4, 8),
                Set32(Member(0, 0xc), Bits(0x1042_a2b8)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x1062_2bd8)),
            ],
            &[
                Arguments(&[At(0), Bits(0x801f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x1042_a2b8)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9062_2bd8)),
                Set32(Member(4, 8), Bits(0x0a31_815e)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x801f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x1042_a2b8)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9062_2bd8)),
                Set32(Member(4, 8), Bits(0x0031_815e)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Answer(0x00ec_61c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x401f_8920), Bits(0x0004_0002)]),
                Region(0, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(0x5042_a2b8)),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 4), Bits(0x9062_2bd8)),
                Set32(Member(4, 8), Bits(0x2031_815e)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_get_step_paths() {
    Diff::new(entry!(0x00d4_9c20, constraint_context::hkpstorageextendedmeshshape_get_step(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Bits(1)])],
                &[Arguments(&[Sample(0), Bits(2)])],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_paths() {
    Diff::new(entry!(0x00d4_b390, constraint_context::get_step(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Sample(1)])],
                &[Arguments(&[Bits(2), Sample(1)])],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_generic_constraint_create_cinfo_paths() {
    Diff::new(entry!(0x00d5_02d0, constraint_context::bhk_generic_constraint_create_cinfo(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[At(5)]),
                    Answer(0x00c8_9c80, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x14),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00aa_3e40, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_argument_paths() {
    Diff::new(entry!(
        0x00d5_1b30,
        constraint_context::update_argument(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(3, 0x14),
                Region(8, 0x18),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(4)),
                Set32(Member(2, 0x20), Bits(4)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[At(3), Zero]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(8, 0x18),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(4)),
                Set32(Member(2, 0x20), Bits(0x8000_0004)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(8, 0x18),
                Region(10, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(5)),
                Set32(Member(2, 0x20), Bits(4)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), At(10)]),
                Answer(0x00c9_0940, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_2_paths() {
    Diff::new(entry!(
        0x00d5_1bc0,
        constraint_context::update_argument_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x28),
                Region(2, 0x14),
                Region(7, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x24), Bits(4)),
                Set32(Member(1, 0x20), Bits(4)),
                Set32(Member(1, 0x1c), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x28),
                Region(7, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x24), Bits(4)),
                Set32(Member(1, 0x20), Bits(0x8000_0004)),
                Set32(Member(1, 0x1c), At(7)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_3_paths() {
    Diff::new(entry!(
        0x00d5_1ef0,
        constraint_context::update_argument_3(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(3, 0x14),
                Region(8, 0x18),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(4)),
                Set32(Member(2, 0x20), Bits(4)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[At(3), Zero]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(8, 0x18),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(4)),
                Set32(Member(2, 0x20), Bits(0x8000_0004)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x28),
                Region(8, 0x18),
                Region(10, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x24), Bits(5)),
                Set32(Member(2, 0x20), Bits(4)),
                Set32(Member(2, 0x1c), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), At(10)]),
                Answer(0x00c9_0940, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_4_paths() {
    Diff::new(entry!(
        0x00d5_1f90,
        constraint_context::update_argument_4(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x28),
                Region(2, 0x14),
                Region(7, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x24), Bits(4)),
                Set32(Member(1, 0x20), Bits(4)),
                Set32(Member(1, 0x1c), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x28),
                Region(7, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x24), Bits(4)),
                Set32(Member(1, 0x20), Bits(0x8000_0004)),
                Set32(Member(1, 0x1c), At(7)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_limits_data_is_valid_paths() {
    Diff::new(
        entry!(0x00d5_2f50, constraint_context::hkp_hinge_limits_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 4),
                Region(1, 4),
                Set32(Global(0x0101_7d00), Sample(2)),
                Set8(Member(3, 0), Zero),
                Answer(0x00cb_2e70, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 4),
                Region(5, 4),
                Region(1, 4),
                Set32(Global(0x0101_7d00), Sample(2)),
                Set8(Member(3, 0), Bits(0x80)),
                Answer(0x00cb_2e70, &[At(3), At(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_height_field_shape_get_viewer_strings_paths() {
    Diff::new(entry!(
        0x00d5_4ed0,
        constraint_context::bhk_height_field_shape_get_viewer_strings(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8f90), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x90)),
                Set16(Member(1, 8), Bits(0x11)),
                Set16(Member(1, 0xe), Bits(3)),
                Answer(0x00c8_51c0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ad30, &[Sample(9)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8f90), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x90)),
                Set16(Member(1, 8), Bits(0x8011)),
                Answer(0x00c8_51c0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_d330])
    .run()
    .assert_same();
}

#[test]
fn hkpextendedmeshshape_query_step_paths() {
    Diff::new(
        entry!(0x00d5_55d0, constraint_context::hkpextendedmeshshape_query_step(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(2, 4),
                Answer(0x00d5_5530, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd0),
                Answer(0x00d5_5530, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_two_pow_minus_32_paths() {
    Diff::new(entry!(
        0x00d5_d660,
        constraint_context::initialize_two_pow_minus_32(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 8),
            Region(1, 0x10),
            Set32(Global(0x0102_29c0), Sample(2)),
            Set32(Global(0x0102_29c4), Sample(3)),
            Set32(Member(0, 4), Bits(0x0148_50ca)),
            Set32(Global(0x0109_9378), Sample(5)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mouse_picking_viewer_consume_command_paths() {
    Diff::new(entry!(
        0x00d6_6e10,
        constraint_context::hkp_mouse_picking_viewer_consume_command(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xb0)]),
                Region(0, 0xc),
                Region(5, 4),
                Set8(Member(5, 0), Bits(1)),
                Answer(0x00dd_ac60, &[Sample(3)]),
                Answer(0x00dd_8fe0, &[Sample(4)]),
                Answer(0x00dd_90e0, &[At(5)]),
                Answer(0x00d6_6d00, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xb0)]),
                Region(0, 0xc),
                Region(5, 4),
                Set8(Member(5, 0), Zero),
                Answer(0x00dd_ac60, &[Sample(3)]),
                Answer(0x00dd_8fe0, &[Sample(4)]),
                Answer(0x00dd_90e0, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xb1)]),
                Region(0, 0xc),
                Region(9, 4),
                Set8(Member(9, 0), Bits(1)),
                Answer(0x00dd_ac60, &[Sample(8)]),
                Answer(0x00dd_90e0, &[At(9)]),
                Answer(0x00d6_6bf0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xb1)]),
                Region(0, 0xc),
                Region(9, 4),
                Set8(Member(9, 0), Zero),
                Answer(0x00dd_ac60, &[Sample(8)]),
                Answer(0x00dd_90e0, &[At(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0xb2)]),
                Answer(0x00d6_6c10, &[Sample(12)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x92)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_step_paths() {
    Diff::new(entry!(
        0x00d6_71b0,
        constraint_context::update_step(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Region(7, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(7, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(0x8000_0004)),
                Set32(Member(0, 8), At(7)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkptoicontactpointviewer_invoke_offset_paths() {
    Diff::new(entry!(
        0x00d6_8670,
        constraint_context::hkptoicontactpointviewer_invoke_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 0x10), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 4),
                Prefix(0, 0x10),
                Set32(Member(1, 0x10), Bits(0x8000_0001)),
                Set32(Global(0x0126_9004), Sample(6)),
                Answer(0x00d6_83b0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn build_jacobian_from_viscous_surface_modifier_paths() {
    Diff::new(entry!(
        0x00d6_c5a0,
        constraint_context::build_jacobian_from_viscous_surface_modifier(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(0, 0x80),
                Region(1, 0x18),
                Region(37, 0x18),
                Region(39, 4),
                Set32(Member(1, 0x14), At(37)),
                Set16(Member(37, 0), Bits(0x20)),
                Set32(Member(37, 0x14), At(39)),
                Set16(Member(39, 0), Zero),
                Answer(0x00d7_2090, &[Sample(41)]),
                Answer(0x00d6_f460, &[Sample(43)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(0, 0x80),
                Region(1, 0x18),
                Region(37, 4),
                Set32(Member(1, 0x14), At(37)),
                Set16(Member(37, 0), Bits(0x16)),
                Answer(0x00d7_2090, &[Sample(41)]),
                Answer(0x00d7_2190, &[Sample(42)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_constraint_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00cc_5ee0,
        constraint_context::bhk_ragdoll_constraint_kill_cinfo(Ptr, u8)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(4)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(2, 4),
                Prefix(2, 4),
                Set32(Member(0, 0xc), At(2)),
                SlotAt(Before(2, 4), 128, 0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_prismatic_constraint_create_data_paths() {
    Diff::new(
        entry!(0x00cc_77e0, constraint_context::bhk_prismatic_constraint_create_data(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 6),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Zero),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Answer(0x00d4_fe80, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Bits(0x8000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_copy_members_paths() {
    Diff::new(entry!(
        0x00cc_9f10,
        constraint_context::bhk_mopp_bv_tree_shape_copy_members(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(3, 0x10),
                Set32(Member(3, 8), Bits(1)),
                Slot(0, 0xb4, &[At(3)]),
                Answer(0x00c9_0510, &[Sample(7)]),
                Answer(0x00ca_4e50, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(3, 0x10),
                Set32(Member(3, 8), Zero),
                Slot(0, 0xb4, &[At(3)]),
                Answer(0x00ca_4e50, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_create_clone_paths() {
    Diff::new(entry!(0x00cc_a1b0, constraint_context::bhk_mopp_bv_tree_shape_create_clone(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Slot(0, 0xc4, &[Sample(12)]),
                    Answer(0x00c8_7700, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(4, 0x14),
                    Region(0, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Global(0x0126_80f8), Sample(9)),
                    Set32(Global(0x0126_82cc), Sample(10)),
                    Set32(Global(0x0126_8654), Sample(11)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[At(4)]),
                    Answer(0x00c8_7c30, &[Sample(5)]),
                    Slot(0, 0xc4, &[Sample(12)]),
                    Answer(0x00c8_7700, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_plane_shape_copy_members_paths() {
    Diff::new(entry!(
        0x00cc_b2b0,
        constraint_context::bhk_plane_shape_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(3, 0x40),
                Set32(Member(2, 0x10), Bits(0x8000_0001)),
                Slot(0, 0xb4, &[At(3)]),
                Answer(0x00c8_4df0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 4),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3f80_0000)),
                Slot(0, 0xb4, &[Bits(0x3433_0000)]),
                Answer(0x00c8_4df0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_plane_shape_create_clone_paths() {
    Diff::new(
        entry!(0x00cc_b4e0, constraint_context::bhk_plane_shape_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00c8_76f0, &[Sample(3)]),
            Answer(0x00cc_b200, &[Sample(4)]),
            Slot(0, 0xc4, &[Sample(5)]),
            Answer(0x00c8_7700, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_pointer_update_stream_get_object_from_link_id_paths() {
    Diff::new(entry!(
        0x00cc_c3b0,
        constraint_context::ni_pointer_update_stream_get_object_from_link_id(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 8),
                Set32(Member(2, 4), Bits(1)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3430, &[Zero]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00c8_4cc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 8),
                Set32(Member(2, 4), Bits(8)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3430, &[Bits(8)]),
                Answer(0x00c8_4cc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 8),
                Set32(Member(2, 4), Zero),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3430, &[Bits(8)]),
                Answer(0x00fd_f1c0, &[Sample(7)]),
                Answer(0x00c8_4cc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(2, 4), At(4)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3430, &[Bits(8)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(4, 4, &[Sample(6)]),
                Answer(0x00fd_f1c0, &[Sample(7)]),
                Answer(0x00c8_4cc0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_memory_system_walk_memory_paths() {
    Diff::new(
        entry!(0x00cd_06d0, constraint_context::hk_free_list_memory_system_walk_memory(Ptr, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x20),
            SlotAt(Member(0, 0x1c), 128, 0x5c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_memory_system_garbage_collect_paths() {
    Diff::new(entry!(
        0x00cd_06e0,
        constraint_context::hk_free_list_memory_system_garbage_collect(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            SlotAt(Member(0, 0x1c), 128, 0x40, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_memory_system_main_quit_paths() {
    Diff::new(entry!(
        0x00cd_07b0,
        constraint_context::hk_free_list_memory_system_main_quit(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0xb3c),
                Region(4, 4),
                Set32(Member(0, 0xb38), Bits(1)),
                Set32(Member(0, 0xb34), Zero),
                Set32(Member(0, 4), At(4)),
                Slot(4, 8, &[Sample(5)]),
                Answer(0x00d5_e960, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x3434_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0xb3c),
                Set32(Member(0, 0xb38), Zero),
                Set32(Member(0, 0xb34), Zero),
                Set32(Member(0, 4), Bits(0x3434_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(0, 0xb3c),
                Set32(Member(0, 0xb38), Zero),
                Set32(Member(0, 0xb34), Zero),
                Set32(Member(0, 4), Bits(0x3434_0000)),
                Slot(0, 0x10, &[Sample(7)]),
                SlotAt(Member(0, 0x1c), 128, 0x40, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_memory_system_thread_quit_paths() {
    Diff::new(entry!(
        0x00cd_0940,
        constraint_context::hk_free_list_memory_system_thread_quit(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 0x24),
                Region(0, 0xdb0),
                Set32(Member(1, 0x20), Bits(0x0df2_df2e)),
                Set32(Member(0, 0xdac), Bits(1)),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Set32(Member(1, 8), Zero),
                SlotAt(Member(0, 0x1c), 128, 8, &[Sample(7)]),
                SlotAt(Member(0, 0xc7c), 129, 0x34, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Zero]),
                Region(1, 0x24),
                Set32(Member(1, 0x20), Bits(0x0df2_df2e)),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 0x24),
                Region(0, 0xdb0),
                Set32(Member(1, 0x20), Bits(0x0df2_df2e)),
                Set32(Member(0, 0xdac), Zero),
                SlotAt(Member(0, 0xc7c), 128, 0x34, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 0x24),
                Region(0, 0xdb0),
                Set32(Member(1, 0x20), Bits(0x0df2_df2e)),
                Set32(Member(0, 0xdac), Bits(0x2000_0000)),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 8), Zero),
                SlotAt(Member(0, 0xc7c), 128, 0x34, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(3)]),
                Region(1, 0x24),
                Region(0, 0xdb0),
                Set32(Member(1, 0x20), Bits(0x0df2_df2e)),
                Set32(Member(0, 0xdac), Bits(0x2000_0000)),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 8), Zero),
                SlotAt(Member(0, 0xc7c), 128, 0x34, &[Sample(9), Sample(12)]),
                Answer(0x00d2_cab0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_visual_debugger_write_step_paths() {
    Diff::new(entry!(
        0x00cd_0e00,
        constraint_context::hk_visual_debugger_write_step(Ptr, u32, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2), Sample(2)]),
                Region(0, 0x14),
                Region(3, 0x18),
                Region(4, 0x10),
                Set32(Member(0, 0x10), At(3)),
                Set32(Member(3, 0x14), At(4)),
                SlotAt(Member(4, 0xc), 128, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Sample(2)]),
                Region(0, 0x14),
                Region(3, 0x18),
                Region(4, 0x1c),
                Region(10, 4),
                Set32(Member(0, 0x10), At(3)),
                Set32(Member(3, 0x14), At(4)),
                SlotAt(Member(4, 0xc), 128, 0x10, &[Bits(0x80)]),
                Answer(0x00d6_0960, &[Sample(7)]),
                Answer(0x00d6_05d0, &[Sample(8)]),
                Answer(0x00d6_09c0, &[Sample(9)]),
                Answer(0x00d6_0800, &[At(10)]),
                Slot(10, 0x14, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_invoke_withdraw_object_3_paths() {
    Diff::new(entry!(
        0x00cd_1ff0,
        constraint_context::hkpphysicscontext_invoke_withdraw_object_3(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Prefix(0, 0x58),
                Set32(Before(0, 0x58), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 0x10),
                Prefix(0, 0x58),
                Set32(Before(0, 0x58), Bits(1)),
                Set32(Member(1, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 0x10),
                Region(3, 4),
                Prefix(0, 0x58),
                Set32(Before(0, 0x58), Bits(1)),
                Set32(Member(1, 0xc), At(3)),
                Slot(3, 0x20, &[Zero]),
                Answer(0x00cd_10a0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 0x10),
                Region(3, 4),
                Prefix(0, 0x58),
                Set32(Before(0, 0x58), Bits(1)),
                Set32(Member(1, 0xc), At(3)),
                Slot(3, 0x20, &[Bits(0xb)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_destruct_paths() {
    Diff::new(entry!(
        0x00cd_27f0,
        constraint_context::hkpphysicscontext_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x38),
            Region(2, 0x14),
            Region(3, 4),
            Region(8, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x34), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x10), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(2), At(8)]),
            Slot(3, 0x10, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x00cf_57d0, constraint_context::destruct(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Region(4, 0x14),
                    Region(6, 4),
                    Prefix(0, 0x10),
                    Set32(Member(4, 0x10), At(6)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(6, 8, &[Sample(7)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4), Prefix(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback_paths() {
    Diff::new(entry!(
        0x00cf_ccb0,
        constraint_context::hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback(
            Ptr, u32, u32, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0x18),
            SlotAt(Member(0, 0x14), 128, 0x40, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback_paths() {
    Diff::new(entry!(
        0x00cf_ccc0,
        constraint_context::hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback(
            Ptr, u32, f32, u32, u32, u32, u32
        )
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
                Sample(5),
                Sample(6),
            ]),
            Region(0, 0x18),
            SlotAt(Member(0, 0x14), 128, 0x44, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_kind_paths() {
    Diff::new(entry!(
        0x00d0_1b40,
        constraint_context::initialize_kind(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(1, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0xc), Bits(7)),
                SlotAt(Member(2, 0x10), 128, 4, &[Bits(0x8000_0065)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(1, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0xc), Bits(7)),
                SlotAt(Member(2, 0x10), 128, 4, &[Bits(0x65)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0x10),
                Region(1, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0xc), Bits(0xf)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpsimulationisland_destruct_paths() {
    Diff::new(entry!(
        0x00d0_7720,
        constraint_context::hkpsimulationisland_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x68),
            Region(2, 0x14),
            Region(3, 4),
            Region(8, 0x14),
            Region(14, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x64), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x50), Bits(0x8000_0000)),
            Set32(Member(14, 0x10), Zero),
            Set32(Member(0, 0x40), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
            Slot(3, 0x10, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_broad_phase_border_deactivate_paths() {
    Diff::new(entry!(
        0x00d0_b570,
        constraint_context::hkp_broad_phase_border_deactivate(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00c9_5800, &[Sample(2)]),
                Answer(
                    0x00d0_7c80,
                    &[
                        Sample(4),
                        Sample(7),
                        Sample(10),
                        Sample(13),
                        Sample(16),
                        Sample(19),
                    ],
                ),
                Answer(
                    0x00c9_05b0,
                    &[
                        Sample(5),
                        Sample(8),
                        Sample(11),
                        Sample(14),
                        Sample(17),
                        Sample(20),
                    ],
                ),
                SlotAt(Member(0, 8), 128, 4, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_motion_set_mass_paths() {
    Diff::new(entry!(
        0x00d1_e670,
        constraint_context::hkp_box_motion_set_mass(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0x10, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_detect_ragdoll_penetration_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00d1_fe70, constraint_context::hka_detect_ragdoll_penetration_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x24), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x20),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x24), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x20),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x24), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x20),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn hk_buffered_stream_writer_seek_paths() {
    Diff::new(entry!(0x00d2_7380, constraint_context::hk_buffered_stream_writer_seek(Ptr, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(0, 8), At(3)),
                    Answer(0x00d2_7210, &[Sample(4)]),
                    Slot(3, 0x1c, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero, Bits(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero, Bits(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(3)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x033f_ffff), Bits(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Bits(0x0340_0000)),
                    Set32(Member(0, 0x14), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_buffered_stream_reader_is_ok_paths() {
    Diff::new(
        entry!(0x00d2_bad0, constraint_context::hk_buffered_stream_reader_is_ok(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x18),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x0200_0000)),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x18),
                Region(4, 4),
                Region(5, 4),
                Region(1, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 8), At(4)),
                Slot(4, 0xc, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_liquid_action_apply_action_paths() {
    Diff::new(entry!(
        0x00d2_c960,
        constraint_context::hk_liquid_action_apply_action(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0xc),
            Region(0, 0x1c),
            Region(3, 0x130),
            Set32(Member(0, 0x18), At(3)),
            Answer(0x00c9_c1d0, &[Sample(8)]),
            SlotAt(Member(3, 0xe0), 128, 0x58, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpbvtreestreamagent_install_table_and_call_paths() {
    Diff::new(entry!(0x00d2_e5a0, constraint_context::hkpbvtreestreamagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, Zero]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d2_def0, &[Sample(8)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(4)]), Region(2,0x14), Region(10,4), Set32(Member(2,0x10),At(10)), Slot(10,0xc, &[Bits(3)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(4)]), Region(2,0x14), Region(10,4), Region(12,0x14), Region(13,4), Region(14,6), Set32(Member(2,0x10),At(10)), Set32(Member(12,0x10),At(13)), Slot(10,0xc, &[Bits(1)]), Answer(0x00c8_5750, &[At(12)]), Slot(13,4, &[At(14)]), Answer(0x00d4_40f0, &[Sample(16)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(4)]), Region(2,0x14), Region(10,4), Region(17,0x14), Region(18,4), Region(19,6), Set32(Member(2,0x10),At(10)), Set32(Member(17,0x10),At(18)), Slot(10,0xc, &[Zero]), Answer(0x00c8_5750, &[At(17)]), Slot(18,4, &[At(19)]), Answer(0x00d2_def0, &[Sample(21)])]], false).run().assert_same();
}

#[test]
fn hkpbvtreestreamagent_install_table_and_call_2_paths() {
    Diff::new(entry!(0x00d2_e7f0, constraint_context::hkpbvtreestreamagent_install_table_and_call_2(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, Zero]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d2_def0, &[Sample(8)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(0x40)]), Region(2,0x14), Region(10,4), Set32(Member(2,0x10),At(10)), Slot(10,0xc, &[Bits(3)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(0x40)]), Region(2,0x14), Region(10,4), Region(12,0x14), Region(13,4), Region(14,6), Set32(Member(2,0x10),At(10)), Set32(Member(12,0x10),At(13)), Slot(10,0xc, &[Bits(1)]), Answer(0x00c8_5750, &[At(12)]), Slot(13,4, &[At(14)]), Answer(0x00d4_40f0, &[Sample(16)])], &[Arguments(&[Sample(0), Sample(1), At(2), Bits(0x40)]), Region(2,0x14), Region(10,4), Region(18,0x14), Region(19,4), Region(20,6), Set32(Member(2,0x10),At(10)), Set32(Member(18,0x10),At(19)), Slot(10,0xc, &[Zero]), Answer(0x00c8_5750, &[At(18)]), Slot(19,4, &[At(20)]), Answer(0x00d2_def0, &[Sample(22)])]], false).run().assert_same();
}

#[test]
fn update_copy_bytes_paths() {
    Diff::new(entry!(
        0x00d3_3600,
        constraint_context::update_copy_bytes(Ptr, u32, u32, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), At(4)]),
                Region(3, 0x3084),
                Region(0, 0x1034),
                Region(4, 4),
                Set32(Member(3, 0x3030), Bits(0x5fc2_d6d7)),
                Set32(Member(0, 0x1030), Bits(0xc000_0002)),
                Set32(Member(3, 0x3080), Zero),
                Slot(4, 0x20, &[Sample(8)]),
                Answer(0x00d3_3330, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Bits(0x3434_0000)]),
                Region(3, 0x3084),
                Region(0, 0x1034),
                Set32(Member(3, 0x3030), Bits(0x5fa2_5c61)),
                Set32(Member(0, 0x1030), Bits(0x5fa2_5c61)),
                Set32(Member(3, 0x3080), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Bits(0x3434_0000)]),
                Region(3, 0x3084),
                Region(0, 0x1034),
                Set32(Member(3, 0x3030), Bits(0x5fa2_5c61)),
                Set32(Member(0, 0x1030), Bits(0x5fa2_5c61)),
                Set32(Member(3, 0x3080), Bits(0x2000)),
                Answer(0x00ec_44d0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_construct_paths() {
    Diff::new(
        entry!(0x00d3_3dd0, constraint_context::hkpconvexlistagent_construct(Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Zero]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d4_40f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0800_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Set32(Member(2, 0x10), At(9)),
                Slot(9, 0xc, &[Bits(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0800_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(11, 0x10), At(12)),
                Slot(9, 0xc, &[Zero]),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d3_3940, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0800_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(17, 0x14),
                Region(18, 4),
                Region(19, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(17, 0x10), At(18)),
                Slot(9, 0xc, &[Bits(1)]),
                Answer(0x00c8_5750, &[At(17)]),
                Slot(18, 4, &[At(19)]),
                Answer(0x00d4_40f0, &[Sample(21)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0800_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(22, 0x14),
                Region(23, 4),
                Region(24, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(22, 0x10), At(23)),
                Slot(9, 0xc, &[Bits(2)]),
                Answer(0x00c8_5750, &[At(22)]),
                Slot(23, 4, &[At(24)]),
                Answer(0x00da_cbd0, &[Sample(26)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_construct_2_paths() {
    Diff::new(
        entry!(0x00d3_43f0, constraint_context::hkpconvexlistagent_construct_2(Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Zero]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d4_40f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x1000_0000)]),
                Region(2, 0x14),
                Region(10, 4),
                Set32(Member(2, 0x10), At(10)),
                Slot(10, 0xc, &[Bits(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x1000_0000)]),
                Region(2, 0x14),
                Region(10, 4),
                Region(12, 0x14),
                Region(13, 4),
                Region(14, 6),
                Set32(Member(2, 0x10), At(10)),
                Set32(Member(12, 0x10), At(13)),
                Slot(10, 0xc, &[Zero]),
                Answer(0x00c8_5750, &[At(12)]),
                Slot(13, 4, &[At(14)]),
                Answer(0x00d3_3940, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x1000_0000)]),
                Region(2, 0x14),
                Region(10, 4),
                Region(17, 0x14),
                Region(18, 4),
                Region(19, 6),
                Set32(Member(2, 0x10), At(10)),
                Set32(Member(17, 0x10), At(18)),
                Slot(10, 0xc, &[Bits(1)]),
                Answer(0x00c8_5750, &[At(17)]),
                Slot(18, 4, &[At(19)]),
                Answer(0x00d4_40f0, &[Sample(21)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x1000_0000)]),
                Region(2, 0x14),
                Region(10, 4),
                Region(23, 0x14),
                Region(24, 4),
                Region(25, 6),
                Set32(Member(2, 0x10), At(10)),
                Set32(Member(23, 0x10), At(24)),
                Slot(10, 0xc, &[Bits(2)]),
                Answer(0x00c8_5750, &[At(23)]),
                Slot(24, 4, &[At(25)]),
                Answer(0x00da_cbd0, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_construct_3_paths() {
    Diff::new(
        entry!(0x00d3_4510, constraint_context::hkpconvexlistagent_construct_3(Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Zero]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d4_40f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Set32(Member(2, 0x10), At(9)),
                Slot(9, 0xc, &[Bits(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(23, 0x14),
                Region(24, 4),
                Region(25, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(23, 0x10), At(24)),
                Slot(9, 0xc, &[Bits(2), Zero]),
                Answer(0x00c8_5750, &[At(23)]),
                Slot(24, 4, &[At(25)]),
                Answer(0x00d3_3940, &[Sample(27)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(28, 0x14),
                Region(29, 4),
                Region(30, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(28, 0x10), At(29)),
                Slot(9, 0xc, &[Bits(2), Bits(1)]),
                Answer(0x00c8_5750, &[At(28)]),
                Slot(29, 4, &[At(30)]),
                Answer(0x00d4_40f0, &[Sample(32)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(34, 0x14),
                Region(35, 4),
                Region(36, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(34, 0x10), At(35)),
                Slot(9, 0xc, &[Bits(2), Bits(2)]),
                Answer(0x00c8_5750, &[At(34)]),
                Slot(35, 4, &[At(36)]),
                Answer(0x00da_cbd0, &[Sample(38)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Set32(Member(2, 0x10), At(9)),
                Slot(9, 0xc, &[Bits(2), Bits(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(11, 0x10), At(12)),
                Slot(9, 0xc, &[Zero]),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d3_3940, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(0x0004_0000)]),
                Region(2, 0x14),
                Region(9, 4),
                Region(17, 0x14),
                Region(18, 4),
                Region(19, 6),
                Set32(Member(2, 0x10), At(9)),
                Set32(Member(17, 0x10), At(18)),
                Slot(9, 0xc, &[Bits(1)]),
                Answer(0x00c8_5750, &[At(17)]),
                Slot(18, 4, &[At(19)]),
                Answer(0x00d4_40f0, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_agent_cleanup_paths() {
    Diff::new(entry!(
        0x00d4_26b0,
        constraint_context::hkp_phantom_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 4),
                Set32(Member(0, 0x1c), Bits(0x1d)),
                Set32(Member(0, 0x14), At(3)),
                Set32(Member(0, 0x20), Zero),
                Slot(3, 0x30, &[Sample(6)]),
                Slot(0, 0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x1c), Bits(0x19)),
                Set32(Member(0, 0x20), Zero),
                Slot(0, 0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(8, 4),
                Set32(Member(0, 0x1c), Bits(0x19)),
                Set32(Member(0, 0x20), Bits(0x1d)),
                Set32(Member(0, 0x18), At(8)),
                Slot(8, 0x30, &[Sample(9)]),
                Slot(0, 0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_class_get_default_paths() {
    Diff::new(entry!(0x00d4_71c0, constraint_context::hk_class_get_default(Ptr, i32, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Zero]),
                    Answer(0x00d4_7130, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Answer(0x00d4_7130, &[Zero]),
                    Answer(0x00d8_6980, &[Sample(4)]),
                    Slot(2, 0x10, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_destruct_paths() {
    Diff::new(entry!(
        0x00d4_ac70,
        constraint_context::hkpstorageextendedmeshshape_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x2c),
            Region(2, 0x14),
            Region(3, 4),
            Region(8, 0x14),
            Region(14, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x28), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x1c), Bits(0x8000_0000)),
            Set32(Member(14, 0x10), Zero),
            Set32(Member(0, 0x10), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
            Slot(3, 0x10, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpstoragemeshshape_destruct_paths() {
    Diff::new(entry!(
        0x00d4_bc00,
        constraint_context::hkpstoragemeshshape_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x50),
            Region(2, 0x14),
            Region(3, 4),
            Region(8, 0x14),
            Region(14, 0x14),
            Region(20, 0x14),
            Region(26, 0x14),
            Region(32, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x4c), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x40), Bits(0x8000_0000)),
            Set32(Member(14, 0x10), Zero),
            Set32(Member(0, 0x34), Bits(0x8000_0000)),
            Set32(Member(20, 0x10), Zero),
            Set32(Member(0, 0x28), Bits(0x8000_0000)),
            Set32(Member(26, 0x10), Zero),
            Set32(Member(0, 0x1c), Bits(0x8000_0000)),
            Set32(Member(32, 0x10), Zero),
            Set32(Member(0, 0x10), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(2), At(8), At(14), At(20), At(26), At(32)]),
            Slot(3, 0x10, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_generic_constraint_cinfo_clone_data_paths() {
    Diff::new(
        entry!(0x00d5_0090, constraint_context::hk_generic_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d5_0c90, &[Sample(8)]),
                Answer(0x00c8_a1b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2)]),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Answer(0x00c8_a1b0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpgenericconstraintdata_update_memory_router_paths() {
    Diff::new(entry!(
        0x00d5_1620,
        constraint_context::hkpgenericconstraintdata_update_memory_router(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(0, 0x40),
            Region(2, 4),
            Region(7, 0x14),
            Region(13, 0x14),
            Region(19, 0x14),
            Set32(Member(1, 0x10), At(2)),
            Set32(Member(0, 0x3c), Zero),
            Set32(Member(7, 0x10), Zero),
            Set32(Member(0, 0x30), Bits(0x8000_0000)),
            Set32(Member(13, 0x10), Zero),
            Set32(Member(0, 0x24), Bits(0x8000_0000)),
            Set32(Member(19, 0x10), Zero),
            Set32(Member(0, 0x18), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
            Slot(2, 0x10, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_get_allocated_size_paths() {
    Diff::new(entry!(0x00d5_f910, constraint_context::hk_free_list_allocator_get_allocated_size(Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Bits(0x40)]), Region(0,0x100), Set32(Member(0,0xfc),Zero), SlotAt(Member(0,0x28),128,0x10, &[Sample(5)])], &[Arguments(&[At(0), Sample(1), Bits(0x7fff_c3e0)]), Region(0,0x2c), SlotAt(Member(0,0x28),128,0x10, &[Sample(5)])], &[Arguments(&[Bits(0x3430_0000), Sample(1), Zero])], &[Arguments(&[At(0), Sample(1), Bits(0x40)]), Region(0,0x100), Region(3,8), Set32(Member(0,0xfc),At(3))]], false).run().assert_same();
}

#[test]
fn hk_free_list_allocator_block_free_paths() {
    Diff::new(entry!(
        0x00d5_f980,
        constraint_context::hk_free_list_allocator_block_free(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(0x5fff_fff2)])],
            &[
                Arguments(&[At(0), Bits(0x40), Bits(0x5fff_fff2)]),
                Region(0, 0x2c),
                Answer(0x00fd_f05c, &[Sample(3)]),
                SlotAt(Member(0, 0x28), 128, 8, &[Sample(10)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x32)]),
                Region(0, 0x100),
                Region(4, 0x2c),
                Region(1, 4),
                Set32(Member(0, 0xfc), At(4)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_buf_alloc_paths() {
    Diff::new(
        entry!(0x00d5_fca0, constraint_context::hk_free_list_allocator_buf_alloc(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xa98),
                Region(4, 0x2c),
                Set32(Member(1, 0), Bits(0x32)),
                Set32(Member(0, 0xfc), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 0x28), Bits(0x2126_fbe2)),
                Set32(Member(4, 0x20), Bits(0x2000_0000)),
                Set32(Member(4, 0x24), Bits(0x2000_0002)),
                Set32(Member(4, 4), Bits(0x43e6_74e5)),
                Set32(Member(0, 0x1c), Bits(0x30e0_0ca5)),
                Set32(Member(0, 0xe8), Bits(0x4045)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0xa94), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00d8_8040, &[Sample(17)]),
                Answer(0x00fd_f100, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xa98),
                Set32(Member(1, 0), Bits(0x628e_2491)),
                Set32(Member(0, 0x1c), Bits(0xfc41_dde0)),
                Set32(Member(0, 0xe8), Bits(0x0004_4622)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(0, 0xa94), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                SlotAt(Member(0, 0x28), 128, 4, &[Sample(13)]),
                Answer(0x00d8_8040, &[Sample(17)]),
                Answer(0x00fd_f100, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xa98),
                Region(4, 0x2c),
                Region(5, 4),
                Set32(Member(1, 0), Bits(0x40)),
                Set32(Member(0, 0xfc), At(4)),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 0x28), Bits(0x8094_008f)),
                Set32(Member(4, 4), Bits(0xf5a9_4480)),
                Set32(Member(0, 0x1c), Bits(0xf41b_43e0)),
                Set32(Member(0, 0xe8), Bits(0x0034_6422)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(0, 0xa94), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00d8_8040, &[Sample(17)]),
                Answer(0x00fd_f100, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xa98),
                Region(4, 0x2c),
                Set32(Member(1, 0), Bits(0x40)),
                Set32(Member(0, 0xfc), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 0x28), Bits(0xb260_47d4)),
                Set32(Member(4, 0x20), Bits(0x8000_0000)),
                Set32(Member(4, 0x24), Bits(0x3c32_0003)),
                Set32(Member(4, 4), Bits(0xbf75_0252)),
                Set32(Member(0, 0x1c), Bits(0x4342_a8e6)),
                Set32(Member(0, 0xe8), Bits(0x7923_1157)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(0, 0xa94), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00dd_7540, &[Sample(10)]),
                Answer(0x00d8_8040, &[Sample(17)]),
                Answer(0x00fd_f100, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xa98),
                Region(4, 0x2c),
                Set32(Member(1, 0), Bits(0x40)),
                Set32(Member(0, 0xfc), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 0x28), Bits(0x3260_47d4)),
                Set32(Member(4, 0x20), Bits(0x8000_0000)),
                Set32(Member(4, 0x24), Bits(0x3c32_0003)),
                Set32(Member(4, 4), Bits(0xbf75_0252)),
                Set32(Member(0, 0x1c), Bits(0x4342_a8e6)),
                Set32(Member(0, 0xe8), Bits(0x7803_1157)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(0, 0xa94), Bits(0x34c0_6872)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00dd_7540, &[Sample(10)]),
                Answer(0x00fd_f100, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn set_contact_point_tag_paths() {
    Diff::new(entry!(
        0x00d6_8940,
        constraint_context::set_contact_point_tag(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Region(3, 4),
            Prefix(0, 0x14),
            Set32(Global(0x0126_9010), Sample(2)),
            Set32(Before(0, 0x14), At(3)),
            Slot(3, 0x10, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_prismatic_constraint_create_clone_paths() {
    Diff::new(entry!(0x00cc_7890, constraint_context::bhk_prismatic_constraint_create_clone(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00cc_7500, &[Sample(4)]),
                Answer(0x00c8_9730, &[Sample(5)]),
                Answer(0x00c8_7700, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_fixed_constraint_destruct_paths() {
    Diff::new(entry!(
        0x00cc_7d00,
        constraint_context::bhk_fixed_constraint_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_8624), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00d5_0020, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkfixedconstraint_construct_paths() {
    Diff::new(entry!(0x00cc_7f10, constraint_context::bhkfixedconstraint_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn bhk_hinge_limits_constraint_destruct_paths() {
    Diff::new(entry!(
        0x00cc_8480,
        constraint_context::bhk_hinge_limits_constraint_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_8630), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_9640, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_transpose_paths() {
    Diff::new(entry!(
        0x00cd_4b60,
        constraint_context::hk_matrix3_transpose(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x28)]], true)
    .run()
    .assert_same();
}

#[test]
fn hkmatrix3_test_frame_bytes_paths() {
    Diff::new(
        entry!(0x00cd_4e90, constraint_context::hkmatrix3_test_frame_bytes(Ptr, f32) -> bool),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Region(11, 4),
            Answer(0x00cd_4e00, &[At(11)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_mul_paths() {
    Diff::new(entry!(
        0x00cd_5680,
        constraint_context::hk_matrix3_mul(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x30),
            Answer(0x00cd_55b0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn set_offset_paths() {
    Diff::new(entry!(
        0x00cf_86e0,
        constraint_context::set_offset(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x24)]], true)
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(
        0x00cf_a7d0,
        constraint_context::initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x74), Region(0, 0x74)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_motion_set_inertia_local_paths() {
    Diff::new(entry!(
        0x00d1_e750,
        constraint_context::hkp_box_motion_set_inertia_local(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xd0), Region(1, 0x2c)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn fill_agent_table_paths() {
    Diff::new(entry!(
        0x00d3_3140,
        constraint_context::fill_agent_table(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x31)]], false)
    .run()
    .assert_same();
}

#[test]
fn copy_convex_list_record_paths() {
    Diff::new(entry!(0x00d3_3330, constraint_context::copy_convex_list_record(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x70), Region(0, 0x70)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpcollectioncollectionagent3_initialize_offset_paths() {
    Diff::new(entry!(
        0x00d3_6270,
        constraint_context::hkpcollectioncollectionagent3_initialize_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x31)]], false)
    .run()
    .assert_same();
}

#[test]
fn hkpcollectioncollectionagent3_update_register_agent3_paths() {
    Diff::new(entry!(
        0x00d3_62c0,
        constraint_context::hkpcollectioncollectionagent3_update_register_agent3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1e23),
            Set8(Global(0x0126_8ad5), Sample(7)),
            Answer(0x00d3_6270, &[Sample(1)]),
            Answer(0x00cf_bd60, &[Sample(2), Sample(3), Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_paths() {
    Diff::new(entry!(
        0x00d3_9840,
        constraint_context::update_frame_bytes(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00cf_bd60, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpsphereboxagent_update_register_agent_paths() {
    Diff::new(entry!(
        0x00d3_cef0,
        constraint_context::hkpsphereboxagent_update_register_agent(u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00cf_bbe0, &[Sample(1), Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_2_paths() {
    Diff::new(entry!(
        0x00d4_1710,
        constraint_context::update_frame_bytes_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00cf_bd60, &[Sample(1), Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_pred_gsk_agent3_cleanup_paths() {
    Diff::new(entry!(0x00d4_1860, constraint_context::hkp_pred_gsk_agent3_cleanup(Ptr, Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0xf),
                Region(0, 4),
                Set8(Member(1, 0xc), Bits(0x80)),
                Set8(Member(1, 0xd), Bits(1)),
                Set8(Member(1, 0xe), Bits(0xe1)),
                Answer(0x00da_d640, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_data_is_valid_paths() {
    Diff::new(
        entry!(0x00d4_f0c0, constraint_context::hkp_stiff_spring_constraint_data_is_valid(Ptr, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x48), Region(1, 4)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_from_paths() {
    Diff::new(entry!(
        0x00d4_f7f0,
        constraint_context::initialize_from(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x50), Region(1, 0x30)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_from_2_paths() {
    Diff::new(entry!(
        0x00d4_f820,
        constraint_context::initialize_from_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x80), Region(1, 0x30)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_generic_constraint_destruct_paths() {
    Diff::new(entry!(
        0x00d5_0020,
        constraint_context::bhk_generic_constraint_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_8f74), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_9640, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_set_transformed_inverse_pos_paths() {
    Diff::new(
        entry!(0x00d5_2140, constraint_context::update_set_transformed_inverse_pos(Ptr, Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x1a),
            Answer(0x00c7_f690, &[Sample(4), Sample(5)]),
            Answer(0x00d5_2000, &[Sample(6)]),
            Answer(0x00d5_20a0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_ball_socket_chain_data_get_constraint_info_paths() {
    Diff::new(entry!(
        0x00d5_3ca0,
        constraint_context::hkp_ball_socket_chain_data_get_constraint_info(Ptr, Ptr)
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
fn hkpcylindershape_initialize_cylinder_radius_paths() {
    Diff::new(entry!(
        0x00d5_73e0,
        constraint_context::hkpcylindershape_initialize_cylinder_radius(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x40)]], true)
    .run()
    .assert_same();
}

#[test]
fn initialize_step_2_paths() {
    Diff::new(entry!(
        0x00d7_2030,
        constraint_context::initialize_step_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x80), Region(0, 0x80)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkmatrix3_query_x87_sqrt_paths() {
    // Row 0 sums to 1.0; row 1's first square rounded to 24 bits is 3 * 2^-24, which ties with
    // 1.0, while its exact square falls below the tie: only the main thread's rounded product
    // (00cd5361 FMULP, then 00cd5366 FADDP and the float store) gives 1 + 2^-23.
    const ONE: u32 = 0x3f80_0000;
    const SQUARE_TIES_WITH_ONE: u32 = 0x39dd_b3d7;
    Diff::new(entry!(0x00cd_5340, constraint_context::hkmatrix3_query_x87_sqrt(Ptr) -> f64))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x00ec_6040, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0), Bits(ONE)),
                    Set32(Member(0, 4), Bits(SQUARE_TIES_WITH_ONE)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x28), Zero),
                    Answer(0x00ec_6040, &[Sample(10)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x00cf_86f0, constraint_context::get_offset(Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x24)]], true)
        .run()
        .assert_same();
}

#[test]
fn invoke_second_paths() {
    Diff::new(entry!(0x00d4_6410, constraint_context::invoke_second(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(
                    0x00cf_bf60,
                    &[
                        Sample(1),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(13),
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
fn sample_stored_height_paths() {
    Diff::new(entry!(0x00d4_9600, constraint_context::sample_stored_height(Ptr, u32, u32) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x242e_0000), Bits(0x3976_b61b)]),
                Region(0, 0x70),
                Region(4, 0x1c),
                Set32(Member(0, 0x68), Bits(0x3831_7089)),
                Set32(Member(0, 0x60), At(4)),
                Set32(Member(0, 0x10), Bits(0x5738_f05a)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_generic_constraint_cinfo_load_binary_paths() {
    Diff::new(
        entry!(0x00d5_0000, constraint_context::hk_generic_constraint_cinfo_load_binary(Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c8_a230, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_generic_constraint_cinfo_save_binary_paths() {
    Diff::new(
        entry!(0x00d5_0010, constraint_context::hk_generic_constraint_cinfo_save_binary(Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c8_a280, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
