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

use engine_typed::havok::{world_shapes, HAVOK};

#[test]
fn bhk_memory_allocator_block_free_paths() {
    Diff::new(entry!(
        0x00c6_61a0,
        world_shapes::bhk_memory_allocator_block_free(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Prefix(1, 1),
                Answer(0x00aa_4060, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_world_set_update_mode_paths() {
    Diff::new(entry!(
        0x00c6_61d0,
        world_shapes::bhk_world_set_update_mode(u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011a_fe5c), Sample(1))],
            &[Arguments(&[Bits(1)]), Set32(Global(0x011a_fe5c), Sample(1))],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_world_scalar_deleting_destructor_paths() {
    Diff::new(
        entry!(0x00c6_b070, world_shapes::bhk_world_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x00c6_aca0, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Zero]), Answer(0x00c6_aca0, &[Sample(2)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Prefix(0, 1),
                Answer(0x00c6_aca0, &[Sample(2)]),
                Answer(0x00aa_4060, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn flt_min_initialize_step_paths() {
    Diff::new(entry!(
        0x00c6_c720,
        world_shapes::flt_min_initialize_step(Ptr, u32, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x64),
                Set32(Global(0x0102_efc4), Bits(0x00c0_0000)),
                Set32(Member(0, 0x60), Bits(0x00c0_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x64),
                Set32(Global(0x0102_efc4), Bits(0x8080_0001)),
                Set32(Member(0, 0x60), Bits(0x4040_0000)),
                Set32(Global(0x0101_1588), Sample(5)),
                Set32(Global(0x0101_158c), Sample(6)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_controller_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00c7_de30, world_shapes::bhk_ragdoll_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Zero, Bits(1)]), Answer(0x00c7_d900, &[Sample(2)])], &[Arguments(&[Zero, Zero]), Answer(0x00c7_d900, &[Sample(2)])], &[Arguments(&[At(0), Bits(1)]), Region(0,4), Prefix(0,1), Answer(0x00c7_d900, &[Sample(2)]), Answer(0x00aa_4060, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn bhkutilfunctions_update_in_order_paths() {
    Diff::new(entry!(
        0x00c8_09e0,
        world_shapes::bhkutilfunctions_update_in_order(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(1, 4), Bits(4)),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c7_fb50, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(8, 0x14),
                Set32(Member(1, 4), Bits(0x8000_0004)),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c7_fb50, &[Sample(2)]),
                Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_shape_can_share_paths() {
    Diff::new(entry!(0x00c8_4ec0, world_shapes::bhk_shape_can_share(Ptr, Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x10), Bits(0x8000_0000)),
                    Set32(Global(0x011a_9490), Zero),
                    Set32(Member(1, 0x14), Bits(0x0080_0001)),
                    Set32(Global(0x011a_9494), Bits(0x0080_0001)),
                    Set32(Member(1, 0x18), Bits(0x8081_0000)),
                    Set32(Global(0x011a_9498), Bits(0x4040_0000)),
                ],
                // Each float equals its own default (1, 2, 3) and no other: all three
                // compares (00c84ecd, 00c84edf, 00c84ef1) pass and it answers 1.
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x10), Bits(0x3f80_0000)),
                    Set32(Global(0x011a_9490), Bits(0x3f80_0000)),
                    Set32(Member(1, 0x14), Bits(0x4000_0000)),
                    Set32(Global(0x011a_9494), Bits(0x4000_0000)),
                    Set32(Member(1, 0x18), Bits(0x4040_0000)),
                    Set32(Global(0x011a_9498), Bits(0x4040_0000)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkmousespringaction_initialize_globals_paths() {
    Diff::new(entry!(0x00c8_6de0, world_shapes::bhkmousespringaction_initialize_globals() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8154), Sample(4)),
                    Set32(Global(0x0126_8118), Sample(5)),
                    Set32(Global(0x0126_8124), Sample(6)),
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
fn bhk_mouse_spring_action_create_clone_paths() {
    Diff::new(
        entry!(0x00c8_7010, world_shapes::bhk_mouse_spring_action_create_clone(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8154), Sample(8)),
                Set32(Global(0x0126_8118), Sample(9)),
                Set32(Global(0x0126_8124), Sample(10)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[At(4)]),
                Answer(0x00c8_7c30, &[Sample(5)]),
                Answer(0x00c8_6800, &[Sample(11)]),
                Answer(0x00c8_7700, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x00c8_6800, &[Sample(11)]),
                Answer(0x00c8_7700, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkmousespringaction_update_pool_free_paths() {
    Diff::new(entry!(
        0x00c8_71c0,
        world_shapes::bhkmousespringaction_update_pool_free(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(3, 4),
                Prefix(3, 1),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Answer(0x00aa_4060, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_serializable_get_viewer_strings_paths() {
    Diff::new(entry!(
        0x00c8_78c0,
        world_shapes::bhk_serializable_get_viewer_strings(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8134), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x2022)),
                Set16(Member(1, 8), Bits(0x2003)),
                Set16(Member(1, 0xe), Bits(1)),
                Answer(0x00c8_7de0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ad30, &[Sample(9)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8134), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x2022)),
                Set16(Member(1, 8), Bits(0xa003)),
                Answer(0x00c8_7de0, &[Sample(3)]),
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
fn bhk_ref_object_link_paths() {
    Diff::new(entry!(
        0x00c8_7c90,
        world_shapes::bhk_ref_object_link(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_0510, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ref_object_destruct_paths() {
    Diff::new(entry!(
        0x00c8_7d20,
        world_shapes::bhk_ref_object_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
                Answer(0x00a5_d3d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00a5_d3d0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x00c8_7fc0, world_shapes::construct() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00c6_b910, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_p_collision_object_create_clone_paths() {
    Diff::new(
        entry!(0x00c8_8210, world_shapes::bhk_p_collision_object_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00aa_13e0, &[At(3)]),
                Answer(0x00c6_b910, &[Sample(4)]),
                Answer(0x00c6_ba30, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x00c6_ba30, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn weapon_object_kill_paths() {
    Diff::new(entry!(0x00c8_86c0, world_shapes::weapon_object_kill(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c6_9ee0, &[Sample(3)]),
                    Answer(0x00a5_c570, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c6_9ee0, &[Sample(3)]),
                    Answer(0x00a5_c570, &[Bits(1)]),
                    Answer(0x00a5_c480, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn weapon_object_create_clone_paths() {
    Diff::new(entry!(0x00c8_8760, world_shapes::weapon_object_create_clone(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(3, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00aa_13e0, &[At(3)]),
                    Answer(0x00c8_1600, &[Sample(4)]),
                    Answer(0x00c8_1580, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00c8_1580, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn weapon_object_create_weapon_object_paths() {
    Diff::new(
        entry!(0x00c8_9540, world_shapes::weapon_object_create_weapon_object(u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Sample(3)]),
                Set32(ThreadLocal(0x2b4), Sample(4)),
                Answer(0x00c8_02d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Sample(3)]),
                Set32(ThreadLocal(0x2b4), Sample(4)),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Sample(3)]),
                Set32(ThreadLocal(0x2b4), Sample(4)),
                Answer(0x00c8_02d0, &[Bits(1)]),
                Answer(0x00aa_13e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Sample(3)]),
                Set32(ThreadLocal(0x2b4), Sample(4)),
                Answer(0x00c8_02d0, &[Bits(1)]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00c8_94d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhklistshape_construct_paths() {
    Diff::new(entry!(0x00c8_ae60, world_shapes::bhklistshape_construct() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x14),
                    Set32(Global(0x0126_80f8), Sample(5)),
                    Set32(Global(0x0126_86d0), Sample(6)),
                    Set32(Global(0x0126_81a0), Sample(7)),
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
fn bhk_list_shape_create_cinfo_paths() {
    Diff::new(entry!(0x00c8_b9e0, world_shapes::bhk_list_shape_create_cinfo(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(5, 0x1c),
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
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                ],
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
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00c8_b8a0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_list_shape_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00c8_be30,
        world_shapes::bhk_list_shape_kill_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c7_1120, &[Sample(4)]),
                Answer(0x00aa_4060, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_2_paths() {
    Diff::new(entry!(0x00c9_0e00, world_shapes::construct_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
                &[
                    Arguments(&[At(0), Bits(0x1000)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(0x0026_1947)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x0010_0100)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_entity_construct_paths() {
    Diff::new(entry!(0x00c9_ce00, world_shapes::hkp_entity_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Zero),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x210),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(2)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d190, &[Sample(22)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(3)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d1c0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(4)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d100, &[Sample(24)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(5)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d130, &[Sample(25)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(6)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d1f0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x210),
                    Set8(Member(0, 0xe8), Bits(7)),
                    Answer(0x00cd_2c50, &[Sample(2)]),
                    Answer(0x00c9_d220, &[Sample(27)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn object_get_paths() {
    Diff::new(entry!(0x00c9_e0f0, world_shapes::object_get(f32, f32) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Bits(0xc800_0000), Bits(0xc080_0001)])],
                &[Arguments(&[Bits(0x4000_0215), Bits(0x0080_401a)])],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_release_held_paths() {
    Diff::new(entry!(
        0x00c9_f320,
        world_shapes::update_release_held(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_f670, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_penetration_util_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00ca_2aa0, world_shapes::bhk_ragdoll_penetration_util_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[Zero, Bits(1)]), Answer(0x00ca_2140, &[Sample(2)])], &[Arguments(&[Zero, Zero]), Answer(0x00ca_2140, &[Sample(2)])], &[Arguments(&[At(0), Bits(1)]), Region(0,4), Prefix(0,1), Set8(Before(0,1),Bits(1)), Answer(0x00ca_2140, &[Sample(2)]), Answer(0x00aa_4060, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn hkpackednitristripsshape_construct_paths() {
    Diff::new(entry!(0x00ca_34c0, world_shapes::hkpackednitristripsshape_construct() -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x28),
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
fn hkpackednitristripsshape_destruct_paths() {
    Diff::new(entry!(
        0x00ca_3570,
        world_shapes::hkpackednitristripsshape_destruct(u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x24), Bits(1)),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x00aa_4060, &[Sample(3), Sample(5), Sample(7), Sample(9)]),
                Answer(0x00a5_d3d0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x24), Bits(1)),
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x00aa_4060, &[Sample(3), Sample(7), Sample(9)]),
                Answer(0x00a5_d3d0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn memory_manager_destruct_paths() {
    Diff::new(entry!(0x00ca_4440, world_shapes::memory_manager_destruct(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hknitristripsshape_destruct_paths() {
    Diff::new(entry!(0x00ca_4a90, world_shapes::hknitristripsshape_destruct(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x00ca_4490, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Zero]), Answer(0x00ca_4490, &[Sample(2)])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Prefix(0, 1),
                    Answer(0x00ca_4490, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkpackednitristripsshape_update_memory_manager_free_paths() {
    Diff::new(entry!(
        0x00ca_5a80,
        world_shapes::bhkpackednitristripsshape_update_memory_manager_free(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(3, 4),
                Prefix(3, 1),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Set8(Before(3, 1), Bits(1)),
                Answer(0x00ca_5620, &[Sample(4)]),
                Answer(0x00aa_4060, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ni_tri_strips_shape_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00ca_6e60,
        world_shapes::bhk_ni_tri_strips_shape_kill_cinfo(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Region(3, 0x10),
                Prefix(3, 1),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Set8(Before(3, 1), Bits(1)),
                Answer(0x00aa_10f0, &[Sample(6)]),
                Answer(0x00aa_4060, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x20)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkmalleableconstraint_construct_paths() {
    Diff::new(entry!(0x00ca_99f0, world_shapes::bhkmalleableconstraint_construct() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(4)),
                    Set32(Global(0x0126_830c), Sample(5)),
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
fn ahkp_malleable_constraint_data_set_child_paths() {
    Diff::new(entry!(
        0x00ca_9b40,
        world_shapes::ahkp_malleable_constraint_data_set_child(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c9_0510, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_malleable_constraint_create_clone_paths() {
    Diff::new(
        entry!(0x00ca_9e60, world_shapes::bhk_malleable_constraint_create_clone(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x00c8_9730, &[Sample(10)]),
                Answer(0x00c8_7700, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_8188), Sample(8)),
                Set32(Global(0x0126_830c), Sample(9)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Answer(0x00aa_13e0, &[At(4)]),
                Answer(0x00c8_7c30, &[Sample(5)]),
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
fn bhk_malleable_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00ca_9f40, world_shapes::bhk_malleable_constraint_create_cinfo(Ptr, u32) -> u32),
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
fn bhk_limited_hinge_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00ca_a5d0, world_shapes::bhk_limited_hinge_constraint_create_cinfo(Ptr, Ptr) -> u32),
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
fn hkmap_initialize_shift_paths() {
    Diff::new(entry!(
        0x00cb_1b80,
        world_shapes::hkmap_initialize_shift(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0xc)],
            &[
                Arguments(&[At(0), At(1), Bits(0x20)]),
                Region(0, 0xc),
                Region(1, 0x18),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_map_base_find_key_paths() {
    Diff::new(entry!(0x00cb_1c60, world_shapes::hk_map_base_find_key(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0xff88_a490), Bits(0xff88_2480)]),
                    Region(0, 0xc),
                    Region(4, 0x18),
                    Set32(Member(0, 8), Bits(0x4000_0003)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(0xff88_a490)),
                    Set32(Member(4, 0x14), Bits(0xff88_2480)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xff88_a490), Bits(0xff88_2480)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0xc000_0003)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xff88_a490), Bits(0xff88_2480)]),
                    Region(0, 0xc),
                    Region(4, 0x28),
                    Set32(Member(0, 8), Bits(0x4000_0003)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(0xff88_a490)),
                    Set32(Member(4, 0x14), Bits(0xff88_2580)),
                    Set32(Member(4, 0x20), Bits(u32::MAX)),
                    Set32(Member(4, 0x24), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xff88_a490), Bits(0xff88_2480)]),
                    Region(0, 0xc),
                    Region(4, 0x28),
                    Set32(Member(0, 8), Bits(0x4000_0003)),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0x10), Bits(0xff88_e490)),
                    Set32(Member(4, 0x14), Bits(0xff88_2580)),
                    Set32(Member(4, 0x20), Bits(u32::MAX)),
                    Set32(Member(4, 0x24), Bits(u32::MAX)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkmap_initialize_m_hash_mod_paths() {
    Diff::new(entry!(
        0x00cb_1e00,
        world_shapes::hkmap_initialize_m_hash_mod(Ptr)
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
                Set32(Member(0, 8), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 0x18),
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
fn bhk_rigid_body_t_scalar_deleting_destructor_paths() {
    Diff::new(
        entry!(0x00cb_30a0, world_shapes::bhk_rigid_body_t_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x00cb_2ff0, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Zero]), Answer(0x00cb_2ff0, &[Sample(2)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Prefix(0, 1),
                Answer(0x00cb_2ff0, &[Sample(2)]),
                Answer(0x00aa_4060, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_sp_collision_object_create_clone_paths() {
    Diff::new(
        entry!(0x00cb_76a0, world_shapes::bhk_sp_collision_object_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00aa_13e0, &[At(3)]),
                Answer(0x00c6_b910, &[Sample(4)]),
                Answer(0x00c6_57f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x00c6_57f0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_sp_collision_object_add_viewer_strings_paths() {
    Diff::new(entry!(
        0x00cb_7800,
        world_shapes::bhk_sp_collision_object_add_viewer_strings(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_83d0), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x100)),
                Set16(Member(1, 8), Bits(2)),
                Set16(Member(1, 0xe), Bits(0x1020)),
                Answer(0x00c8_82c0, &[Sample(3)]),
                Answer(0x00a7_d330, &[Sample(5)]),
                Answer(0x0096_ad30, &[Sample(9)]),
                Answer(0x0096_ae90, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Global(0x0126_83d0), Sample(4)),
                Set16(Member(1, 0xa), Bits(0x100)),
                Set16(Member(1, 8), Bits(0x8002)),
                Answer(0x00c8_82c0, &[Sample(3)]),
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
fn bhkmultisphereshape_initialize_globals_paths() {
    Diff::new(entry!(0x00cb_7920, world_shapes::bhkmultisphereshape_initialize_globals() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x14),
                    Set32(Global(0x0126_80f8), Sample(5)),
                    Set32(Global(0x0126_8274), Sample(6)),
                    Set32(Global(0x0126_83dc), Sample(7)),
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
fn bhk_multi_sphere_shape_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cb_8270, world_shapes::bhk_multi_sphere_shape_create_cinfo(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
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
                Set32(Member(0, 0xc), Bits(8)),
            ],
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
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00cb_7c60, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_force_controller_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00cb_9260, world_shapes::bhk_force_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[Zero, Bits(1)]), Answer(0x00a6_d290, &[Sample(2)])], &[Arguments(&[Zero, Zero]), Answer(0x00a6_d290, &[Sample(2)])], &[Arguments(&[At(0), Bits(1)]), Region(0,4), Prefix(0,1), Answer(0x00a6_d290, &[Sample(2)]), Answer(0x00aa_4060, &[Sample(4)])]], false).goes_by_address(&[0x00a6_d290]).run().assert_same();
}

#[test]
fn bhk_force_controller_apply_force_paths() {
    Diff::new(entry!(
        0x00cb_9290,
        world_shapes::bhk_force_controller_apply_force(Ptr)
    ))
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
                Region(1, 0x20),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x20),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Answer(0x0065_3290, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x20),
                Region(3, 0x1c),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(3, 0x18), Bits(0x4000_0001)),
                Answer(0x0065_3290, &[At(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x20),
                Region(3, 0x1c),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(3, 0x18), Bits(1)),
                Set32(Member(3, 0x10), Zero),
                Answer(0x0065_3290, &[At(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x20),
                Region(3, 0x1c),
                Region(5, 0xc),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(3, 0x18), Bits(1)),
                Set32(Member(3, 0x10), At(5)),
                Set32(Member(5, 8), Zero),
                Answer(0x0065_3290, &[At(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Region(1, 0x20),
                Region(3, 0x1c),
                Region(5, 0xc),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                Set32(Member(3, 0x18), Bits(1)),
                Set32(Member(3, 0x10), At(5)),
                Set32(Member(5, 8), Bits(0x2000_0000)),
                Set32(Global(0x0101_6410), Sample(7)),
                Answer(0x0065_3290, &[At(3)]),
                Answer(0x0063_1100, &[Sample(13)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x0063_1100])
    .run()
    .assert_same();
}

#[test]
fn bhk_liquid_action_create_clone_paths() {
    Diff::new(entry!(0x00cb_ca20, world_shapes::bhk_liquid_action_create_clone(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cb_c550, &[Sample(5)]),
                    Answer(0x00c8_6800, &[Sample(6)]),
                    Answer(0x00c8_7700, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00c8_6800, &[Sample(6)]),
                    Answer(0x00c8_7700, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_hinge_constraint_create_cinfo_paths() {
    Diff::new(
        entry!(0x00cb_de40, world_shapes::bhk_hinge_constraint_create_cinfo(Ptr, u32) -> u32),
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
fn hkp_hinge_constraint_data_is_valid_paths() {
    Diff::new(
        entry!(0x00cb_e750, world_shapes::hkp_hinge_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 4),
                Region(5, 4),
                Region(1, 4),
                Set32(Global(0x0101_7d00), Sample(2)),
                Set8(Member(3, 0), Bits(1)),
                Set8(Member(5, 0), Zero),
                Answer(0x00cb_2e70, &[At(3), At(5)]),
            ],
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
                Set8(Member(5, 0), Bits(0x80)),
                Answer(0x00cb_2e70, &[At(3), At(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_extra_data_construct_paths() {
    Diff::new(entry!(0x00cc_1d80, world_shapes::ni_extra_data_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0109_b220), Zero),
                    Answer(0x00a7_b2e0, &[Sample(1)]),
                    Answer(0x00a5_b690, &[Bits(1)]),
                    Answer(0x00a5_b950, &[Sample(10)]),
                    Answer(0x00fd_f1c4, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0109_b220), Zero),
                    Answer(0x00a7_b2e0, &[Sample(1)]),
                    Answer(0x00a5_b690, &[Zero]),
                    Answer(0x00a5_b950, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_extra_data_link_object_paths() {
    Diff::new(entry!(
        0x00cc_21f0,
        world_shapes::bhk_extra_data_link_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00a7_b3b0, &[Sample(3)]),
                Answer(0x00a6_3460, &[Bits(1)]),
                Answer(0x00a6_3430, &[Bits(0x4000)]),
                Answer(0x00cc_2080, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00a7_b3b0, &[Sample(3)]),
                Answer(0x00a6_3460, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00a7_b3b0, &[Sample(3)]),
                Answer(0x00a6_3460, &[Bits(1)]),
                Answer(0x00a6_3430, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00a7_b3b0, &[Sample(3)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00a6_3430, &[Zero, Bits(0x4000_0000)]),
                Answer(0x00cc_2080, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_extra_data_create_clone_paths() {
    Diff::new(entry!(0x00cc_22a0, world_shapes::bhk_extra_data_create_clone(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cc_1d80, &[Sample(4)]),
                    Answer(0x00cc_2120, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00cc_2120, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkspringaction_update_binary_copy_cinfo_paths() {
    Diff::new(entry!(
        0x00cc_2b60,
        world_shapes::bhkspringaction_update_binary_copy_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x00c8_a800, &[Sample(2)])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_a800, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x5e),
                Region(1, 0x3e),
                Set32(Member(0, 8), At(3)),
                Answer(0x00c8_a800, &[Sample(2)]),
                Answer(0x004b_4db0, &[Sample(10), Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkspringaction_initialize_globals_paths() {
    Diff::new(entry!(0x00cc_2bc0, world_shapes::bhkspringaction_initialize_globals() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8154), Sample(4)),
                    Set32(Global(0x0126_8194), Sample(5)),
                    Set32(Global(0x0126_85ac), Sample(6)),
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
fn bhkmotoraction_initialize_globals_paths() {
    Diff::new(entry!(0x00cc_33a0, world_shapes::bhkmotoraction_initialize_globals() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8154), Sample(4)),
                    Set32(Global(0x0126_8118), Sample(5)),
                    Set32(Global(0x0126_85b8), Sample(6)),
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
fn bhk_motor_action_create_clone_paths() {
    Diff::new(entry!(0x00cc_3540, world_shapes::bhk_motor_action_create_clone(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(4, 0x10),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Global(0x0126_8154), Sample(8)),
                    Set32(Global(0x0126_8118), Sample(9)),
                    Set32(Global(0x0126_85b8), Sample(10)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[At(4)]),
                    Answer(0x00c8_7c30, &[Sample(5)]),
                    Answer(0x00c8_6800, &[Sample(11)]),
                    Answer(0x00c8_7700, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Answer(0x00c8_76f0, &[Sample(3)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00c8_6800, &[Sample(11)]),
                    Answer(0x00c8_7700, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_dashpot_action_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00cc_3d30,
        world_shapes::bhk_dashpot_action_kill_cinfo(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(2, 4),
                Prefix(2, 1),
                Set32(Member(0, 0xc), At(2)),
                Answer(0x00aa_4060, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkstiffspringconstraint_initialize_globals_paths() {
    Diff::new(
        entry!(0x00cc_5930, world_shapes::bhkstiffspringconstraint_initialize_globals() -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
            &[
                Arguments(&[]),
                Region(0, 0x10),
                Set32(Global(0x0126_8188), Sample(4)),
                Set32(Global(0x0126_85f4), Sample(5)),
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
fn bhk_on_startup_callback_invoke_paths() {
    Diff::new(entry!(
        0x00c6_6570,
        world_shapes::bhk_on_startup_callback_invoke()
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(0)),
                Set32(Global(0x0126_8450), At(1)),
                Slot(1, 8, &[Sample(2)]),
            ],
            &[
                Arguments(&[]),
                Set32(ThreadLocal(0x2b4), Sample(0)),
                Set32(Global(0x0126_8450), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_world_shutdown_paths() {
    Diff::new(entry!(0x00c6_6670, world_shapes::bhk_world_shutdown()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(10, 4),
                    Set32(ThreadLocal(0x2b4), Sample(0)),
                    Set32(Global(0x0126_77a8), Bits(1)),
                    Set32(Global(0x0126_77d0), Zero),
                    Set32(Global(0x0126_77d4), At(10)),
                    Answer(0x00c6_6570, &[Sample(1)]),
                    Answer(0x00c6_d340, &[Sample(2)]),
                    Answer(0x00c6_d3c0, &[Sample(3)]),
                    Answer(0x00c9_05b0, &[Sample(5)]),
                    Answer(0x00cb_bcb0, &[Sample(9)]),
                    Slot(10, 8, &[Sample(11)]),
                    Slot(10, 0, &[Sample(12)]),
                    Answer(0x00cb_bfb0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[]),
                    Region(10, 4),
                    Set32(ThreadLocal(0x2b4), Sample(0)),
                    Set32(Global(0x0126_77a8), Zero),
                    Set32(Global(0x0126_77d0), Zero),
                    Set32(Global(0x0126_77d4), At(10)),
                    Answer(0x00c6_6570, &[Sample(1)]),
                    Answer(0x00c6_d340, &[Sample(2)]),
                    Answer(0x00c6_d3c0, &[Sample(3)]),
                    Answer(0x00cb_bcb0, &[Sample(9)]),
                    Slot(10, 8, &[Sample(11)]),
                    Slot(10, 0, &[Sample(12)]),
                    Answer(0x00cb_bfb0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[]),
                    Region(10, 4),
                    Set32(ThreadLocal(0x2b4), Sample(0)),
                    Set32(Global(0x0126_77a8), Zero),
                    Set32(Global(0x0126_77d0), Bits(1)),
                    Set32(Global(0x0126_77d4), At(10)),
                    Answer(0x00c6_6570, &[Sample(1)]),
                    Answer(0x00c6_d340, &[Sample(2)]),
                    Answer(0x00c6_d3c0, &[Sample(3)]),
                    Answer(0x00cb_f430, &[Sample(7)]),
                    Answer(0x00aa_4060, &[Sample(8)]),
                    Answer(0x00cb_bcb0, &[Sample(9)]),
                    Slot(10, 8, &[Sample(11)]),
                    Slot(10, 0, &[Sample(12)]),
                    Answer(0x00cb_bfb0, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_world_init_paths() {
    Diff::new(entry!(0x00c6_6c90, world_shapes::bhk_world_init(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(5, 0x354),
                    Region(0, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Global(0x0126_77a8), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[At(5)]),
                    Answer(0x00c9_5a80, &[Sample(7)]),
                    Slot(0, 0x8c, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(13)]),
                    Slot(0, 0xbc, &[Sample(14)]),
                    Slot(0, 0x94, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(5, 0x354),
                    Region(0, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Global(0x0126_77a8), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[At(5)]),
                    Answer(0x00c9_5a80, &[Sample(7)]),
                    Slot(0, 0x8c, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(13)]),
                    Slot(0, 0xbc, &[Sample(14)]),
                    Slot(0, 0x94, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(5, 0x354),
                    Region(0, 4),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Global(0x0126_77a8), Bits(1)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[At(5)]),
                    Answer(0x00c9_5a80, &[Sample(7)]),
                    Answer(0x00c9_77c0, &[Sample(11)]),
                    Slot(0, 0x8c, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(13)]),
                    Slot(0, 0xbc, &[Sample(14)]),
                    Slot(0, 0x94, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(5, 0x354),
                    Region(0, 4),
                    Region(15, 0x84),
                    Set32(ThreadLocal(0x2b4), Sample(2)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Global(0x0126_77a8), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[At(5)]),
                    Answer(0x00c9_5a80, &[Sample(7)]),
                    Slot(0, 0x8c, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(13)]),
                    Slot(0, 0xbc, &[Sample(14)]),
                    Slot(0, 0x94, &[At(15)]),
                    Answer(0x00cb_fd20, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_world_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00c6_6e70,
        world_shapes::bhk_world_kill_cinfo(Ptr, u8)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(3, 4),
                Prefix(3, 0xf0),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                SlotAt(Before(3, 0xf0), 128, 0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_destruct_paths() {
    Diff::new(entry!(
        0x00c7_5100,
        world_shapes::bhkragdollcontroller_destruct(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0), At(2)),
                Slot(2, 0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_share_data_destruct_paths() {
    Diff::new(entry!(
        0x00c7_6240,
        world_shapes::bhk_ragdoll_share_data_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c9_05b0, &[Sample(4), Sample(10), Sample(13)]),
                Answer(0x00a5_d3d0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(5, 4),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), Zero),
                Slot(5, 0, &[Sample(6)]),
                Answer(0x00a5_d3d0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(5, 4),
                Region(14, 4),
                Prefix(14, 1),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), At(14)),
                Slot(5, 0, &[Sample(6)]),
                Answer(0x00c7_5100, &[Sample(15)]),
                Answer(0x00aa_4060, &[Sample(17)]),
                Answer(0x00a5_d3d0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_memory_router_aligned_free_paths() {
    Diff::new(entry!(
        0x00c8_5660,
        world_shapes::hk_memory_router_aligned_free(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Prefix(1, 0x10),
                Slot(0, 8, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_memory_router_easy_free_paths() {
    Diff::new(entry!(
        0x00c8_56c0,
        world_shapes::hk_memory_router_easy_free(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Prefix(1, 0x10),
                Slot(0, 8, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mouse_spring_action_init_paths() {
    Diff::new(entry!(
        0x00c8_7260,
        world_shapes::bhk_mouse_spring_action_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(1, 0x40),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00cb_b560, &[Sample(20)]),
            Answer(0x00cb_b1b0, &[Sample(21)]),
            Slot(0, 0x8c, &[Sample(22)]),
            Answer(0x00c9_05b0, &[Sample(23)]),
            Slot(0, 0xbc, &[Sample(24)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_list_shape_create_clone_paths() {
    Diff::new(entry!(0x00c8_af10, world_shapes::bhk_list_shape_create_clone(Ptr, u32) -> u32))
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
                    Set32(Global(0x0126_86d0), Sample(10)),
                    Set32(Global(0x0126_81a0), Sample(11)),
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
fn bhk_list_shape_init_paths() {
    Diff::new(entry!(
        0x00c8_b090,
        world_shapes::bhk_list_shape_init(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(9, 0x14),
                Region(12, 8),
                Region(0, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(1, 0x14), Bits(5)),
                Set32(Member(1, 0x10), At(12)),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00cf_5640, &[At(9)]),
                SlotAt(Member(9, 0x10), 128, 8, &[Sample(10)]),
                Answer(0x00cf_50a0, &[Sample(14), Sample(17)]),
                SlotAt(Member(9, 0x10), 128, 0xc, &[Sample(15), Sample(18)]),
                Slot(0, 0x8c, &[Sample(19)]),
                Answer(0x00c9_05b0, &[Sample(20)]),
                Slot(0, 0xbc, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(9, 0x14),
                Region(12, 8),
                Region(0, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(1, 0x14), Bits(2)),
                Set32(Member(1, 0x10), At(12)),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00cf_5640, &[At(9)]),
                SlotAt(Member(9, 0x10), 128, 8, &[Sample(10)]),
                Answer(0x00cf_50a0, &[Sample(14), Sample(17)]),
                SlotAt(Member(9, 0x10), 128, 0xc, &[Sample(15), Sample(18)]),
                Slot(0, 0x8c, &[Sample(19)]),
                Answer(0x00c9_05b0, &[Sample(20)]),
                Slot(0, 0xbc, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(9, 0x14),
                Region(0, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(1, 0x14), Zero),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00cf_5640, &[At(9)]),
                SlotAt(Member(9, 0x10), 128, 8, &[Sample(10)]),
                Slot(0, 0x8c, &[Sample(19)]),
                Answer(0x00c9_05b0, &[Sample(20)]),
                Slot(0, 0xbc, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkrigidbody_initialize_paths() {
    Diff::new(entry!(0x00c8_f670, world_shapes::bhkrigidbody_initialize(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x18),
                    Region(3, 4),
                    Prefix(0, 1),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x18),
                    Prefix(0, 1),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(2, 0x14),
                    Region(0, 0x18),
                    Prefix(0, 1),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00aa_4060, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_entity_listener_add_entity_paths() {
    Diff::new(entry!(
        0x00c9_a460,
        world_shapes::bhk_entity_listener_add_entity(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00fd_f1c0, &[Sample(3)]),
                Answer(0x0063_1540, &[Sample(4)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00fd_f1c0, &[Sample(3)]),
                Answer(0x0063_1540, &[Sample(4)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(1, 4, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_entity_listener_remove_entity_paths() {
    Diff::new(entry!(
        0x00c9_a520,
        world_shapes::bhk_entity_listener_remove_entity(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 4), Bits(0x4000_0000)),
                Answer(0x00fd_f1c0, &[Sample(4)]),
                Answer(0x0063_1620, &[Sample(5)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(1, 4), Bits(0x4000_0000)),
                Answer(0x00fd_f1c0, &[Sample(4)]),
                Answer(0x0063_1620, &[Sample(5)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(1, 4, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_phantom_set_transform_paths() {
    Diff::new(entry!(
        0x00c9_e910,
        world_shapes::hkp_shape_phantom_set_transform(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x40),
                Region(0, 0xf0),
                Region(34, 0x7c),
                Region(35, 0xc),
                Region(39, 4),
                Set32(Member(0, 8), At(34)),
                Set32(Member(34, 0x78), At(35)),
                Set32(Global(0x0101_1588), Sample(37)),
                Set32(Global(0x0101_158c), Sample(38)),
                Set32(Member(0, 0x10), At(39)),
                Slot(39, 0x1c, &[Sample(40)]),
                Answer(0x00d0_7ec0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x40),
                Region(0, 0xf0),
                Set32(Member(0, 8), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_phantom_set_position_paths() {
    Diff::new(entry!(
        0x00c9_e990,
        world_shapes::hkp_shape_phantom_set_position(Ptr, Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Region(0, 0xf0),
                Region(11, 0x7c),
                Region(12, 0xc),
                Region(16, 4),
                Set32(Member(0, 8), At(11)),
                Set32(Member(11, 0x78), At(12)),
                Set32(Global(0x0101_1588), Sample(14)),
                Set32(Global(0x0101_158c), Sample(15)),
                Set32(Member(0, 0x10), At(16)),
                Slot(16, 0x1c, &[Sample(17)]),
                Answer(0x00d0_7ec0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Region(0, 0xf0),
                Set32(Member(0, 8), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_phantom_calc_aabb_paths() {
    Diff::new(entry!(
        0x00c9_ea00,
        world_shapes::hkp_shape_phantom_calc_aabb(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Region(2, 0x7c),
            Region(3, 0xc),
            Region(7, 4),
            Set32(Member(0, 8), At(2)),
            Set32(Member(2, 0x78), At(3)),
            Set32(Global(0x0101_1588), Sample(5)),
            Set32(Global(0x0101_158c), Sample(6)),
            Set32(Member(0, 0x10), At(7)),
            Slot(7, 0x1c, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_sphere_shape_copy_members_paths() {
    Diff::new(entry!(
        0x00ca_0740,
        world_shapes::bhk_sphere_shape_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 4),
            Region(2, 0x14),
            Region(3, 8),
            Slot(0, 0xb4, &[At(3)]),
            Answer(0x00c8_4df0, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollpenetrationutil_destruct_paths() {
    Diff::new(entry!(
        0x00ca_2020,
        world_shapes::bhkragdollpenetrationutil_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 8), At(2)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Zero),
                Slot(2, 0, &[Sample(3)]),
                Answer(0x00ca_1fb0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00ca_1fb0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00ca_1fb0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c9_05b0, &[Sample(7)]),
                Answer(0x00ca_1fb0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(8, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), At(8)),
                Slot(8, 0, &[Sample(9)]),
                Answer(0x00ca_1fb0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hknitristripsshape_update_interlocked_increment_paths() {
    Diff::new(entry!(0x00ca_47a0, world_shapes::hknitristripsshape_update_interlocked_increment(u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,8), Region(1,8), Set32(Member(0,0),Bits(1)), Set32(Member(1,0),Zero), Answer(0x00fd_f1c4, &[Bits(1)])], &[Arguments(&[At(0), At(1)]), Region(0,8), Region(1,8), Set32(Member(0,0),Bits(1)), Set32(Member(1,0),Bits(1))], &[Arguments(&[At(0), At(1)]), Region(0,8), Region(1,8), Set32(Member(0,0),Zero), Set32(Member(1,0),Bits(1)), Answer(0x00fd_f1c0, &[Sample(6)])], &[Arguments(&[At(0), At(1)]), Region(0,8), Region(1,8), Region(2,4), Set32(Member(0,0),At(2)), Set32(Member(1,0),Bits(1)), Answer(0x00fd_f1c4, &[Zero]), Slot(2,4, &[Sample(5)]), Answer(0x00fd_f1c0, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn bhk_packed_ni_tri_strips_shape_create_clone_paths() {
    Diff::new(
        entry!(0x00ca_56b0, world_shapes::bhk_packed_ni_tri_strips_shape_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00c8_76f0, &[Sample(3)]),
            Answer(0x00ca_53b0, &[Sample(4)]),
            Slot(0, 0xc4, &[Sample(5)]),
            Answer(0x00c8_7700, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_packed_ni_tri_strips_shape_init_paths() {
    Diff::new(entry!(
        0x00ca_5870,
        world_shapes::bhk_packed_ni_tri_strips_shape_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00ca_39f0, &[Sample(7)]),
            Slot(0, 0x8c, &[Sample(8)]),
            Answer(0x00c9_05b0, &[Sample(9)]),
            Slot(0, 0xbc, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ni_tri_strips_shape_copy_members_paths() {
    Diff::new(entry!(
        0x00ca_6720,
        world_shapes::bhk_ni_tri_strips_shape_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 4),
            Region(2, 0x14),
            Region(3, 0x30),
            Slot(0, 0xb4, &[At(3)]),
            Answer(0x00c8_4df0, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ni_tri_strips_shape_create_clone_paths() {
    Diff::new(
        entry!(0x00ca_6990, world_shapes::bhk_ni_tri_strips_shape_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00c8_76f0, &[Sample(3)]),
            Answer(0x00ca_6670, &[Sample(4)]),
            Slot(0, 0xc4, &[Sample(5)]),
            Answer(0x00c8_7700, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ni_tri_strips_shape_link_object_paths() {
    Diff::new(entry!(
        0x00ca_76b0,
        world_shapes::bhk_ni_tri_strips_shape_link_object(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Set32(Member(1, 4), Zero),
                Slot(0, 0xb4, &[Zero]),
                Answer(0x00a6_3460, &[Zero]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Set32(Member(1, 4), Bits(0x0400_0000)),
                Slot(0, 0xb4, &[Zero]),
                Answer(0x00a6_3460, &[Zero]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x20),
                Region(15, 0xc),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x0180_0001)),
                Set32(Member(2, 0x1c), Bits(0xe680_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), Bits(2)),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5), Sample(9), Sample(11)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Bits(1), Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(19), Sample(25)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x18),
                Region(15, 0xc),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x4180_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), Bits(2)),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Bits(1), Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(19), Sample(25)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x18),
                Region(15, 0xc),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x4180_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), Bits(3)),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Bits(3), Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(25)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x18),
                Region(15, 0xc),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x4180_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), Zero),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Bits(3), Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c0, &[Sample(19), Sample(25)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x18),
                Region(15, 0xc),
                Region(16, 4),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x4180_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), At(16)),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Bits(3), Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                Slot(16, 4, &[Sample(18)]),
                Answer(0x00fd_f1c0, &[Sample(19), Sample(25)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0x18),
                Region(15, 0xc),
                Region(16, 4),
                Set32(Member(1, 4), Zero),
                Set32(Member(2, 0x14), Bits(0x0980_0000)),
                Set32(Member(2, 0x10), Bits(0x4180_0001)),
                Set32(Member(2, 0xc), At(15)),
                Set32(Member(15, 0), At(16)),
                Set32(Member(15, 8), Bits(2)),
                Slot(0, 0xb4, &[At(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00ca_47f0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(10), Sample(12)]),
                Answer(0x00a6_3430, &[Zero, Bits(1)]),
                Answer(0x00a6_7000, &[Sample(14), Sample(21)]),
                Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                Slot(16, 4, &[Sample(18)]),
                Answer(0x00fd_f1c0, &[Sample(25)]),
                Answer(0x00c8_4cc0, &[Sample(26)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_malleable_constraint_cinfo_apply_scale_paths() {
    Diff::new(entry!(
        0x00ca_9940,
        world_shapes::hk_malleable_constraint_cinfo_apply_scale(f32, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Bits(0x8000_0001), Zero])],
            &[
                Arguments(&[Bits(0x8000_0001), At(1)]),
                Region(1, 0x10),
                Region(2, 4),
                Set32(Member(1, 0xc), At(2)),
                Slot(2, 0x20, &[Zero]),
                Answer(0x00cc_96b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0001), At(1)]),
                Region(1, 0x10),
                Set32(Member(1, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x8000_0001), At(1)]),
                Region(1, 0x10),
                Region(2, 4),
                Set32(Member(1, 0xc), At(2)),
                Slot(2, 0x20, &[Bits(1)]),
                Answer(0x00cb_d9e0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0001), At(1)]),
                Region(1, 0x10),
                Region(2, 4),
                Set32(Member(1, 0xc), At(2)),
                Slot(2, 0x20, &[Bits(0x8000_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_malleable_constraint_cinfo_create_data_paths() {
    Diff::new(
        entry!(0x00ca_9da0, world_shapes::hk_malleable_constraint_cinfo_create_data(Ptr) -> u32),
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
                Answer(0x00ca_9aa0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Bits(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhklimitedhingeconstraint_create_data_paths() {
    Diff::new(entry!(0x00ca_a3f0, world_shapes::bhklimitedhingeconstraint_create_data(Ptr) -> u32))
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
                    Answer(0x00cb_9090, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Member(0, 4), Bits(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_rigid_body_t_create_clone_paths() {
    Diff::new(entry!(0x00cb_3a40, world_shapes::bhk_rigid_body_t_create_clone(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x00c8_76f0, 0x00cb_39d0, 0x00cb_30d0, 0x00c8_7700])
        .with_paths(
            &[&[
                Arguments(&[At(0), At(2)]),
                Region(0, 0x40),
                Region(2, 0x20),
                Set32(Member(2, 0x10), Bits(0x3f80_0000)),
                Region(3, 0x60),
                Slot(0, 0xb4, &[At(3)]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Answer(0x00c8_76f0, &[Sample(3)]),
                Slot(0, 0xfc, &[Sample(4), Sample(7)]),
                Region(1, 0x60),
                Set32(Global(0x0126_810c), Sample(9)),
                Set32(Global(0x0126_81fc), Sample(10)),
                Set32(Global(0x0126_81bc), Sample(11)),
                Set32(Global(0x0126_83c0), Sample(12)),
                Answer(0x00aa_3e40, &[At(1)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
                Answer(0x00c8_f2a0, &[Sample(6)]),
                Answer(0x00c8_7700, &[Sample(8)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a5_d3a0])
        .run()
        .assert_same();
}

#[test]
fn bhk_multi_sphere_shape_create_clone_paths() {
    Diff::new(
        entry!(0x00cb_79d0, world_shapes::bhk_multi_sphere_shape_create_clone(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(3, 0x14),
                Region(0, 4),
                Set32(Global(0x0126_80f8), Sample(8)),
                Set32(Global(0x0126_8274), Sample(9)),
                Set32(Global(0x0126_83dc), Sample(10)),
                Answer(0x00c8_76f0, &[Sample(2)]),
                Answer(0x00aa_13e0, &[At(3)]),
                Answer(0x00c8_7c30, &[Sample(4)]),
                Slot(0, 0xc4, &[Sample(11)]),
                Answer(0x00c8_7700, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00c8_76f0, &[Sample(2)]),
                Answer(0x00aa_13e0, &[Zero]),
                Slot(0, 0xc4, &[Sample(11)]),
                Answer(0x00c8_7700, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_multi_sphere_shape_init_paths() {
    Diff::new(entry!(
        0x00cb_7b80,
        world_shapes::bhk_multi_sphere_shape_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(1, 0xc),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00d2_a760, &[Sample(9)]),
            Slot(0, 0x8c, &[Sample(10)]),
            Answer(0x00c9_05b0, &[Sample(11)]),
            Slot(0, 0xbc, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_multi_sphere_shape_kill_cinfo_paths() {
    Diff::new(entry!(
        0x00cb_8330,
        world_shapes::bhk_multi_sphere_shape_kill_cinfo(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(ThreadLocal(0x2b4), Sample(2)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(4, 0x14),
                Region(3, 0x10),
                Region(5, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(3, 0xc), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 0x10, &[Sample(9)]),
                Answer(0x00aa_4060, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x10),
                Region(4, 0x14),
                Region(3, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(3, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00aa_4060, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_orient_hinged_body_action_create_clone_paths() {
    Diff::new(
        entry!(0x00cb_86f0, world_shapes::bhk_orient_hinged_body_action_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00c8_76f0, &[Sample(3)]),
            Answer(0x00cb_84f0, &[Sample(4)]),
            Slot(0, 0xc8, &[Sample(5)]),
            Answer(0x00c8_7700, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_orient_hinged_body_action_init_paths() {
    Diff::new(entry!(
        0x00cb_88d0,
        world_shapes::bhk_orient_hinged_body_action_init(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(1, 0x38),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00d2_acf0, &[Sample(10)]),
            Slot(0, 0x8c, &[Sample(11)]),
            Answer(0x00c9_05b0, &[Sample(12)]),
            Slot(0, 0xbc, &[Sample(13)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_liquid_action_init_paths() {
    Diff::new(entry!(
        0x00cb_d520,
        world_shapes::bhk_liquid_action_init(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 0x24),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Region(19, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(19, 0), Bits(1)),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d2_c910, &[Sample(16)]),
                Slot(0, 0x8c, &[Sample(17)]),
                Answer(0x00c9_05b0, &[Sample(18)]),
                Answer(0x00c8_5ef0, &[At(19)]),
                Answer(0x0065_3290, &[Zero]),
                Slot(0, 0xbc, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 0x24),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Region(19, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(19, 0), Zero),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d2_c910, &[Sample(16)]),
                Slot(0, 0x8c, &[Sample(17)]),
                Answer(0x00c9_05b0, &[Sample(18)]),
                Answer(0x00c8_5ef0, &[At(19)]),
                Slot(0, 0xbc, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 0x24),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Region(19, 4),
                Region(21, 0xc),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(19, 0), Bits(1)),
                Set32(Member(21, 8), Zero),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d2_c910, &[Sample(16)]),
                Slot(0, 0x8c, &[Sample(17)]),
                Answer(0x00c9_05b0, &[Sample(18)]),
                Answer(0x00c8_5ef0, &[At(19)]),
                Answer(0x0065_3290, &[At(21)]),
                Slot(0, 0xbc, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 0x24),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Region(19, 4),
                Region(21, 0xc),
                Region(22, 0x1c),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(19, 0), Bits(1)),
                Set32(Member(21, 8), At(22)),
                Set32(Member(22, 0x18), Zero),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d2_c910, &[Sample(16)]),
                Slot(0, 0x8c, &[Sample(17)]),
                Answer(0x00c9_05b0, &[Sample(18)]),
                Answer(0x00c8_5ef0, &[At(19)]),
                Answer(0x0065_3290, &[At(21)]),
                Slot(0, 0xbc, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x18),
                Region(0, 0x24),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 6),
                Region(19, 4),
                Region(21, 0xc),
                Region(22, 0x1c),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(19, 0), Bits(1)),
                Set32(Member(21, 8), At(22)),
                Set32(Member(22, 0x18), Bits(1)),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d2_c910, &[Sample(16)]),
                Slot(0, 0x8c, &[Sample(17)]),
                Answer(0x00c9_05b0, &[Sample(18)]),
                Answer(0x00c8_5ef0, &[At(19)]),
                Answer(0x0065_3290, &[At(21)]),
                Answer(0x00cb_cbd0, &[Sample(24)]),
                Slot(0, 0xbc, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_hinge_constraint_cinfo_create_data_paths() {
    Diff::new(entry!(0x00cb_dcb0, world_shapes::hk_hinge_constraint_cinfo_create_data(Ptr) -> u32))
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
                    Answer(0x00cb_e7b0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Member(0, 4), Bits(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkmultithreadedsystem_release_paths() {
    Diff::new(entry!(
        0x00cb_f2f0,
        world_shapes::bhkmultithreadedsystem_release(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(5, 0x14),
                Region(6, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0xc), Bits(0x20)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00d0_55c0, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(5, 0x14),
                Region(6, 4),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 0xc), Bits(0x20)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00d0_55c0, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 8, &[Sample(7)]),
                Answer(0x00c9_05b0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkextradata_update_interlocked_increment_paths() {
    Diff::new(entry!(
        0x00cc_2080,
        world_shapes::bhkextradata_update_interlocked_increment(Ptr, u32)
    ))
    .goes_by_address(&[0x00cc_1a10])
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00fd_f1c0, &[Sample(2)]),
                Answer(0x00cc_1a10, &[Sample(7)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x24),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00fd_f1c0, &[Sample(2)]),
                Answer(0x00cc_1b40, &[Sample(6)]),
                Answer(0x00cc_1a10, &[Sample(7)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00fd_f1c0, &[Sample(2)]),
                Answer(0x00cc_1b40, &[Sample(6)]),
                Answer(0x00cc_1a10, &[Sample(7)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(1, 4, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_spring_action_create_clone_paths() {
    Diff::new(entry!(0x00cc_2c60, world_shapes::bhk_spring_action_create_clone(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 0x10),
                    Region(0, 4),
                    Set32(Global(0x0126_8154), Sample(7)),
                    Set32(Global(0x0126_8194), Sample(8)),
                    Set32(Global(0x0126_85ac), Sample(9)),
                    Answer(0x00c8_76f0, &[Sample(2)]),
                    Answer(0x00aa_13e0, &[At(3)]),
                    Answer(0x00c8_7c30, &[Sample(4)]),
                    Slot(0, 0xd0, &[Sample(10)]),
                    Answer(0x00c8_7700, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x00c8_76f0, &[Sample(2)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Slot(0, 0xd0, &[Sample(10)]),
                    Answer(0x00c8_7700, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_spring_action_init_paths() {
    Diff::new(entry!(
        0x00cc_3050,
        world_shapes::bhk_spring_action_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(1, 0x3e),
            Region(9, 0x5e),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00d4_d340, &[At(9)]),
            Answer(0x00d4_d410, &[Sample(28)]),
            Slot(0, 0x8c, &[Sample(29)]),
            Answer(0x00c9_05b0, &[Sample(30)]),
            Slot(0, 0xbc, &[Sample(31)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_motor_action_init_paths() {
    Diff::new(entry!(
        0x00cc_3710,
        world_shapes::bhk_motor_action_init(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(3, 0x14),
            Region(4, 4),
            Region(5, 6),
            Region(1, 0x28),
            Region(0, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(3, 0x10), At(4)),
            Answer(0x00c8_5750, &[At(3)]),
            Slot(4, 4, &[At(5)]),
            Answer(0x00d4_d720, &[Sample(14)]),
            Slot(0, 0x8c, &[Sample(15)]),
            Answer(0x00c9_05b0, &[Sample(16)]),
            Slot(0, 0xbc, &[Sample(17)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_stiff_spring_constraint_cinfo_create_data_paths() {
    Diff::new(
        entry!(0x00cc_5ae0, world_shapes::hk_stiff_spring_constraint_cinfo_create_data(Ptr) -> u32),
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
                Answer(0x00d4_f0f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Set32(Member(0, 4), Bits(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkworld_update_global_paths() {
    Diff::new(entry!(
        0x00c6_8750,
        world_shapes::bhkworld_update_global(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Set32(Global(0x0126_77d8), Sample(2)),
            Answer(0x00c6_6c00, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ni_collision_object_synchronize_paths() {
    Diff::new(entry!(
        0x00c6_c3d0,
        world_shapes::bhk_ni_collision_object_synchronize(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(ThreadLocal(0x2c0), Sample(2)),
            Answer(0x00c6_c110, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_wind_strength_limit_paths() {
    Diff::new(entry!(
        0x00c7_4550,
        world_shapes::initialize_wind_strength_limit(f32, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011b_02dc), Sample(2)),
            Set32(Global(0x0126_7c14), Sample(3)),
            Set32(Global(0x0126_7c18), Sample(4)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_initialize_offset_paths() {
    Diff::new(entry!(
        0x00c7_5ad0,
        world_shapes::bhkragdollcontroller_initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x2a8),
            Region(2, 0x1c),
            Region(1, 0x38),
            Region(7, 4),
            Region(8, 0x30),
            Set32(Member(0, 0x2a4), At(2)),
            Set32(Member(0, 0x4c), At(7)),
            Set32(Member(7, 0), At(8)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_motion_get_motion_state_and_velocities_and_deactivation_type_paths() {
    Diff::new(entry!(
        0x00c8_6610,
        world_shapes::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0xf0),
            Region(1, 0xf0),
            Answer(0x00c8_6660, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_motion_state_assign_paths() {
    Diff::new(entry!(
        0x00c8_6660,
        world_shapes::hk_motion_state_assign(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xaf), Region(0, 0xaf)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_serializable_destructor_paths() {
    Diff::new(entry!(
        0x00c8_77b0,
        world_shapes::bhk_serializable_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00aa_4060, &[Sample(4)]),
            Answer(0x00c8_7d20, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkrigidbody_initialize_count_paths() {
    Diff::new(entry!(
        0x00c8_cdb0,
        world_shapes::bhkrigidbody_initialize_count(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x30)]], false)
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_cinfo_scale_paths() {
    Diff::new(entry!(
        0x00c8_cdf0,
        world_shapes::bhk_rigid_body_cinfo_scale(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xb4)]], true)
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_kill_paths() {
    Diff::new(entry!(0x00c8_da40, world_shapes::bhk_rigid_body_kill(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(ThreadLocal(0x2b4), Sample(1)),
                Answer(0x004e_e920, &[Sample(2)]),
                Answer(0x00c9_d4c0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_paths() {
    Diff::new(entry!(0x00c9_0db0, world_shapes::initialize(Ptr, f32)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Set32(Global(0x0101_1598), Sample(2)),
                Set32(Global(0x0101_159c), Sample(3)),
                Set32(Global(0x0101_1588), Sample(4)),
                Set32(Global(0x0101_158c), Sample(5)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_phantom_destruct_paths() {
    Diff::new(entry!(0x00c9_f3b0, world_shapes::bhk_phantom_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8238), Sample(3)),
                Answer(0x00c8_76a0, &[Sample(2)]),
                Answer(0x00c8_5790, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_mouse_spring_action_hkp_mouse_spring_action_paths() {
    Diff::new(entry!(0x00cb_b4e0, world_shapes::hkp_mouse_spring_action_hkp_mouse_spring_action(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x60), Set32(Global(0x0101_6248),Sample(3)), Set32(Global(0x0101_7870),Sample(5)), Set32(Global(0x0101_b2d0),Sample(7)), Set32(Global(0x0101_ffc0),Sample(9)), Answer(0x00d2_b260, &[Sample(2)]), Answer(0x00cb_0c10, &[Sample(24)])]], true).run().assert_same();
}

#[test]
fn bhk_hinge_constraint_destruct_paths() {
    Diff::new(entry!(
        0x00cb_d970,
        world_shapes::bhk_hinge_constraint_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_8434), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_9640, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_extra_data_destruct_paths() {
    Diff::new(entry!(
        0x00cc_1e40,
        world_shapes::ni_extra_data_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Answer(0x00cc_1cf0, &[Sample(3)]),
            Answer(0x00aa_10f0, &[Sample(6)]),
            Answer(0x00a7_b300, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_simple_array_av_level_allocate_paths() {
    Diff::new(
        entry!(0x00c7_fc20, world_shapes::bs_simple_array_av_level_allocate(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00aa_3e40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_simple_array_av_level_reallocate_paths() {
    Diff::new(
        entry!(0x00c7_fc40, world_shapes::bs_simple_array_av_level_reallocate(Ptr, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00aa_4150, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_transform_point_paths() {
    Diff::new(entry!(
        0x00c9_8780,
        world_shapes::hkdebugdisplay_invoke_transform_point(Ptr, u32, u32, u32, u32, u32, u32)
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
            ]),
            Answer(0x00c7_f7a0, &[Sample(7), Sample(8)]),
            Answer(0x00c9_86c0, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_box_shape_get_aabb_impl_paths() {
    Diff::new(entry!(
        0x00c9_dc10,
        world_shapes::hkp_box_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x14),
            Answer(0x00c9_e120, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_proxy_set_position_paths() {
    Diff::new(entry!(
        0x00ca_c920,
        world_shapes::hkp_character_proxy_set_position(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x60),
            Answer(0x00c9_e990, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_simple_array_bone_transf_deallocate_paths() {
    Diff::new(entry!(
        0x00cb_9cb0,
        world_shapes::bs_simple_array_bone_transf_deallocate(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00aa_4060, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_memory_manager_resize_paths() {
    Diff::new(entry!(0x00cb_9cc0, world_shapes::query_memory_manager_resize(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00aa_4150, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}
