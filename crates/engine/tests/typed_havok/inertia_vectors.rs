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
            Region(..) => {}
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

use engine_typed::havok::{inertia_vectors, HAVOK};

#[test]
fn bhkworld_invoke_offset_paths() {
    Diff::new(entry!(
        0x00c6_8e90,
        inertia_vectors::bhkworld_invoke_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(1)),
                Set32(Global(0x011a_fe8c), Bits(1)),
                Answer(0x00c6_8900, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(1)),
                Set32(Global(0x011a_fe8c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mouse_spring_action_copy_cinfo_paths() {
    Diff::new(entry!(
        0x00c8_6d20,
        inertia_vectors::bhk_mouse_spring_action_copy_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x50),
                Region(1, 0x40),
                Set32(Member(0, 8), At(3)),
                Answer(0x00c8_67d0, &[Sample(2)]),
                Answer(0x004b_4db0, &[Sample(10), Sample(11)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x40),
                Answer(0x00c8_67d0, &[Sample(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn weapon_object_update_world_data_paths() {
    Diff::new(entry!(
        0x00c8_8450,
        inertia_vectors::weapon_object_update_world_data(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0x64),
                Set32(Member(0, 8), At(2)),
                Set32(Global(0x011a_9448), Sample(5)),
                Set32(Global(0x011a_944c), Sample(7)),
                Set32(Global(0x011a_9450), Sample(9)),
                Set32(Global(0x011a_9454), Sample(11)),
                Set32(Global(0x011a_9458), Sample(13)),
                Set32(Global(0x011a_945c), Sample(15)),
                Set32(Global(0x011a_9460), Sample(17)),
                Set32(Global(0x011a_9464), Sample(19)),
                Set32(Global(0x011a_9468), Sample(21)),
                Set32(Global(0x011f_426c), Sample(23)),
                Set32(Global(0x011f_4270), Sample(25)),
                Set32(Global(0x011f_4274), Sample(27)),
                Answer(0x0043_9090, &[Bits(1)]),
                Answer(0x00c8_17d0, &[Sample(29)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_17d0, &[Sample(29)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x004d_9ae0, &[Bits(1)]),
                Answer(0x00c8_17d0, &[Sample(29)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkrigidbody_get_action_constraint_paths() {
    Diff::new(entry!(0x00c8_d0d0, inertia_vectors::bhkrigidbody_get_action_constraint(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Region(2, 8),
                    Set32(Member(0, 0x14), Bits(1)),
                    Set32(Member(0, 0x18), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_rigid_body_get_transform_paths() {
    Diff::new(entry!(0x00c8_d280, inertia_vectors::bhk_rigid_body_get_transform(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, At(1)]), Region(1, 0x40)],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(2, 0x130),
                    Region(1, 0x40),
                    Set32(Member(0, 8), At(2)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkrigidbody_initialize_offset_paths() {
    Diff::new(entry!(
        0x00c8_d510,
        inertia_vectors::bhkrigidbody_initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd8),
                Region(1, 0xd4),
                Set8(Member(1, 0xd0), Bits(0x80)),
                Set8(Member(1, 0xd3), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd8),
                Region(1, 0xd4),
                Set8(Member(1, 0xd0), Bits(4)),
                Set8(Member(1, 0xd3), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd8),
                Region(1, 0xd4),
                Set8(Member(1, 0xd0), Zero),
                Set8(Member(1, 0xd3), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd8),
                Region(1, 0xd4),
                Set8(Member(1, 0xd0), Zero),
                Set8(Member(1, 0xd3), Bits(0x40)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpboxshape_initialize_half_extents_paths() {
    Diff::new(entry!(
        0x00c9_db90,
        inertia_vectors::hkpboxshape_initialize_half_extents(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x30),
                Set32(Member(1, 0), Bits(0xbc02_0000)),
                Set32(Member(1, 4), Bits(0x2481_0001)),
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x30),
                Set32(Member(1, 0), Bits(0x5001_0000)),
                Set32(Member(1, 4), Bits(0x1081_0001)),
                Set32(Member(1, 8), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_shape_construct_paths() {
    Diff::new(entry!(0x00c9_ddb0, inertia_vectors::hkp_box_shape_construct(Ptr, Ptr, f32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x30),
                    Region(1, 0x10),
                    Set32(Member(1, 0), Bits(0xc810_0000)),
                    Set32(Member(1, 4), Bits(0x1080_0001)),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x30),
                    Region(1, 0x10),
                    Set32(Member(1, 0), Bits(0x4000_1000)),
                    Set32(Member(1, 4), Bits(0x0080_1001)),
                    Set32(Member(1, 8), Zero),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_construct_paths() {
    Diff::new(entry!(
        0x00cb_9d50,
        inertia_vectors::ni_pointer_construct(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(0x8000_0000), Zero])],
            &[Arguments(&[Sample(0), At(1), Bits(2)]), Region(1, 8)],
            &[Arguments(&[Sample(0), Zero, Bits(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkliquidaction_update_list_clear_paths() {
    Diff::new(entry!(
        0x00cb_c810,
        inertia_vectors::bhkliquidaction_update_list_clear(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), At(1)]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(1, 0), Bits(0x2000_0000)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x2000_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(0x0008_0000)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(2)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(2)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Bits(0x3430_0000)),
                Answer(0x00b4_df30, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Region(6, 8),
                Set32(Member(1, 0), Bits(3)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(2)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(3)),
                Answer(0x00b4_df30, &[Sample(11)]),
                Answer(0x00aa_4060, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(1, 0), Bits(2)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Bits(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkmotoraction_update_unary_copy_cinfo_paths() {
    Diff::new(entry!(
        0x00cc_3320,
        inertia_vectors::bhkmotoraction_update_unary_copy_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x29),
                Region(0, 0xc),
                Region(4, 0x38),
                Set32(Member(0, 8), At(4)),
                Answer(0x00c8_67d0, &[Sample(2)]),
                Answer(0x004b_4db0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x29),
                Answer(0x00c8_67d0, &[Sample(2)]),
                Answer(0x004b_4db0, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_copy_cinfo_paths() {
    Diff::new(entry!(
        0x00cc_9df0,
        inertia_vectors::bhk_mopp_bv_tree_shape_copy_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x44),
                Region(1, 0xc),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 0x40), Bits(1)),
                Set32(Member(3, 0x14), Zero),
                Answer(0x00ca_4e10, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0xc),
                Answer(0x00ca_4e10, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x44),
                Region(1, 0xc),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 0x40), Zero),
                Set32(Member(3, 0x14), Bits(0x1000_0000)),
                Answer(0x00ca_4e10, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x44),
                Region(1, 0x10),
                Region(6, 0x14),
                Region(4, 0x14),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 0x40), At(4)),
                Set32(Member(3, 0x14), At(6)),
                Answer(0x00ca_4e10, &[Sample(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkvisualdebugger_update_array_reserve_paths() {
    Diff::new(entry!(
        0x00cd_1d80,
        inertia_vectors::hkvisualdebugger_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x2000_0000),
                    Bits(0xabf1_3fee),
                    Bits(0x8000_0000),
                    Bits(0x8000_0001),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x3001_4010)),
                Set32(Member(0, 8), Bits(0x0208_0012)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x2000_0000),
                    Bits(0xabf1_3fee),
                    Bits(0x8000_0000),
                    Bits(0x8000_0001),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xb001_4010)),
                Set32(Member(0, 8), Bits(0x0208_0012)),
                Set32(Member(0, 0), Zero),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x2000_0000),
                    Bits(0xabf1_3fee),
                    Bits(0x8000_0000),
                    Bits(0x8000_0001),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x3201_4010)),
                Set32(Member(0, 8), Bits(0x0288_0012)),
                Set32(Member(0, 0), Zero),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(4), Bits(0xabf1_3fee), At(4), Bits(2)]),
                Region(0, 0xc),
                Region(4, 8),
                Region(9, 0x18),
                Set32(Member(0, 4), Bits(0xb201_4013)),
                Set32(Member(0, 8), Bits(0x0288_001a)),
                Set32(Member(0, 0), At(9)),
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
fn hkaskeletonutils_update_interpolate_paths() {
    Diff::new(entry!(
        0x00cd_d480,
        inertia_vectors::hkaskeletonutils_update_interpolate(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Sample(2), Zero, Sample(4)])],
            &[
                Arguments(&[Bits(2), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 8),
                Answer(0x00cd_e740, &[Sample(6), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkaskeletonutils_update_interpolate_2_paths() {
    Diff::new(entry!(
        0x00cd_d4f0,
        inertia_vectors::hkaskeletonutils_update_interpolate_2(u32, u32, u32, f32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
            ])],
            &[
                Arguments(&[Bits(2), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x00cd_e740, &[Sample(5), Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkaskeletonutils_update_interpolate_3_paths() {
    Diff::new(entry!(
        0x00cd_d550,
        inertia_vectors::hkaskeletonutils_update_interpolate_3(u32, u32, u32, u32, f32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Zero,
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ])],
            &[
                Arguments(&[Bits(2), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(1, 4),
                Answer(0x00cd_e740, &[Sample(7), Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_skeleton_utils_get_bone_chain_paths() {
    Diff::new(entry!(0x00cd_e3d0, inertia_vectors::hka_skeleton_utils_get_bone_chain(u32, Ptr, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1), Bits(0x4000), Bits(8), Sample(4)]), Region(5,0x14), Region(1,0x10), Region(8,0x12), Region(14,0x14), Region(0,4), Set32(Member(1,0xc),At(8)), Set16(Member(8,0x10),Bits(0x4000)), Answer(0x00c8_5750, &[At(5), At(14)]), Answer(0x00cd_e940, &[Sample(7), Sample(16)])], &[Arguments(&[At(0), Bits(0x3431_0000), Bits(0x4000), Bits(0x8002), Sample(4)]), Region(14,0x14), Region(0,4), Answer(0x00c8_5750, &[At(14)]), Answer(0x00cd_e940, &[Sample(16)])], &[Arguments(&[At(0), At(1), Bits(0x4000), Bits(8), Sample(4)]), Region(5,0x14), Region(1,0x10), Region(8,0x22), Region(10,0x14), Region(14,0x14), Region(0,4), Set32(Member(1,0xc),At(8)), Set16(Member(8,0x10),Bits(0x10)), Set16(Member(8,0x20),Bits(0x8002)), Answer(0x00c8_5750, &[At(5), At(10), At(14)]), Answer(0x00cd_e940, &[Sample(7), Sample(12), Sample(16)])]], false).run().assert_same();
}

#[test]
fn hk_array_update_array_reserve_paths() {
    Diff::new(entry!(
        0x00cd_e880,
        inertia_vectors::hk_array_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Zero,
                    Bits(0xbfff_d000),
                    Bits(0x8000_0000),
                    Bits(0xc000_0000),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x1400_8203)),
                Set32(Member(0, 8), Bits(0x0c00_0202)),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Zero,
                    Bits(0x3fff_d000),
                    Bits(0x8000_0000),
                    Bits(0xc000_0000),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x1400_8203)),
                Set32(Member(0, 8), Bits(0x0c00_0202)),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Zero,
                    Bits(0x2fff_d000),
                    Bits(0x8000_0000),
                    Bits(0xc000_0000),
                ]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0xb400_8203)),
                Set32(Member(0, 8), Bits(0x0400_0202)),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(8), Bits(0xefff_d000), At(4), Bits(1)]),
                Region(0, 0xc),
                Region(4, 4),
                Region(9, 0x12),
                Set32(Member(0, 4), Bits(0x3400_8202)),
                Set32(Member(0, 8), Bits(0x0400_0202)),
                Set32(Member(0, 0), At(9)),
                Answer(0x00c9_08c0, &[Sample(8)]),
                Answer(0x00d2_cc70, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(8), Bits(0xefff_d000), At(4), Bits(2)]),
                Region(0, 0xc),
                Region(4, 4),
                Region(9, 0x14),
                Set32(Member(0, 4), Bits(0x3400_823f)),
                Set32(Member(0, 8), Bits(0x2400_0222)),
                Set32(Member(0, 0), At(9)),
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
fn hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties_paths() {
    // A sphere of radius 2 and mass 3 with the executable's 2/5 (010290c0) and 4π/3 (010cbf40):
    // the other radii are too small for r³ (00cebad0..00cebada) to show in an f32.
    Diff::new(entry!(0x00ce_ba60, inertia_vectors::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(f32, f32, Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Bits(0x0800_0001), Bits(0x8000_0000), Zero])], &[Arguments(&[Bits(0x8800_0001), Bits(0x2020_0000), Zero])], &[Arguments(&[Bits(0x2000_0001), Bits(0x2020_0000), At(2)]), Region(2,0x50), Set32(Global(0x0102_90c0),Sample(3)), Set32(Global(0x0102_90c4),Sample(4)), Set32(Global(0x010c_bf40),Sample(5)), Set32(Global(0x010c_bf44),Sample(6))], &[Arguments(&[Bits(0x4000_0000), Bits(0x4040_0000), At(2)]), Region(2,0x50), Set32(Global(0x0102_90c0),Bits(0xa000_0000)), Set32(Global(0x0102_90c4),Bits(0x3fd9_9999)), Set32(Global(0x010c_bf40),Bits(0x4000_0000)), Set32(Global(0x010c_bf44),Bits(0x4010_c152))]], true).run().assert_same();
}

#[test]
fn hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties_paths() {
    Diff::new(entry!(0x00ce_ccf0, inertia_vectors::hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties(f32, f32, f32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Bits(0xffb8_0128), Bits(0x8080_0001), Bits(0xfff0_8049), Zero])], &[Arguments(&[Bits(0xffb8_0128), Bits(0x0080_0001), Bits(0xfff0_8049), At(3)]), Region(3,0x20), Set32(Global(0x010c_bf40),Sample(4)), Set32(Global(0x010c_bf44),Sample(5)), Answer(0x00ce_ba60, &[Sample(6), Sample(7)]), Answer(0x00c6_cd00, &[Sample(12)]), Answer(0x00cd_5180, &[Sample(13)]), Answer(0x00ce_bfd0, &[Sample(16)])]], true).run().assert_same();
}

#[test]
fn hkpinertiatensorcomputer_initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00ce_d310,
        inertia_vectors::hkpinertiatensorcomputer_initialize_offset_2(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0), Bits(0x1050_0000)),
                Set32(Member(0, 0x14), Bits(0x9110_0000)),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0), Bits(0x0100_0005)),
                Set32(Member(0, 0x14), Bits(0x4180_0004)),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0), Bits(0x6000_8001)),
                Set32(Member(0, 0x14), Bits(0xe180_0004)),
                Set32(Member(0, 0x28), Bits(0x6080_8000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn sort_pair_list_paths() {
    Diff::new(entry!(0x00d0_2250, inertia_vectors::sort_pair_list(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Bits(0xfc8c_a180)),
                    Set32(Member(0, 4), Bits(0x1fb1_fc53)),
                    Answer(0x00d0_4200, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x10),
                    Region(3, 0x28),
                    Region(4, 0x38),
                    Region(9, 0x48),
                    Region(10, 0x58),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(1, 4), At(4)),
                    Set8(Member(3, 5), Bits(0x10)),
                    Set32(Member(3, 0x24), Bits(1)),
                    Set8(Member(4, 5), Bits(0x20)),
                    Set32(Member(4, 0x34), Zero),
                    Set32(Member(1, 8), At(9)),
                    Set32(Member(1, 0xc), At(10)),
                    Set8(Member(9, 5), Bits(0x30)),
                    Set32(Member(9, 0x44), Bits(1)),
                    Set8(Member(10, 5), Bits(0x40)),
                    Set32(Member(10, 0x54), Zero),
                    Answer(0x00d0_4200, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x10),
                    Region(3, 0x28),
                    Region(4, 0x38),
                    Region(9, 0x48),
                    Region(10, 0x58),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(1, 4), At(4)),
                    Set8(Member(3, 5), Bits(0x10)),
                    Set32(Member(3, 0x24), Bits(0x8000_0001)),
                    Set8(Member(4, 5), Bits(0x20)),
                    Set32(Member(4, 0x34), Zero),
                    Set32(Member(1, 8), At(9)),
                    Set32(Member(1, 0xc), At(10)),
                    Set8(Member(9, 5), Bits(0x30)),
                    Set32(Member(9, 0x44), Bits(1)),
                    Set8(Member(10, 5), Bits(0x40)),
                    Set32(Member(10, 0x54), Zero),
                    Answer(0x00d0_4200, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x10),
                    Region(3, 0x28),
                    Region(4, 0x38),
                    Region(9, 0x48),
                    Region(10, 0x58),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(0x8000_0002)),
                    Set32(Member(1, 0), At(3)),
                    Set32(Member(1, 4), At(4)),
                    Set8(Member(3, 5), Bits(0x10)),
                    Set32(Member(3, 0x24), Bits(0x8000_0001)),
                    Set8(Member(4, 5), Bits(0x20)),
                    Set32(Member(4, 0x34), Zero),
                    Set32(Member(1, 8), At(9)),
                    Set32(Member(1, 0xc), At(10)),
                    Set8(Member(9, 5), Bits(0x30)),
                    Set32(Member(9, 0x44), Bits(1)),
                    Set8(Member(10, 5), Bits(0x40)),
                    Set32(Member(10, 0x54), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkjobqueue_update_offset_paths() {
    Diff::new(entry!(
        0x00d0_44f0,
        inertia_vectors::hkjobqueue_update_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x90),
                Region(1, 0x24),
                Set32(Member(0, 0x8c), Bits(1)),
                Set16(Member(1, 0x22), Bits(2)),
                Answer(0x00d0_43c0, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0002)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x90),
                Region(1, 0x26),
                Set32(Member(0, 0x8c), Bits(2)),
                Set16(Member(1, 0x22), Zero),
                Set16(Member(1, 0x24), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_job_queue_get_queue_index_for_job_paths() {
    Diff::new(
        entry!(0x00d0_4890, inertia_vectors::hk_job_queue_get_queue_index_for_job(Ptr, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x4c),
                Region(1, 4),
                Set32(Member(0, 0x48), Bits(1)),
                Set8(Member(1, 1), Zero),
                Set8(Member(0, 0x38), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x4c),
                Region(1, 4),
                Set32(Member(0, 0x48), Zero),
                Set8(Member(1, 1), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x4c),
                Region(1, 4),
                Set32(Member(0, 0x48), Bits(2)),
                Set8(Member(1, 1), Zero),
                Set8(Member(0, 0x38), Zero),
                Set8(Member(1, 0), Bits(1)),
                Set8(Member(0, 0x3c), Bits(0x41)),
                Set8(Member(0, 0x40), Zero),
                Set8(Member(0, 0x44), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x4c),
                Region(1, 4),
                Set32(Member(0, 0x48), Bits(0x0080_0000)),
                Set8(Member(1, 1), Bits(1)),
                Set8(Member(0, 0x38), Bits(1)),
                Set8(Member(1, 0), Bits(1)),
                Set8(Member(0, 0x3c), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkjobqueue_invoke_offset_paths() {
    Diff::new(entry!(
        0x00d0_4a80,
        inertia_vectors::hkjobqueue_invoke_offset(Ptr, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(1)),
                Answer(0x00d0_4400, &[Sample(3)]),
                Answer(0x00d0_56d0, &[Sample(5), Sample(8)]),
                Answer(0x00d0_4420, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00d0_4400, &[Sample(3)]),
                Answer(0x00d0_56d0, &[Sample(5)]),
                Answer(0x00d0_4420, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(2)),
                Answer(0x00d0_4400, &[Sample(3)]),
                Answer(0x00d0_56d0, &[Sample(5), Sample(8), Sample(10)]),
                Answer(0x00d0_4420, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info_paths() {
    Diff::new(entry!(0x00d2_2120, inertia_vectors::hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x18), Region(5,4), Set16(Member(0,0),Bits(0x20)), Set32(Member(0,0x14),At(5)), Set16(Member(5,0),Zero), Answer(0x00d2_2090, &[Sample(4)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set16(Member(0,0),Zero)], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x18), Region(5,0x18), Region(8,4), Set16(Member(0,0),Bits(0x20)), Set32(Member(0,0x14),At(5)), Set16(Member(5,0),Bits(0x18)), Set32(Member(5,0x14),At(8)), Set16(Member(8,0),Zero), Answer(0x00d2_2090, &[Sample(4), Sample(7)])]], false).run().assert_same();
}

#[test]
fn hkpworldconstraintutil_get_offset_paths() {
    Diff::new(entry!(0x00d2_77f0, inertia_vectors::hkpworldconstraintutil_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(1, 0x18),
                    Region(2, 4),
                    Set32(Member(0, 0x10), At(1)),
                    Set32(Member(1, 0x14), At(2)),
                    Set16(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(1, 0x18),
                    Region(2, 0x18),
                    Region(4, 0x18),
                    Region(6, 4),
                    Set32(Member(0, 0x10), At(1)),
                    Set32(Member(1, 0x14), At(2)),
                    Set16(Member(2, 0), Bits(0x8000)),
                    Set32(Member(2, 0x14), At(4)),
                    Set16(Member(4, 0), Bits(0x4000)),
                    Set32(Member(4, 0x14), At(6)),
                    Set16(Member(6, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_multi_sphere_shape_construct_paths() {
    Diff::new(entry!(0x00d2_a760, inertia_vectors::hkp_multi_sphere_shape_construct(Ptr, u32, i32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x14)],
                &[
                    Arguments(&[At(0), Zero, Bits(0x8000_0000)]),
                    Region(0, 0x14),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2)]),
                    Region(0, 0x40),
                    Region(1, 0x20),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_multi_sphere_shape_get_collision_spheres_impl_paths() {
    Diff::new(entry!(0x00d2_a920, inertia_vectors::hkp_multi_sphere_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x14), Set32(Member(0,0x10),Zero)], &[Arguments(&[At(0), Zero]), Region(0,0x14), Set32(Member(0,0x10),Bits(0x8000_0000))], &[Arguments(&[At(0), At(1)]), Region(0,0x40), Region(1,0x20), Set32(Member(0,0x10),Bits(2))]], false).run().assert_same();
}

#[test]
fn hk_class_retrieve_member_paths() {
    Diff::new(
        entry!(0x00d4_7130, inertia_vectors::hk_class_retrieve_member(Ptr, i32, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(0x8000_0000), Zero, Zero]),
                Answer(0x00d4_6f00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero, Zero]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 4), Zero),
                Answer(0x00d4_6f00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero, Zero]),
                Region(0, 0x20),
                Region(6, 0x24),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x20), Zero),
                Answer(0x00d4_6f00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero, Zero]),
                Region(0, 0x20),
                Region(6, 0x24),
                Region(9, 0x14),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0x1c), Bits(0x8000_0002)),
                Set32(Member(6, 0x20), At(9)),
                Set32(Member(9, 0x10), Bits(0x8000_0000)),
                Answer(0x00d4_6f00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), At(2), At(3)]),
                Region(0, 0x20),
                Region(6, 0x24),
                Region(9, 0x14),
                Region(2, 4),
                Region(3, 4),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0x1c), Bits(0x8000_0002)),
                Set32(Member(6, 0x20), At(9)),
                Set32(Member(9, 0x10), Zero),
                Answer(0x00d4_6f00, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_initialize_slot_paths() {
    Diff::new(entry!(
        0x00c7_4910,
        inertia_vectors::bhkragdollcontroller_initialize_slot(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(4, 0x14),
                Region(14, 4),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), Zero),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 0x14, &[At(14)]),
                Slot(0, 0xc, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 8),
                Region(9, 0xa),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(5, 0), At(9)),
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
fn get_at_get_slot_paths() {
    Diff::new(entry!(0x00c7_4990, inertia_vectors::get_at_get_slot(Ptr, u32, Ptr) -> bool))
        .family(&HAVOK)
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
                    Region(10, 8),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(10)),
                    Set32(Member(10, 0), Zero),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 8),
                    Region(10, 0xa),
                    Region(2, 4),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(10)),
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
fn bhkragdollcontroller_update_resize_paths() {
    Diff::new(entry!(
        0x00c7_a790,
        inertia_vectors::bhkragdollcontroller_update_resize(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Set32(Member(1, 0x48), Zero),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x4c), Bits(4)),
                Set32(Member(0, 0x48), Bits(1)),
                SlotAt(Member(0, 0x40), 128, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Region(10, 4),
                Region(7, 4),
                Set32(Member(1, 0x48), Bits(1)),
                Set32(Member(0, 0x44), Bits(0x3437_0000)),
                Set32(Member(0, 0x4c), Bits(5)),
                Set32(Member(0, 0x48), Bits(0x0020_0000)),
                Set32(Member(1, 0x44), At(10)),
                Answer(0x005e_f6a0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x48),
                Set32(Member(1, 0x48), Zero),
                Set32(Member(0, 0x44), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Region(10, 4),
                Region(7, 4),
                Set32(Member(1, 0x48), Bits(2)),
                Set32(Member(0, 0x44), Bits(0x3437_0000)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x48), Bits(2)),
                Set32(Member(1, 0x44), At(10)),
                Answer(0x005e_f6a0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Region(10, 4),
                Region(7, 4),
                Set32(Member(1, 0x48), Bits(2)),
                Set32(Member(0, 0x44), Bits(0x3437_0000)),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x48), Bits(2)),
                Set32(Member(1, 0x44), At(10)),
                SlotAt(Member(0, 0x40), 128, 4, &[At(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Region(10, 4),
                Region(7, 4),
                Set32(Member(1, 0x48), Bits(2)),
                Set32(Member(0, 0x44), Bits(0x3437_0000)),
                Set32(Member(0, 0x4c), Bits(0x0080_0000)),
                Set32(Member(0, 0x48), Bits(2)),
                Set32(Member(1, 0x44), At(10)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x4c),
                Region(0, 0x50),
                Region(10, 4),
                Region(7, 4),
                Set32(Member(1, 0x48), Bits(2)),
                Set32(Member(0, 0x44), Bits(0x3437_0000)),
                Set32(Member(0, 0x4c), Bits(4)),
                Set32(Member(0, 0x48), Bits(0x8000_0002)),
                Set32(Member(1, 0x44), At(10)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkutilfunctions_update_copy_elements_paths() {
    Diff::new(entry!(
        0x00c8_0b20,
        inertia_vectors::bhkutilfunctions_update_copy_elements(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 0xc),
                Region(2, 8),
                Region(5, 0x18),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), At(5)),
                Answer(0x00c7_fc60, &[Bits(2)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), At(2)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(11, 0x28),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(0x343b_0000)),
                Set32(Member(0, 0xc), Bits(0x0800_0401)),
                Answer(0x00c7_f900, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), At(2)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(11, 0x28),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 4), Bits(0x343b_0000)),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 4, &[At(11)]),
                Answer(0x00c7_f900, &[Sample(12), Sample(13)]),
                Slot(0, 8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), At(2)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(11, 0x28),
                Set32(Member(0, 8), Bits(0x8000_0401)),
                Set32(Member(0, 4), Bits(0x343b_0000)),
                Set32(Member(0, 0xc), Bits(0x8000_0401)),
                Slot(0, 4, &[At(11)]),
                Answer(0x00c7_f900, &[Sample(12), Sample(13)]),
                Slot(0, 8, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkshape_get_slot_paths() {
    Diff::new(entry!(0x00c8_4f50, inertia_vectors::bhkshape_get_slot(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(3, 0x14),
                    Slot(0, 0xcc, &[At(3)]),
                    Slot(3, 0xcc, &[Bits(0x3433_0000)]),
                ],
                &[
                    Arguments(&[Bits(0x3433_0000), Bits(u32::MAX), Sample(2)]),
                    Region(3, 0x14),
                ],
                &[
                    Arguments(&[At(0), Bits(0x7fff_ffff), Sample(2)]),
                    Region(0, 4),
                    Region(3, 0x14),
                    Slot(0, 0xcc, &[At(3)]),
                    Slot(3, 0xcc, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn weapon_object_update_rigid_body_transforms_paths() {
    Diff::new(entry!(
        0x00c8_8520,
        inertia_vectors::weapon_object_update_rigid_body_transforms(u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero]), Answer(0x00c8_02d0, &[Zero])],
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Bits(0x8000_0000), Zero]),
                Region(2, 0x14),
                Set32(Member(2, 8), Bits(1)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00c8_02d0, &[At(2)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Set32(Member(2, 8), Bits(1)),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(1, 0x1c), Zero),
                Answer(0x00c8_02d0, &[At(2)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(6, 0x14),
                Set32(Member(2, 8), Bits(1)),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), Bits(1)),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(6, 0x14),
                Set32(Member(2, 8), Bits(1)),
                Set32(Member(2, 0x10), Bits(0x8000_0000)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), Zero),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(6, 0x14),
                Set32(Member(2, 8), Zero),
                Set32(Member(2, 0x10), Bits(0x8000_0000)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), Bits(0x1000_0000)),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(6, 0x14),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0x10), Bits(0x8000_0000)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), Bits(0x1000_0000)),
                Set32(Member(1, 0x18), Zero),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x9c),
                Region(6, 0x14),
                Region(7, 4),
                Region(4, 4),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0x10), At(4)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(1, 0x18), Bits(0x8000_0000)),
                Set32(Global(0x0126_7b84), Zero),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
                Slot(7, 0xf4, &[Sample(9)]),
                Answer(0x0062_4ad0, &[Sample(10)]),
                Answer(0x00c8_84c0, &[Sample(12)]),
                Answer(0x0062_c250, &[Sample(13)]),
                Answer(0x00a6_df40, &[Sample(14)]),
                Answer(0x004a_3e00, &[Sample(15)]),
                Answer(0x0056_11c0, &[Sample(16)]),
                Answer(0x0040_fbf0, &[Sample(17)]),
                Slot(4, 0xe8, &[Sample(18)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(2, 0x14),
                Region(1, 0x9c),
                Region(6, 0x14),
                Region(7, 4),
                Region(4, 4),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0x10), At(4)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(1, 0x18), Bits(0x8000_0000)),
                Set32(Global(0x0126_7b84), Bits(1)),
                Set32(Global(0x0126_7b80), Sample(20)),
                Answer(0x00c8_02d0, &[At(2)]),
                Answer(0x0065_3290, &[At(6)]),
                Slot(7, 0xf4, &[Sample(9)]),
                Answer(0x0062_4ad0, &[Sample(10)]),
                Answer(0x00c8_84c0, &[Sample(12)]),
                Answer(0x0062_c250, &[Sample(13)]),
                Answer(0x00a6_df40, &[Sample(14)]),
                Answer(0x004a_3e00, &[Sample(15)]),
                Answer(0x0056_11c0, &[Sample(16)]),
                Answer(0x0040_fbf0, &[Sample(17)]),
                Slot(4, 0xe8, &[Sample(18)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn weaponobject_update_interlocked_increment_paths() {
    Diff::new(entry!(
        0x00c8_8990,
        inertia_vectors::weaponobject_update_interlocked_increment(u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0), Bits(2)),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(7)]),
                Answer(0x004e_e840, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Bits(2)),
                Answer(0x00fd_f1c4, &[Bits(0x0100_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0), Bits(3)),
                Set32(Member(1, 0), Bits(3)),
                Answer(0x004e_e840, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0), Zero),
                Set32(Member(1, 0), Bits(3)),
                Answer(0x00fd_f1c0, &[Sample(7)]),
                Answer(0x004e_e840, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 4),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0), At(2)),
                Set32(Member(1, 0), Bits(0x0002_0003)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(6)]),
                Answer(0x00fd_f1c0, &[Sample(7)]),
                Answer(0x004e_e840, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 4),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0), At(2)),
                Set32(Member(1, 0), Zero),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(6)]),
                Answer(0x004e_e840, &[Sample(8)]),
                Answer(0x00aa_4060, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(2, 4),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_register_streamables_paths() {
    Diff::new(
        entry!(0x00c8_d090, inertia_vectors::bhk_rigid_body_register_streamables(Ptr, u32) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5ac0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x00c8_5ac0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(3, 4),
                Set32(Member(0, 0x14), At(3)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c8_5ac0, &[Bits(2)]),
                Slot(3, 0x54, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(3, 4),
                Region(5, 8),
                Region(6, 4),
                Set32(Member(0, 0x14), At(3)),
                Set32(Member(0, 0x18), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), Zero),
                Answer(0x00c8_5ac0, &[Bits(2)]),
                Slot(3, 0x54, &[Sample(4)]),
                Slot(6, 0x54, &[Sample(7)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a8_1fe0])
    .run()
    .assert_same();
}

#[test]
fn bhk_sphere_shape_build_display_geometry_paths() {
    Diff::new(entry!(
        0x00ca_09e0,
        inertia_vectors::bhk_sphere_shape_build_display_geometry(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 0x14),
                Region(1, 4),
                Set32(Member(0, 8), At(3)),
                Set32(Global(0x011b_15c8), Sample(6)),
                Set32(Global(0x0126_8294), Bits(1)),
                Answer(0x00c5_6680, &[Bits(1)]),
                Answer(0x00a5_b950, &[Sample(12)]),
                Slot(1, 0xdc, &[Sample(13)]),
            ],
            &[
                Arguments(&[Zero, At(1), Sample(2)]),
                Region(1, 4),
                Set32(Global(0x010c_72bc), Sample(5)),
                Set32(Global(0x011b_15c8), Sample(6)),
                Set32(Global(0x0126_8294), Bits(1)),
                Answer(0x00c5_6680, &[Bits(1)]),
                Answer(0x00a5_b950, &[Sample(12)]),
                Slot(1, 0xdc, &[Sample(13)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x3431_0000), Sample(2)]),
                Set32(Global(0x010c_72bc), Sample(5)),
                Set32(Global(0x011b_15c8), Sample(6)),
                Answer(0x00c5_6680, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1), Sample(2)]),
                Region(1, 4),
                Set32(Global(0x010c_72bc), Sample(5)),
                Set32(Global(0x011b_15c8), Sample(6)),
                Set32(Global(0x0126_8294), Zero),
                Set32(Global(0x0126_8290), Sample(10)),
                Answer(0x00c5_6680, &[Bits(4)]),
                Answer(0x00a5_b690, &[Sample(9)]),
                Answer(0x00ec_658f, &[Sample(11)]),
                Answer(0x00a5_b950, &[Sample(12)]),
                Slot(1, 0xdc, &[Sample(13)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00c5_6680])
    .run()
    .assert_same();
}

#[test]
fn hk_malleable_constraint_cinfo_clone_data_paths() {
    Diff::new(entry!(
        0x00ca_9bd0,
        inertia_vectors::hk_malleable_constraint_cinfo_clone_data(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 8),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 0x20),
                Region(4, 0x20),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(4, 0xc), Bits(1)),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00ca_9aa0, &[Sample(9)]),
                Answer(0x00cf_4a30, &[Bits(0x8000_0000)]),
                Answer(0x00ca_9b40, &[Sample(13)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
                Answer(0x00d2_1ce0, &[Sample(17)]),
                Answer(0x00c8_a1b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3437_0000), Sample(2)]),
                Region(0, 8),
                Region(4, 0x20),
                Region(7, 0x20),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 0xc), Bits(1)),
                Answer(0x00cf_4a30, &[Bits(0x8000_0000)]),
                Answer(0x00ca_9b40, &[Sample(13)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
                Answer(0x00d2_1ce0, &[Sample(17)]),
                Answer(0x00c8_a1b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3437_0000), Sample(2)]),
                Region(0, 8),
                Region(4, 0x20),
                Region(7, 0x20),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 0xc), Zero),
                Answer(0x00d2_1ce0, &[Sample(17)]),
                Answer(0x00c8_a1b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3437_0000), Sample(2)]),
                Region(0, 8),
                Region(4, 0x20),
                Region(7, 0x20),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 0xc), Bits(0x8000_0000)),
                Answer(0x00cf_4a30, &[Zero]),
                Answer(0x00d2_1ce0, &[Sample(17)]),
                Answer(0x00c8_a1b0, &[Sample(18)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_save_binary_paths() {
    Diff::new(entry!(
        0x00cb_3150,
        inertia_vectors::bhk_rigid_body_t_save_binary(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x40),
            Region(2, 0x50),
            Slot(0, 0xb4, &[At(2)]),
            Answer(0x00c8_d960, &[Sample(19)]),
            Slot(0, 0xa4, &[Sample(20)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_constructor_paths() {
    Diff::new(entry!(0x00cb_38c0, inertia_vectors::bhk_rigid_body_t_constructor(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0xc),
                    Region(12, 0x14),
                    Set32(Global(0x0126_810c), Sample(6)),
                    Set32(Global(0x0126_81fc), Sample(7)),
                    Set32(Global(0x0126_81bc), Sample(10)),
                    Set32(Global(0x0126_83c0), Sample(11)),
                    Set32(Member(1, 8), At(12)),
                    Set32(Member(12, 0x10), Zero),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                    Answer(0x00a2_9680, &[Sample(14), Sample(15)]),
                    Slot(1, 0x8c, &[Sample(19)]),
                    Answer(0x00c8_7760, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00c9_05b0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0xc),
                    Set32(Global(0x0126_810c), Sample(6)),
                    Set32(Global(0x0126_81fc), Sample(7)),
                    Set32(Global(0x0126_81bc), Sample(10)),
                    Set32(Global(0x0126_83c0), Sample(11)),
                    Set32(Member(1, 8), Zero),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                    Slot(1, 0x8c, &[Sample(19)]),
                    Answer(0x00c8_7760, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00c9_05b0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0xc),
                    Region(12, 0x14),
                    Region(16, 0xc),
                    Set32(Global(0x0126_810c), Sample(6)),
                    Set32(Global(0x0126_81fc), Sample(7)),
                    Set32(Global(0x0126_81bc), Sample(10)),
                    Set32(Global(0x0126_83c0), Sample(11)),
                    Set32(Member(1, 8), At(12)),
                    Set32(Member(12, 0x10), At(16)),
                    Set32(Member(16, 8), Bits(1)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                    Answer(0x00a2_9680, &[Sample(14), Sample(15)]),
                    Answer(0x00fd_f1c0, &[Sample(18)]),
                    Slot(1, 0x8c, &[Sample(19)]),
                    Answer(0x00c8_7760, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00c9_05b0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0xc),
                    Region(12, 0x14),
                    Region(16, 0xc),
                    Set32(Global(0x0126_810c), Sample(6)),
                    Set32(Global(0x0126_81fc), Sample(7)),
                    Set32(Global(0x0126_81bc), Sample(10)),
                    Set32(Global(0x0126_83c0), Sample(11)),
                    Set32(Member(1, 8), At(12)),
                    Set32(Member(12, 0x10), At(16)),
                    Set32(Member(16, 8), Zero),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                    Answer(0x00a2_9680, &[Sample(14), Sample(15)]),
                    Slot(1, 0x8c, &[Sample(19)]),
                    Answer(0x00c8_7760, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00c9_05b0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0xc),
                    Region(12, 0x14),
                    Region(16, 0xc),
                    Region(17, 4),
                    Set32(Global(0x0126_810c), Sample(6)),
                    Set32(Global(0x0126_81fc), Sample(7)),
                    Set32(Global(0x0126_81bc), Sample(10)),
                    Set32(Global(0x0126_83c0), Sample(11)),
                    Set32(Member(1, 8), At(12)),
                    Set32(Member(12, 0x10), At(16)),
                    Set32(Member(16, 8), At(17)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                    Answer(0x00a2_9680, &[Sample(14), Sample(15)]),
                    Answer(0x00fd_f1c0, &[Sample(18)]),
                    Slot(1, 0x8c, &[Sample(19)]),
                    Answer(0x00c8_7760, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Zero]),
                    Slot(17, 4, &[Sample(22)]),
                    Answer(0x00c9_05b0, &[Sample(23)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkbasesystem_install_table_and_call_paths() {
    Diff::new(
        entry!(0x00cb_bb10, inertia_vectors::hkbasesystem_install_table_and_call(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 8),
                Region(13, 0x14),
                Region(14, 4),
                Region(15, 6),
                Region(21, 4),
                Set8(Global(0x0126_8414), Zero),
                Set32(Member(5, 0x10), At(6)),
                Set32(Global(0x0126_8364), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Global(0x0126_8360), Zero),
                Set32(Global(0x0126_8410), At(21)),
                Answer(0x00cb_b930, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5), At(13)]),
                Slot(6, 4, &[At(7)]),
                Slot(14, 4, &[At(15)]),
                Answer(0x00d2_b640, &[Sample(17)]),
                Answer(0x00cb_b9f0, &[Sample(20)]),
                Slot(21, 0xc, &[Sample(22)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set8(Global(0x0126_8414), Bits(1)),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 8),
                Region(13, 0x14),
                Region(14, 4),
                Region(15, 6),
                Region(21, 4),
                Set8(Global(0x0126_8414), Zero),
                Set32(Member(5, 0x10), At(6)),
                Set32(Global(0x0126_8364), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), At(14)),
                Set32(Global(0x0126_8360), Zero),
                Set32(Global(0x0126_8410), At(21)),
                Answer(0x00cb_b930, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5), At(13)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00c9_03b0, &[Sample(12)]),
                Slot(14, 4, &[At(15)]),
                Answer(0x00d2_b640, &[Sample(17)]),
                Answer(0x00cb_b9f0, &[Sample(20)]),
                Slot(21, 0xc, &[Sample(22)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 8),
                Region(13, 0x14),
                Region(14, 4),
                Region(15, 6),
                Region(21, 4),
                Set8(Global(0x0126_8414), Zero),
                Set32(Member(5, 0x10), At(6)),
                Set32(Global(0x0126_8364), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), At(14)),
                Set32(Global(0x0126_8360), Bits(0x8000_0000)),
                Set32(Global(0x0126_8410), At(21)),
                Answer(0x00cb_b930, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5), At(13)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00c9_03b0, &[Sample(12), Sample(19)]),
                Slot(14, 4, &[At(15)]),
                Answer(0x00d2_b640, &[Sample(17)]),
                Answer(0x00cb_b9f0, &[Sample(20)]),
                Slot(21, 0xc, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkbasesystem_clear_paths() {
    Diff::new(entry!(
        0x00cb_bd40,
        inertia_vectors::hkbasesystem_clear(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x10),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0xc), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x10),
                Region(0, 0xc),
                Set32(Member(1, 0xc), Bits(0x3432_0000)),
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
fn hk_hinge_constraint_cinfo_clone_data_paths() {
    Diff::new(
        entry!(0x00cb_db70, inertia_vectors::hk_hinge_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 8),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(4, 0xa0),
                Region(9, 0xa0),
                Region(2, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00cb_e7b0, &[At(9)]),
                Answer(0x00cb_d9e0, &[Sample(75)]),
                Answer(0x00c8_a1b0, &[Sample(76)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3439_0000), At(2)]),
                Region(0, 8),
                Region(4, 0xa0),
                Region(9, 0xa0),
                Region(2, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00cb_d9e0, &[Sample(75)]),
                Answer(0x00c8_a1b0, &[Sample(76)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3439_0000), At(2)]),
                Region(0, 8),
                Region(4, 0xa0),
                Region(9, 0xa0),
                Region(2, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(2, 0x10), Bits(0x3f80_0000)),
                Answer(0x00c8_a1b0, &[Sample(76)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkmultithreadedsystem_update_offset_paths() {
    Diff::new(entry!(
        0x00cb_f490,
        inertia_vectors::bhkmultithreadedsystem_update_offset(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x24)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x20)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(5, 0x14),
                Region(3, 0x18),
                Region(11, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(5, 0x10), Zero),
                Set32(Member(3, 8), Bits(0x8000_0000)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(5), At(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(5, 0x14),
                Region(3, 0x18),
                Region(6, 4),
                Region(11, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(3, 8), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(5), At(11)]),
                Slot(6, 0x10, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(5, 0x14),
                Region(3, 0x18),
                Region(6, 4),
                Region(11, 0x14),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(3, 8), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(1), At(5), At(11)]),
                Slot(6, 0x10, &[Sample(10)]),
                Slot(2, 0x10, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_havok_snapshot_convert_listener_add_object_callback_paths() {
    Diff::new(entry!(
        0x00cc_08f0,
        inertia_vectors::hkp_havok_snapshot_convert_listener_add_object_callback(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(1, 4),
                Region(7, 0x14),
                Region(8, 4),
                Region(9, 6),
                Region(0, 0x14),
                Region(12, 0x14),
                Region(17, 0x14),
                Region(19, 4),
                Region(30, 4),
                Region(11, 0x1e),
                Set32(Member(2, 0), Zero),
                Set8(Member(4, 0), Bits(1)),
                Set32(Member(1, 0), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Zero),
                Set8(Member(30, 0), Bits(1)),
                Set8(Member(11, 0x1d), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
                Answer(0x00c8_5750, &[At(7), At(12)]),
                Slot(8, 4, &[At(9)]),
                Answer(0x00d4_bab0, &[At(11)]),
                Answer(0x00c9_0940, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(1, 4),
                Region(11, 0x1e),
                Set32(Member(2, 0), Zero),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set8(Member(19, 0), Zero),
                Set8(Member(30, 0), Bits(1)),
                Set8(Member(11, 0x1d), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(1, 4),
                Region(7, 0x14),
                Region(8, 4),
                Region(9, 6),
                Region(0, 0x14),
                Region(17, 0x14),
                Region(19, 4),
                Region(30, 4),
                Region(11, 0x1e),
                Set32(Member(2, 0), Zero),
                Set8(Member(4, 0), Bits(2)),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Bits(0x24)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Zero),
                Set8(Member(30, 0), Bits(1)),
                Set8(Member(11, 0x1d), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
                Answer(0x00c8_5750, &[At(7), Bits(0x343c_0000)]),
                Slot(8, 4, &[At(9)]),
                Answer(0x00d4_bab0, &[At(11)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(1, 4),
                Region(11, 0x1e),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Bits(1)),
                Set8(Member(11, 0x1d), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(1, 4),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 6),
                Region(0, 0x14),
                Region(17, 0x24),
                Set32(Member(2, 0), Bits(0x8126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x363b_0000)),
                Set32(Member(0, 0x10), Bits(0x24)),
                Set32(Member(0, 0xc), Bits(8)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Bits(0x80)),
                Set32(Member(21, 0x10), At(22)),
                Answer(0x00d4_6d80, &[At(4), At(19)]),
                Answer(0x00c8_5750, &[At(21), Zero]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00d4_aa70, &[Bits(0x343b_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(1, 4),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 6),
                Region(0, 0x14),
                Region(26, 0x14),
                Region(17, 0x24),
                Set32(Member(2, 0), Bits(0x8126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x363b_0000)),
                Set32(Member(0, 0x10), Bits(8)),
                Set32(Member(0, 0xc), Bits(8)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Bits(0x80)),
                Set32(Member(21, 0x10), At(22)),
                Answer(0x00d4_6d80, &[At(4), At(19)]),
                Answer(0x00c8_5750, &[At(21), At(26)]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00d4_aa70, &[Bits(0x343b_0000)]),
                Answer(0x00c9_0940, &[Sample(28)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x3431_0000), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(42, 4),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Zero),
                Set8(Member(42, 0), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30), At(42)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(1, 4),
                Region(11, 0x1e),
                Region(33, 0x14),
                Region(34, 4),
                Region(35, 6),
                Region(0, 0x14),
                Region(38, 0x14),
                Region(17, 0x34),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set32(Member(0, 0x10), Bits(0xc)),
                Set32(Member(0, 0xc), Bits(0xc)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Bits(4)),
                Set8(Member(11, 0x1d), Bits(2)),
                Set32(Member(33, 0x10), At(34)),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
                Answer(0x00c8_5750, &[At(33), At(38)]),
                Slot(34, 4, &[At(35)]),
                Answer(0x00d4_9750, &[Bits(0x343f_0000)]),
                Answer(0x00c9_0940, &[Sample(40)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(1, 4),
                Region(11, 0x1e),
                Region(33, 0x14),
                Region(34, 4),
                Region(35, 6),
                Region(0, 0x14),
                Region(17, 0x34),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set32(Member(0, 0x10), Bits(0x0100_000c)),
                Set32(Member(0, 0xc), Bits(0xc)),
                Set32(Member(0, 8), At(17)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Bits(4)),
                Set8(Member(11, 0x1d), Bits(2)),
                Set32(Member(33, 0x10), At(34)),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30)]),
                Answer(0x00c8_5750, &[At(33), Bits(0x3456_0000)]),
                Slot(34, 4, &[At(35)]),
                Answer(0x00d4_9750, &[Bits(0x343f_0000)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(42, 4),
                Region(1, 4),
                Region(11, 0xc),
                Region(44, 0x28),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Zero),
                Set8(Member(42, 0), Bits(0x80)),
                Set32(Member(11, 8), At(44)),
                Set32(Member(44, 0x24), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30), At(42)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(42, 4),
                Region(1, 4),
                Region(11, 0xc),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Zero),
                Set8(Member(42, 0), Bits(0x80)),
                Set32(Member(11, 8), Zero),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30), At(42)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), At(2)]),
                Region(2, 4),
                Region(4, 4),
                Region(19, 4),
                Region(30, 4),
                Region(42, 4),
                Region(1, 4),
                Region(11, 0xc),
                Region(44, 0x28),
                Set32(Member(2, 0), Bits(0x0126_8d4c)),
                Set8(Member(4, 0), Zero),
                Set32(Member(1, 0), Bits(0x343b_0000)),
                Set8(Member(19, 0), Bits(0x80)),
                Set8(Member(30, 0), Zero),
                Set8(Member(42, 0), Bits(0x80)),
                Set32(Member(11, 8), At(44)),
                Set32(Member(44, 0x24), Bits(0x343b_0000)),
                Answer(0x00d4_6d80, &[At(4), At(19), At(30), At(42)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_dashpot_action_create_clone_paths() {
    Diff::new(
        entry!(0x00cc_3d60, inertia_vectors::bhk_dashpot_action_create_clone(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00c8_76f0, &[Sample(3)]),
            Answer(0x00cc_3b30, &[Sample(4)]),
            Slot(0, 0xd0, &[Sample(5)]),
            Answer(0x00c8_7700, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_ragdoll_limits_constraint_cinfo_clone_data_paths() {
    Diff::new(entry!(0x00cc_5f30, inertia_vectors::hk_ragdoll_limits_constraint_cinfo_clone_data(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), Zero, Sample(2)]), Region(0,8), Region(4,0x14), Region(5,4), Region(6,6), Region(3,0xb8), Region(8,0xb8), Set32(Member(0,4),At(3)), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d4_f2a0, &[At(8)]), Answer(0x00c8_a1b0, &[Sample(67)])], &[Arguments(&[At(0), Bits(0x3438_0000), Sample(2)]), Region(0,8), Region(3,0xb8), Region(8,0xb8), Set32(Member(0,4),At(3)), Answer(0x00c8_a1b0, &[Sample(67)])]], true).run().assert_same();
}

#[test]
fn hk_ragdoll_constraint_cinfo_clone_data_paths() {
    Diff::new(entry!(
        0x00cc_6830,
        inertia_vectors::hk_ragdoll_constraint_cinfo_clone_data(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(0, 8),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Region(3, 0x134),
                Region(8, 0x134),
                Region(2, 0x14),
                Set32(Member(0, 4), At(3)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00cd_f2f0, &[At(8)]),
                Answer(0x00cd_e9f0, &[Sample(84)]),
                Answer(0x00cb_d9e0, &[Sample(86)]),
                Answer(0x00cd_ea20, &[Zero]),
                Answer(0x00c8_a1b0, &[Sample(95)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3438_0000), At(2)]),
                Region(0, 8),
                Region(3, 0x134),
                Region(8, 0x134),
                Region(2, 0x14),
                Set32(Member(0, 4), At(3)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00cd_e9f0, &[Sample(84)]),
                Answer(0x00cb_d9e0, &[Sample(86)]),
                Answer(0x00cd_ea20, &[Zero]),
                Answer(0x00c8_a1b0, &[Sample(95)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3438_0000), At(2)]),
                Region(0, 8),
                Region(3, 0x134),
                Region(8, 0x134),
                Region(2, 0x14),
                Set32(Member(0, 4), At(3)),
                Set32(Member(2, 0x10), Bits(0x3f80_0000)),
                Answer(0x00cd_e9f0, &[Sample(84)]),
                Answer(0x00cd_ea20, &[Zero]),
                Answer(0x00c8_a1b0, &[Sample(95)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3438_0000), At(2)]),
                Region(0, 8),
                Region(3, 0x134),
                Region(8, 0x134),
                Region(2, 0x14),
                Region(87, 4),
                Set32(Member(0, 4), At(3)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x00cd_e9f0, &[Sample(84)]),
                Answer(0x00cb_d9e0, &[Sample(86)]),
                Answer(0x00cd_ea20, &[At(87)]),
                Slot(87, 0xc, &[Sample(88)]),
                Answer(0x00cd_ea70, &[Sample(89)]),
                Answer(0x00cd_eab0, &[Sample(90)]),
                Answer(0x00cd_ea90, &[Sample(91)]),
                Answer(0x00c9_05b0, &[Sample(92)]),
                Answer(0x00c8_a1b0, &[Sample(95)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_hinge_limits_constraint_cinfo_clone_data_paths() {
    Diff::new(entry!(0x00cc_85b0, inertia_vectors::hk_hinge_limits_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Zero, Sample(2)]), Region(0,8), Region(5,0x14), Region(6,4), Region(7,6), Region(4,0x8c), Region(9,0x8c), Set32(ThreadLocal(0x2b4),Sample(3)), Set32(Member(0,4),At(4)), Set32(Member(5,0x10),At(6)), Answer(0x00c8_5750, &[At(5)]), Slot(6,4, &[At(7)]), Answer(0x00d5_2fc0, &[At(9)]), Answer(0x00c8_a1b0, &[Sample(62)])], &[Arguments(&[At(0), Bits(0x3439_0000), Sample(2)]), Region(0,8), Region(4,0x8c), Region(9,0x8c), Set32(ThreadLocal(0x2b4),Sample(3)), Set32(Member(0,4),At(4)), Answer(0x00c8_a1b0, &[Sample(62)])]], true).run().assert_same();
}

#[test]
fn destruct_instance_paths() {
    Diff::new(entry!(0x00cf_40b0, inertia_vectors::destruct_instance(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x14), Bits(1)),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c9_05b0, &[Sample(4), Sample(6), Sample(22)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c9_05b0, &[Sample(6), Sample(22)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(7, 4),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x10), At(7)),
                    Set16(Member(7, 0), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c9_05b0, &[Sample(22)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(7, 0x18),
                    Region(11, 0x14),
                    Region(12, 4),
                    Region(9, 4),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x10), At(7)),
                    Set16(Member(7, 0), Bits(0x1000)),
                    Set32(Member(7, 0x14), At(9)),
                    Set32(Member(11, 0x10), At(12)),
                    Set16(Member(9, 0), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(11)]),
                    Slot(12, 8, &[Sample(13)]),
                    Answer(0x00c9_05b0, &[Sample(22)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(7, 0x18),
                    Region(11, 0x14),
                    Region(12, 4),
                    Region(9, 0x18),
                    Region(17, 0x14),
                    Region(18, 4),
                    Region(15, 4),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x10), At(7)),
                    Set16(Member(7, 0), Bits(0x1000)),
                    Set32(Member(7, 0x14), At(9)),
                    Set32(Member(11, 0x10), At(12)),
                    Set16(Member(9, 0), Bits(0x8000)),
                    Set32(Member(9, 0x14), At(15)),
                    Set32(Member(17, 0x10), At(18)),
                    Set16(Member(15, 0), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(11), At(17)]),
                    Slot(12, 8, &[Sample(13)]),
                    Slot(18, 8, &[Sample(19)]),
                    Answer(0x00c9_05b0, &[Sample(22)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(7, 0x18),
                    Region(11, 0x14),
                    Region(12, 4),
                    Region(9, 0x18),
                    Region(17, 0x14),
                    Region(18, 4),
                    Region(15, 4),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x10), At(7)),
                    Set16(Member(7, 0), Bits(0x1000)),
                    Set32(Member(7, 0x14), At(9)),
                    Set32(Member(11, 0x10), At(12)),
                    Set16(Member(9, 0), Bits(0x8000)),
                    Set32(Member(9, 0x14), At(15)),
                    Set32(Member(17, 0x10), At(18)),
                    Set16(Member(15, 0), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Set16(Member(0, 0x26), Bits(0x8000)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(11), At(17)]),
                    Slot(12, 8, &[Sample(13)]),
                    Slot(18, 8, &[Sample(19)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(7, 0x18),
                    Region(11, 0x14),
                    Region(12, 4),
                    Region(9, 0x18),
                    Region(17, 0x14),
                    Region(18, 4),
                    Region(15, 4),
                    Region(26, 0x14),
                    Region(27, 4),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x10), At(7)),
                    Set16(Member(7, 0), Bits(0x1000)),
                    Set32(Member(7, 0x14), At(9)),
                    Set32(Member(11, 0x10), At(12)),
                    Set16(Member(9, 0), Bits(0x8000)),
                    Set32(Member(9, 0x14), At(15)),
                    Set32(Member(17, 0x10), At(18)),
                    Set16(Member(15, 0), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Set16(Member(0, 0x26), Zero),
                    Set32(Member(26, 0x10), At(27)),
                    Answer(0x00d8_5ef0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(11), At(17), At(26)]),
                    Slot(12, 8, &[Sample(13)]),
                    Slot(18, 8, &[Sample(19)]),
                    Answer(0x00cb_0c00, &[Sample(23)]),
                    Slot(27, 8, &[Sample(28)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_typed_broad_phase_dispatcher_add_pairs_paths() {
    Diff::new(entry!(
        0x00cf_7080,
        inertia_vectors::hkp_typed_broad_phase_dispatcher_add_pairs(Ptr, Ptr, i32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0000), Zero, Zero])],
            &[Arguments(&[
                Zero,
                Bits(0x8000_0000),
                Bits(0x8000_0000),
                Zero,
            ])],
            &[
                Arguments(&[At(0), At(1), Bits(2), At(3)]),
                Region(1, 0x10),
                Region(4, 6),
                Region(5, 6),
                Region(3, 4),
                Region(8, 4),
                Region(0, 0x14),
                Region(12, 4),
                Region(14, 6),
                Region(15, 6),
                Region(18, 4),
                Set32(Member(1, 0), At(4)),
                Set32(Member(1, 4), At(5)),
                Set8(Member(8, 0), Bits(0x10)),
                Set8(Member(4, 4), Zero),
                Set8(Member(5, 4), Bits(4)),
                Set32(Member(0, 0x10), At(12)),
                Set32(Member(1, 8), At(14)),
                Set32(Member(1, 0xc), At(15)),
                Set8(Member(18, 0), Zero),
                Slot(3, 4, &[At(8), At(18)]),
                Slot(12, 4, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_typed_broad_phase_dispatcher_remove_pairs_paths() {
    Diff::new(entry!(
        0x00cf_70f0,
        inertia_vectors::hkp_typed_broad_phase_dispatcher_remove_pairs(Ptr, Ptr, i32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0000), Zero])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Bits(0x8000_0000)])],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 0x10),
                Region(3, 5),
                Region(4, 5),
                Region(0, 0x24),
                Region(7, 4),
                Region(9, 5),
                Region(10, 5),
                Region(13, 4),
                Set32(Member(1, 0), At(3)),
                Set32(Member(1, 4), At(4)),
                Set8(Member(3, 4), Bits(1)),
                Set8(Member(4, 4), Bits(0xfc)),
                Set32(Member(0, 0x10), At(7)),
                Set32(Member(1, 8), At(9)),
                Set32(Member(1, 0xc), At(10)),
                Set8(Member(9, 4), Zero),
                Set8(Member(10, 4), Bits(8)),
                Set32(Member(0, 0x20), At(13)),
                Slot(7, 8, &[Sample(8)]),
                Slot(13, 8, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tranform_phantom_paths() {
    Diff::new(entry!(
        0x00d0_5df0,
        inertia_vectors::tranform_phantom(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd0),
                Region(1, 0x40),
                Slot(0, 0x14, &[Zero]),
                Answer(0x00cf_24a0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 4),
                Slot(0, 0x14, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0xf0),
                Slot(0, 0x14, &[Bits(2)]),
                Answer(0x00cb_23e0, &[Sample(24)]),
                Answer(0x00c9_e910, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_motion_apply_force_ov2_paths() {
    Diff::new(entry!(
        0x00d1_efd0,
        inertia_vectors::hkp_character_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2), Sample(3)]),
            Region(2, 0x10),
            Region(0, 4),
            Slot(0, 0x50, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_motion_apply_torque_paths() {
    Diff::new(entry!(
        0x00d1_f010,
        inertia_vectors::hkp_character_motion_apply_torque(Ptr, f32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(2, 0x10),
            Region(0, 4),
            Slot(0, 0x54, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_orient_hinged_body_action_clone_paths() {
    Diff::new(entry!(0x00d2_b110, inertia_vectors::hk_orient_hinged_body_action_clone(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Bits(1)),
                ],
                &[
                    Arguments(&[Zero, At(1), Bits(0x3432_0000)]),
                    Region(1, 8),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Bits(3)),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(6, 0x14),
                    Region(7, 4),
                    Region(8, 6),
                    Region(10, 4),
                    Region(0, 0x58),
                    Region(15, 0x50),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(6, 0x10), At(7)),
                    Set32(Member(1, 0), At(10)),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 4, &[At(8)]),
                    Answer(0x00d2_acf0, &[At(15)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_liquid_action_clone_paths() {
    Diff::new(entry!(0x00d2_c9d0, inertia_vectors::hk_liquid_action_clone(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Bits(1)),
                ],
                &[
                    Arguments(&[Zero, At(1), Bits(0x3432_0000)]),
                    Region(1, 8),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(6, 0x14),
                    Region(7, 4),
                    Region(8, 6),
                    Region(10, 4),
                    Region(0, 0x30),
                    Region(13, 0x30),
                    Set32(ThreadLocal(0x2b4), Sample(3)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(6, 0x10), At(7)),
                    Set32(Member(1, 0), At(10)),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 4, &[At(8)]),
                    Answer(0x00d2_c910, &[At(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_height_field_agent_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00d3_27e0, inertia_vectors::hkp_height_field_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x18), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Set32(Member(0,0x14),Zero), Answer(0x00c8_5750, &[At(3)]), Slot(4,0x10, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(0,0x18), Region(3,0x14), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(3)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x18), Region(3,0x14), Region(9,0x14), Region(11,4), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(9,0x10),At(11)), Answer(0x00c8_5750, &[At(3), At(9)]), Slot(11,8, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x00d3_fe10, inertia_vectors::get_offset(u32, Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), At(2), Sample(3)]),
                    Region(1, 0x22),
                    Region(2, 4),
                    Region(0, 4),
                    Set8(Member(1, 0x21), Bits(1)),
                    Set16(Member(1, 2), Zero),
                    Slot(2, 0x14, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x3432_0000), Sample(3)]),
                    Region(1, 0x22),
                    Region(0, 4),
                    Set8(Member(1, 0x21), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2), Sample(3)]),
                    Region(1, 0x22),
                    Region(2, 4),
                    Region(0, 4),
                    Set8(Member(1, 0x21), Bits(2)),
                    Set16(Member(1, 2), Zero),
                    Set16(Member(1, 6), Bits(0xffff)),
                    Slot(2, 0x14, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_box_box_agent_cleanup_paths() {
    Diff::new(entry!(
        0x00d4_0180,
        inertia_vectors::hkp_box_box_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x32),
                Region(3, 4),
                Set8(Member(0, 0x31), Bits(2)),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x14, &[Sample(5), Sample(7)]),
                Slot(0, 0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x32),
                Set8(Member(0, 0x31), Zero),
                Slot(0, 0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_default_builtin_type_registry_init_paths() {
    Diff::new(entry!(
        0x00d4_7860,
        inertia_vectors::hk_default_builtin_type_registry_init()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 4),
            Region(2, 4),
            Set32(Global(0x0126_9b14), At(0)),
            Set32(Global(0x0126_9b18), At(2)),
            Set32(Global(0x010d_5430), Bits(1)),
            Set32(Global(0x010d_5434), Zero),
            Set32(Global(0x0126_9b10), Sample(7)),
            Slot(0, 0x24, &[Sample(1)]),
            Slot(2, 0xc, &[Sample(4)]),
            Answer(0x00db_78a0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_dynamic_class_name_registry_register_list_paths() {
    Diff::new(entry!(
        0x00d4_7a50,
        inertia_vectors::hk_dynamic_class_name_registry_register_list(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 8),
            Region(0, 4),
            Set32(Member(1, 0), Bits(1)),
            Set32(Member(1, 4), Zero),
            Slot(0, 0x1c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_spring_action_clone_paths() {
    Diff::new(entry!(0x00d4_d4a0, inertia_vectors::hkp_spring_action_clone(Ptr, u32, u32) -> Ptr))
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
                    Region(7, 0x5e),
                    Region(9, 8),
                    Region(0, 0x5e),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(5, 0x10), At(6)),
                    Set32(Member(1, 0), At(9)),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[At(7)]),
                    Answer(0x00d4_d340, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkshape_initialize_entry_table_paths() {
    Diff::new(entry!(
        0x00c8_4cd0,
        inertia_vectors::bhkshape_initialize_entry_table(u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Bits(1), At(1)]),
            Region(1, 0xc),
            Set32(Global(0x011b_09e4), Sample(2)),
            Set32(Global(0x011b_09e8), Sample(4)),
            Set32(Global(0x011b_09ec), Sample(6)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_shape_get_first_vertex_paths() {
    Diff::new(entry!(
        0x00c9_dbf0,
        inertia_vectors::hkp_box_shape_get_first_vertex(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x30), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_shape_get_centre_impl_paths() {
    Diff::new(entry!(
        0x00c9_dcb0,
        inertia_vectors::hkp_box_shape_get_centre_impl(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1, 0x10)]], true)
    .run()
    .assert_same();
}

#[test]
fn hk_transform_set_mul_eq_paths() {
    Diff::new(entry!(
        0x00cb_23e0,
        inertia_vectors::hk_transform_set_mul_eq(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x40),
            Answer(0x00cb_2240, &[Sample(18)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_post_init_paths() {
    Diff::new(entry!(
        0x00cb_31a0,
        inertia_vectors::bhk_rigid_body_t_post_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x50),
            Region(0, 0x40),
            Set32(Global(0x0126_7e30), Sample(18)),
            Set32(Global(0x0126_7e34), Sample(19)),
            Set32(Global(0x0126_7e38), Sample(20)),
            Set32(Global(0x0126_7e3c), Sample(21)),
            Set32(Global(0x010c_71b0), Sample(22)),
            Set32(Global(0x010c_71b4), Sample(23)),
            Set32(Global(0x010c_71b8), Sample(24)),
            Set32(Global(0x010c_71bc), Sample(25)),
            Answer(0x00c8_d170, &[Sample(26)]),
            Answer(0x00c8_d1a0, &[Sample(27)]),
            Answer(0x00c8_76d0, &[Sample(28)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_construct_paths() {
    Diff::new(entry!(0x00cb_9090, inertia_vectors::hkp_limited_hinge_constraint_data_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xd3),
                Set32(Global(0x0106_b648), Sample(37)),
                Set32(Global(0x0102_b3c8), Sample(38)),
                Answer(0x00cb_9170, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_atoms_construct_paths() {
    Diff::new(
        entry!(0x00cb_9170, inertia_vectors::hkp_limited_hinge_constraint_data_atoms_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xcc),
            Set32(Global(0x0104_da48), Sample(15)),
            Answer(0x00ca_9360, &[Sample(14)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_construct_paths() {
    Diff::new(
        entry!(0x00cb_e7b0, inertia_vectors::hkp_hinge_constraint_data_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa3),
            Answer(0x00cb_e820, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_constraint_data_atoms_construct_paths() {
    Diff::new(
        entry!(0x00cb_e820, inertia_vectors::hkp_hinge_constraint_data_atoms_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x9c),
            Set32(Global(0x0104_da48), Sample(6)),
            Answer(0x00ca_9360, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_set_cross_skew_symmetric_paths() {
    Diff::new(entry!(
        0x00cd_4cc0,
        inertia_vectors::hk_matrix3_set_cross_skew_symmetric(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0xc),
            Region(0, 0x30),
            Set32(Global(0x0101_1d78), Sample(2)),
            Set32(Global(0x010c_4990), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_shape_get_supporting_vertex_impl_paths() {
    Diff::new(entry!(
        0x00cd_8060,
        inertia_vectors::hkp_sphere_shape_get_supporting_vertex_impl(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_shape_get_centre_impl_paths() {
    Diff::new(entry!(
        0x00cd_80c0,
        inertia_vectors::hkp_sphere_shape_get_centre_impl(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1, 0x10)]], true)
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_shape_get_first_vertex_paths() {
    Diff::new(entry!(
        0x00cd_80e0,
        inertia_vectors::hkp_sphere_shape_get_first_vertex(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1, 0x10)]], true)
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_shape_get_collision_spheres_impl_paths() {
    Diff::new(
        entry!(0x00cd_8140, inertia_vectors::hkp_sphere_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x14)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkqstransform_update_rotation_set_paths() {
    Diff::new(entry!(
        0x00ce_50b0,
        inertia_vectors::hkqstransform_update_rotation_set(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x10),
            Region(1, 0x40),
            Answer(0x00cb_2d90, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_update_build_matrix_paths() {
    Diff::new(entry!(
        0x00ce_51f0,
        inertia_vectors::hk_matrix3_update_build_matrix(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Answer(0x00cb_2d90, &[Sample(2)]),
            Answer(0x00cd_55b0, &[Sample(6)]),
            Answer(0x00cb_2050, &[Sample(11)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_math_util_initialize_paths() {
    Diff::new(entry!(0x00ce_5290, inertia_vectors::hk_math_util_initialize(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x30),
                Region(1, 4),
                Answer(0x00d7_2e90, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_array_initialize_offset_paths() {
    Diff::new(entry!(0x00ce_5310, inertia_vectors::hk_array_initialize_offset(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x61),
                Set32(Global(0x010c_71b0), Sample(17)),
                Set32(Global(0x010c_71b4), Sample(19)),
                Set32(Global(0x010c_71b8), Sample(21)),
                Set32(Global(0x010c_71bc), Sample(23)),
                Set32(Global(0x0101_2068), Sample(25)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkaskeletonmapperutils_construct_paths() {
    Diff::new(entry!(0x00ce_5430, inertia_vectors::hkaskeletonmapperutils_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Set32(Global(0x010c_71b0), Sample(9)),
                Set32(Global(0x010c_71b4), Sample(10)),
                Set32(Global(0x010c_71b8), Sample(11)),
                Set32(Global(0x010c_71bc), Sample(12)),
                Set32(Global(0x0101_2068), Sample(17)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpinertiatensorcomputer_initialize_offset_paths() {
    Diff::new(entry!(
        0x00ce_bdb0,
        inertia_vectors::hkpinertiatensorcomputer_initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x50), Region(1, 0x94)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_inertia_tensor_computer_set_shape_volume_mass_properties_paths() {
    Diff::new(entry!(
        0x00cf_07a0,
        inertia_vectors::hkp_inertia_tensor_computer_set_shape_volume_mass_properties(
            Ptr, f32, Ptr
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2)]),
            Region(2, 0x94),
            Answer(0x00cf_0690, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpinertiatensorcomputer_initialize_volume_paths() {
    Diff::new(entry!(
        0x00cf_0820,
        inertia_vectors::hkpinertiatensorcomputer_initialize_volume(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x50), Region(0, 0x50)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_aabb_phantom_calc_aabb_paths() {
    Diff::new(entry!(
        0x00cf_2470,
        inertia_vectors::hkp_aabb_phantom_calc_aabb(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xd0), Region(1, 0x20)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_aabb_phantom_set_aabb_paths() {
    Diff::new(entry!(
        0x00cf_24a0,
        inertia_vectors::hkp_aabb_phantom_set_aabb(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x20),
            Region(0, 0xd0),
            Answer(0x00d0_7ec0, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_aabb_phantom_construct_paths() {
    Diff::new(
        entry!(0x00cf_2cb0, inertia_vectors::hkp_aabb_phantom_construct(Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0xdd),
            Region(1, 0x20),
            Answer(0x00cd_2ce0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn transform_pivots_paths() {
    Diff::new(entry!(
        0x00cf_3c90,
        inertia_vectors::transform_pivots(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x1c),
            Region(4, 0x10),
            Region(9, 0x10),
            Region(15, 0x1c),
            Region(14, 0x1c),
            Set32(Member(0, 0x14), At(14)),
            Set32(Member(0, 0x18), At(15)),
            Answer(0x00d8_4ca0, &[At(4)]),
            Answer(0x00d8_4d30, &[At(9)]),
            Answer(0x00c7_f640, &[Sample(18), Sample(19)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(
        0x00cf_5f80,
        inertia_vectors::initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x50), Region(0, 0x94)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_quaternion_update_quaternion_set_paths() {
    Diff::new(entry!(
        0x00cf_5fc0,
        inertia_vectors::hk_quaternion_update_quaternion_set(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x40),
            Region(0, 0x20),
            Answer(0x00cb_26e0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_low_high_32_bit_paths() {
    Diff::new(entry!(
        0x00d1_a2a0,
        inertia_vectors::get_offset_low_high_32_bit(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(0, 0x90),
            Region(1, 0x10),
            Region(2, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_motion_apply_angular_impulse_paths() {
    Diff::new(entry!(
        0x00d1_ef50,
        inertia_vectors::hkp_character_motion_apply_angular_impulse(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0xf0), Region(1, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_shape_phantom_set_transform_and_linear_cast_paths() {
    Diff::new(entry!(
        0x00d1_f450,
        inertia_vectors::hkp_simple_shape_phantom_set_transform_and_linear_cast(
            Ptr, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]),
            Region(1, 0x30),
            Region(0, 0xe0),
            Answer(0x00d1_f270, &[Sample(29)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_triangle_shape_get_first_vertex_paths() {
    Diff::new(entry!(
        0x00d1_ff20,
        inertia_vectors::hkp_triangle_shape_get_first_vertex(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x30), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_triangle_shape_get_centre_impl_paths() {
    Diff::new(entry!(
        0x00d1_ff40,
        inertia_vectors::hkp_triangle_shape_get_centre_impl(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x50),
            Region(1, 0x10),
            Set32(Global(0x0106_c2e0), Sample(18)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_tri_sampled_height_field_collection_hkp_tri_sampled_height_field_collection_paths() {
    Diff::new(entry!(0x00d2_6700, inertia_vectors::hkp_tri_sampled_height_field_collection_hkp_tri_sampled_height_field_collection(Ptr, Ptr, f32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x40), Answer(0x00d2_1410, &[Sample(3)]), Answer(0x00c9_0510, &[Sample(15)])]], true).run().assert_same();
}

#[test]
fn hk_orient_hinged_body_action_hk_orient_hinged_body_action_paths() {
    Diff::new(entry!(0x00d2_acf0, inertia_vectors::hk_orient_hinged_body_action_hk_orient_hinged_body_action(u32, u32, u32, u32, f32, f32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), At(2), At(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x5d), Region(2,0x10), Region(3,0x10), Answer(0x00d2_b260, &[Sample(7)])]], true).run().assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_initialize_offset_paths() {
    Diff::new(
        entry!(0x00d4_abf0, inertia_vectors::hkpstorageextendedmeshshape_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x54), Region(0, 0x54)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_dashpot_action_constructor_paths() {
    Diff::new(
        entry!(0x00d4_d980, inertia_vectors::hkp_dashpot_action_constructor(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x48),
            Set32(Global(0x0101_e2bc), Sample(5)),
            Set32(Global(0x0101_3ea4), Sample(8)),
            Answer(0x00cf_4d80, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_get_constraint_info_paths() {
    Diff::new(entry!(
        0x00cb_8af0,
        inertia_vectors::hkp_limited_hinge_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d2_1a60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
