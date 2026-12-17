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

use engine_typed::havok::{allocator_tables, HAVOK};

#[test]
fn hk_pseudo_random_generator_get_random_vector11_paths() {
    Diff::new(entry!(
        0x00d7_a4b0,
        allocator_tables::hk_pseudo_random_generator_get_random_vector11(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 8),
            Region(1, 0x10),
            Set32(Global(0x0102_29c0), Sample(2)),
            Set32(Global(0x0102_29c4), Sample(3)),
            Set32(Global(0x0101_1590), Sample(4)),
            Set32(Global(0x0101_1594), Sample(5)),
            Set32(Member(0, 4), Bits(0xc314_9fd9)),
            Set32(Global(0x0109_9378), Sample(7)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn point_to_plane_is_valid_paths() {
    Diff::new(entry!(0x00d8_4b70, allocator_tables::point_to_plane_is_valid(Ptr, u32) -> u32))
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
fn hk_kd_tree_building_utils_complete_distributed_build_paths() {
    Diff::new(entry!(
        0x00d9_d950,
        allocator_tables::hk_kd_tree_building_utils_complete_distributed_build(Ptr, i32, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0800_0000), Zero, At(3)]),
                Region(0, 4),
                Region(4, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Bits(0x8000_0000)),
                Set32(Member(3, 0), Bits(2)),
                Set32(Member(4, 0x50), Zero),
                Set32(Member(3, 4), Bits(0x2000_0002)),
                Set32(Member(4, 0x60), Bits(0x8081_ff90)),
                Set32(Member(4, 0x30), Zero),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8800_0000),
                Zero,
                Bits(0x3433_0000),
            ])],
            &[
                Arguments(&[At(0), Bits(0x0800_0000), Zero, At(3)]),
                Region(0, 4),
                Region(4, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Zero),
                Set32(Member(3, 0), Bits(0x2000_0002)),
                Set32(Member(4, 0x50), Bits(0x8000_0000)),
                Set32(Member(3, 4), Bits(2)),
                Set32(Member(4, 0x60), Bits(0x0081_fdf0)),
                Set32(Member(4, 0x30), Bits(0x8081_ff80)),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0800_0000), At(2), At(3)]),
                Region(0, 0x10),
                Region(4, 0x68),
                Region(3, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Zero),
                Set32(Member(3, 0), Bits(0x2000_0002)),
                Set32(Member(4, 0x50), Bits(0x8000_0000)),
                Set32(Member(3, 4), Bits(2)),
                Set32(Member(4, 0x60), Bits(0x0081_fdf0)),
                Set32(Member(4, 0x30), Bits(0x8081_ff80)),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
                Set32(Member(2, 8), Zero),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0800_0000), At(2), At(3)]),
                Region(0, 0x10),
                Region(4, 0x68),
                Region(3, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Zero),
                Set32(Member(3, 0), Bits(0x2000_0002)),
                Set32(Member(4, 0x50), Bits(0x8000_0000)),
                Set32(Member(3, 4), Bits(2)),
                Set32(Member(4, 0x60), Bits(0x0081_fdf0)),
                Set32(Member(4, 0x30), Bits(0x8081_ff80)),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0800_0000), At(2), At(3)]),
                Region(0, 0x10),
                Region(4, 0x68),
                Region(3, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Zero),
                Set32(Member(3, 0), Bits(0x2000_0002)),
                Set32(Member(4, 0x50), Bits(0x8000_0000)),
                Set32(Member(3, 4), Bits(2)),
                Set32(Member(4, 0x60), Bits(0x0081_fdf0)),
                Set32(Member(4, 0x30), Bits(0x8081_ff80)),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Set32(Member(2, 0), Bits(0x8000_0005)),
                Set32(Member(2, 4), Bits(0xa000_0004)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0800_0000), At(2), At(3)]),
                Region(0, 0x10),
                Region(4, 0x68),
                Region(3, 0xc),
                Region(2, 0x10),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0x40), Zero),
                Set32(Member(3, 0), Bits(0x2000_0002)),
                Set32(Member(4, 0x50), Bits(0x8000_0000)),
                Set32(Member(3, 4), Bits(2)),
                Set32(Member(4, 0x60), Bits(0x0081_fdf0)),
                Set32(Member(4, 0x30), Bits(0x8081_ff80)),
                Set32(Member(3, 8), Bits(0x1fff_fffa)),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 0), Bits(0x8000_0005)),
                Set32(Member(2, 4), Bits(0xa000_0004)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_2_paths() {
    Diff::new(entry!(0x00da_0ba0, allocator_tables::get_offset_2(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(0, 4),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 4),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 4),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), Bits(9)),
                    Set32(Member(1, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writer_listener_cache_get_cached_data_object_paths() {
    Diff::new(entry!(0x00db_ebe0, allocator_tables::writer_listener_cache_get_cached_data_object(Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set32(Member(0,0),Bits(1)), Answer(0x00db_a980, &[Bits(1)]), Answer(0x00db_a780, &[Sample(11)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set32(Member(0,0),Zero), Answer(0x00db_a780, &[Sample(11)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x14), Region(7,0x14), Region(8,4), Set32(Member(0,0),Bits(0x8000_0000)), Set32(Member(0,0x10),At(7)), Set32(Member(7,0x10),At(8)), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(4)]), Answer(0x00db_a760, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set32(Member(0,0),Bits(0x8000_0000)), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(u32::MAX)]), Answer(0x00db_a780, &[Sample(11)])]], false).run().assert_same();
}

#[test]
fn writer_member_write_flags_to_bytes_paths() {
    Diff::new(entry!(
        0x00db_f0d0,
        allocator_tables::writer_member_write_flags_to_bytes(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 8),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), Bits(6)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 8),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), Bits(0x0400_0006)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 8),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), Bits(4)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00c9_08c0, &[Sample(6)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0), Zero),
                Answer(0x00c8_5750, &[At(3), At(27)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 0x10),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(0xc)),
                Set32(Member(0, 8), Bits(0x1000_0000)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 0x10),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(0xc)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00c9_08c0, &[Sample(6), Sample(29)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Region(7, 0x10),
                Region(1, 4),
                Region(27, 0x10),
                Set32(Member(0, 4), Bits(0xc)),
                Set32(Member(0, 8), Bits(8)),
                Set32(Member(0, 0), At(7)),
                Answer(0x00c8_5750, &[At(3), At(27)]),
                Answer(0x00c9_08c0, &[Sample(6), Sample(29)]),
                Answer(0x00ec_61c0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_map_base_get_paths() {
    Diff::new(entry!(0x00dc_3b90, allocator_tables::hk_map_base_get(Ptr, u32, u32, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                    Region(0, 0xc),
                    Region(6, 0x20),
                    Region(3, 8),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0), At(6)),
                    Answer(0x00dc_3920, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Bits(0x3433_0000)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0xc000_0000)),
                    Answer(0x00dc_3920, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn read_string_paths() {
    Diff::new(entry!(0x00dc_5d90, allocator_tables::read_string(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x14),
                    Region(1, 0x11),
                    Region(7, 0x14),
                    Region(0, 0x30),
                    Region(12, 0x24),
                    Set32(Member(0, 0x28), Bits(8)),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x24), At(12)),
                    Answer(0x00dc_5bd0, &[At(1)]),
                    Answer(0x00c8_5750, &[At(2), At(7)]),
                    Answer(0x00c8_5690, &[Bits(0x10)]),
                    Answer(0x00dd_90d0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(12, 0x34),
                    Set32(Member(0, 0x24), At(12)),
                    Answer(0x00dc_5bd0, &[Bits(0xbfff_fff4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x14),
                    Region(1, 0x11),
                    Region(7, 0x14),
                    Region(0, 0x30),
                    Region(12, 0x24),
                    Set32(Member(0, 0x28), Bits(8)),
                    Set32(Member(0, 0x2c), Bits(8)),
                    Set32(Member(0, 0x24), At(12)),
                    Answer(0x00dc_5bd0, &[At(1)]),
                    Answer(0x00c8_5750, &[At(2), At(7)]),
                    Answer(0x00c8_5690, &[Bits(0x10)]),
                    Answer(0x00dd_90d0, &[Sample(5)]),
                    Answer(0x00c9_0940, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_save_contact_points_util_get_serialized_agent_type_paths() {
    Diff::new(entry!(0x00dc_d4d0, allocator_tables::hkp_save_contact_points_util_get_serialized_agent_type(u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Bits(0x00d3_fe90)])], &[Arguments(&[Bits(0x00d3_9390)])], &[Arguments(&[Bits(0x00d4_1a30)])], &[Arguments(&[Bits(0x00d4_0d80)])], &[Arguments(&[Bits(0x00d3_2cd0)])], &[Arguments(&[Bits(0x00da_6eb0)])], &[Arguments(&[Bits(0x00d2_d890)])], &[Arguments(&[Bits(0x00d3_5770)])], &[Arguments(&[Bits(0x00d3_65d0)])], &[Arguments(&[Zero])]], false).run().assert_same();
}

#[test]
fn get_convex_vertices_from_plane_equations_paths() {
    Diff::new(
        entry!(0x00dd_6270, allocator_tables::get_convex_vertices_from_plane_equations(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x4000_0000)),
                Answer(0x00d7_6ca0, &[Sample(3)]),
                Answer(0x00d7_4d40, &[Sample(5)]),
                Answer(0x00d7_74a0, &[Zero]),
                Answer(0x00d7_6120, &[Sample(8)]),
                Answer(0x00d7_6940, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x4000_0000)),
                Answer(0x00d7_6ca0, &[Sample(3)]),
                Answer(0x00d7_4d40, &[Sample(5)]),
                Answer(0x00d7_74a0, &[Bits(u32::MAX)]),
                Answer(0x00d7_6940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_paths() {
    Diff::new(entry!(0x00dd_a850, allocator_tables::query(u32) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(5)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(3)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(4)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(6)),
                    Answer(0x00dd_a830, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(8)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkppaircollisionfilter_destruct_paths() {
    Diff::new(entry!(
        0x00de_f160,
        allocator_tables::hkppaircollisionfilter_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(8, 0x14),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8)]),
                Answer(0x00cb_1e40, &[Sample(10)]),
                Answer(0x00a2_9680, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(8, 0x14),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x00c8_5750, &[At(8)]),
                Answer(0x00cb_1e40, &[Sample(10)]),
                Answer(0x00a2_9680, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkppaircollisionfilter_destruct_2_paths() {
    Diff::new(
        entry!(0x00de_f350, allocator_tables::hkppaircollisionfilter_destruct_2(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x40),
                Region(11, 0x14),
                Answer(0x00cb_fba0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(11)]),
                Answer(0x00cb_2030, &[Sample(13)]),
                Answer(0x00c9_0510, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x40),
                Region(11, 0x14),
                Answer(0x00cb_fba0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(11)]),
                Answer(0x00cb_2030, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_apply_record_paths() {
    Diff::new(entry!(
        0x00df_25f0,
        allocator_tables::invoke_apply_record(u32, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[
                Sample(0),
                Bits(0x8007_2040),
                Bits(0x8899_8865),
            ])],
            &[
                Arguments(&[Sample(0), At(1), Bits(0x58af_88e5)]),
                Region(1, 4),
                Set8(Member(1, 0), Bits(0x80)),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(0x58af_88e5)]),
                Region(1, 0x11),
                Set8(Member(1, 0), Zero),
                Set8(Member(1, 0x10), Bits(0x80)),
                Answer(0x00df_25d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(0x58af_88e5)]),
                Region(1, 0x11),
                Set8(Member(1, 0), Bits(1)),
                Set8(Member(1, 0x10), Bits(0x80)),
                Answer(0x00cb_3da0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(0x11)]),
                Region(1, 0x1c),
                Set8(Member(1, 0), Bits(1)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00cb_3da0, &[Sample(7)]),
                Answer(0x00df_25d0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_3_paths() {
    Diff::new(entry!(0x00df_b0b0, allocator_tables::get_offset_3(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1054),
                    Set32(Member(0, 0x10), Bits(3)),
                    Set32(Member(0, 0xfb0), Bits(0x7f00_0001)),
                    Set32(Member(0, 0x1000), Bits(0xff80_0005)),
                    Set32(Member(0, 0x1050), Bits(0xff80_0200)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xfb4),
                    Set32(Member(0, 0x10), Bits(0x8000_0001)),
                    Set32(Member(0, 0xfb0), Bits(0x7f00_0001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1004),
                    Set32(Member(0, 0x10), Bits(2)),
                    Set32(Member(0, 0xfb0), Bits(0x1200_0001)),
                    Set32(Member(0, 0x1000), Bits(0x9300_0801)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_offset_only_stream_writer_seek_paths() {
    Diff::new(
        entry!(0x00e0_2e90, allocator_tables::hk_offset_only_stream_writer_seek(Ptr, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0020_8001), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Bits(0x0020_0000)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Bits(0xa020_0000)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x8002)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_memory_stream_reader_seek_paths() {
    Diff::new(
        entry!(0x00e0_5a10, allocator_tables::hk_memory_stream_reader_seek(Ptr, i32, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0002), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0002), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0xa038_0ede), Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0xc), Bits(0x5fc7_f121)),
                Set32(Member(0, 0x10), Bits(0xa038_0edd)),
            ],
            &[
                Arguments(&[At(0), Bits(0xa038_0ede), Bits(0x0008_0002)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x5fc7_f121)),
            ],
            &[
                Arguments(&[At(0), Bits(0xa178_8ede), Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0xc), Bits(0xdd86_f121)),
                Set32(Member(0, 0x10), Bits(0x2078_0edd)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0978_8ede), Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0xc), Bits(0x1d86_f121)),
                Set32(Member(0, 0x10), Bits(0x3078_0edd)),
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
        0x00e0_6b50,
        allocator_tables::hkpmoppdefaultassembler_initialize_offset(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(2, 0x38),
                Region(3, 0x3c),
                Region(1, 0x28),
                Set32(Member(2, 0x34), Zero),
                Set32(Member(1, 0x24), Bits(0x8000_0005)),
                Set32(Member(3, 0x38), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(2, 0x3c),
                Region(3, 0x3c),
                Region(1, 0x28),
                Set32(Member(2, 0x34), Bits(0x7c42_9d9d)),
                Set32(Member(1, 0x24), Bits(0x80a2_49fa)),
                Set32(Member(3, 0x38), Bits(0x1c44_0843)),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(2, 0x3c),
                Region(3, 0x3c),
                Region(1, 0x28),
                Set32(Member(2, 0x34), Bits(0x7c52_9d9d)),
                Set32(Member(1, 0x24), Bits(0x20a2_41fb)),
                Set32(Member(3, 0x38), Bits(2)),
                Set32(Member(2, 0x38), Zero),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(2, 0x38),
                Region(3, 0x3c),
                Region(1, 0x28),
                Set32(Member(2, 0x34), Bits(0xe01f_ff9d)),
                Set32(Member(1, 0x24), Bits(0xe020_007b)),
                Set32(Member(3, 0x38), Bits(2)),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(2, 0x3c),
                Region(3, 0x3c),
                Region(1, 0x28),
                Set32(Member(2, 0x34), Bits(0xe01f_ff9d)),
                Set32(Member(1, 0x24), Bits(0x6020_007b)),
                Set32(Member(3, 0x38), Bits(2)),
                Set32(Member(2, 0x38), Bits(0x1000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultassembler_invoke_offset_paths() {
    Diff::new(entry!(
        0x00e0_6db0,
        allocator_tables::hkpmoppdefaultassembler_invoke_offset(Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Zero, At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Set32(Member(1, 0), Zero),
                Set32(Member(3, 0x44), Bits(1)),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(3, 0x44), Bits(1)),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Set32(Member(1, 0), Zero),
                Set32(Member(3, 0x44), Zero),
                Set32(Member(3, 0x40), Zero),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Set32(Member(1, 0), Zero),
                Set32(Member(3, 0x44), Zero),
                Set32(Member(3, 0x40), Bits(1)),
                Answer(0x00e0_6bc0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Region(2, 0x48),
                Set32(Member(1, 0), Bits(0x4000_0000)),
                Set32(Member(3, 0x44), Zero),
                Set32(Member(3, 0x40), Zero),
                Set32(Member(2, 0x44), Bits(1)),
                Answer(0x00e0_6bc0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(3, 0x48),
                Region(2, 0x48),
                Set32(Member(1, 0), Bits(0x4000_0000)),
                Set32(Member(3, 0x44), Zero),
                Set32(Member(2, 0x44), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_default_assembler_assemble_jump_chunk_command_paths() {
    Diff::new(entry!(0x00e0_8470, allocator_tables::hkp_mopp_default_assembler_assemble_jump_chunk_command(Ptr, Ptr) -> i32)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x14), Region(2,0x20), Region(1,0x60), Region(8,0x14), Region(13,0x18), Set32(Member(0,0x10),At(2)), Set32(Member(2,0x18),Bits(2)), Set32(Member(2,0x1c),Bits(2)), Set32(Member(2,0x14),At(13)), Answer(0x00e0_6c20, &[Sample(5)]), Answer(0x00c8_5750, &[At(8)]), Answer(0x00c9_0940, &[Sample(12)]), Answer(0x00e0_6480, &[Sample(16)])], &[Arguments(&[At(0), At(1)]), Region(0,0x14), Region(2,0x20), Region(1,0x60), Region(13,0x18), Set32(Member(0,0x10),At(2)), Set32(Member(2,0x18),Bits(2)), Set32(Member(2,0x1c),Bits(0x2000_0002)), Set32(Member(2,0x14),At(13)), Answer(0x00e0_6c20, &[Sample(5)]), Answer(0x00c8_5750, &[Bits(0x3438_0000)]), Answer(0x00e0_6480, &[Sample(16)])]], false).run().assert_same();
}

#[test]
fn print_single_node_values_paths() {
    Diff::new(entry!(
        0x00e0_bfe0,
        allocator_tables::print_single_node_values(u32, f32, Ptr)
    ))
    .goes_by_address(&[0x00cc_0410])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, At(2)]),
                Region(2, 0x50),
                Set16(Member(2, 0x20), Zero),
                Set16(Member(2, 0x22), Zero),
                Set16(Member(2, 0x24), Zero),
                Set16(Member(2, 0x26), Zero),
                Set16(Member(2, 0x28), Zero),
                Set16(Member(2, 0x2a), Zero),
                Set16(Member(2, 0x2c), Zero),
                Set16(Member(2, 0x2e), Bits(1)),
                Answer(0x00cb_0f60, &[Sample(16)]),
                Answer(0x00cc_0410, &[Sample(17), Sample(32), Sample(33)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x407e_0618), At(2)]),
                Region(2, 0x50),
                Set16(Member(2, 0x20), Bits(8)),
                Set16(Member(2, 0x22), Bits(0xe420)),
                Set16(Member(2, 0x24), Bits(0xa422)),
                Set16(Member(2, 0x26), Bits(0xe081)),
                Set16(Member(2, 0x28), Bits(0xe441)),
                Set16(Member(2, 0x2a), Bits(0x6442)),
                Set16(Member(2, 0x2c), Bits(0x6042)),
                Set16(Member(2, 0x2e), Zero),
                Set32(Global(0x0101_7a40), Sample(13)),
                Set32(Global(0x0101_7a44), Sample(14)),
                Answer(0x00cb_0f60, &[Sample(15)]),
                Answer(
                    0x00cc_0410,
                    &[
                        Sample(17),
                        Sample(19),
                        Sample(20),
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                        Sample(33),
                    ],
                ),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkmonitorstreamanalyzer_node_paths() {
    Diff::new(
        entry!(0x00e0_d000, allocator_tables::hkmonitorstreamanalyzer_node(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x58),
                Region(11, 0x14),
                Region(1, 0x3c),
                Region(16, 0x14),
                Set32(Member(1, 0x38), Zero),
                Set32(Member(1, 0x34), Bits(4)),
                Set32(Member(1, 0x30), At(16)),
                Answer(0x00c8_5750, &[At(11)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x58),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x58),
                Region(11, 0x14),
                Region(1, 0x3c),
                Region(16, 0x14),
                Set32(Member(1, 0x38), Bits(4)),
                Set32(Member(1, 0x34), Bits(4)),
                Set32(Member(1, 0x30), At(16)),
                Answer(0x00c8_5750, &[At(11)]),
                Answer(0x00c9_0940, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_is_closed_manifold_paths() {
    Diff::new(entry!(0x00e1_2920, allocator_tables::mesh_is_closed_manifold(Ptr) -> bool))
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
                    Region(5, 0x20),
                    Set32(Member(0, 0x2c), At(1)),
                    Set32(Member(1, 0x14), Bits(4)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(1, 0x1c), Bits(4)),
                    Set32(Member(1, 0), At(5)),
                    Set32(Member(5, 0x14), Bits(4)),
                    Set32(Member(5, 0x18), Bits(4)),
                    Set32(Member(5, 0x1c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00e2_baa0,
        allocator_tables::initialize_offset_2(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x58),
                Region(1, 0x34),
                Set8(Member(1, 0x20), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x58),
                Region(1, 0x34),
                Set8(Member(1, 0x20), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x58),
                Region(1, 0x34),
                Set8(Member(1, 0x20), Bits(0x80)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_sample_individual_transform_tracks_paths() {
    Diff::new(entry!(
        0x00e2_fbc0,
        allocator_tables::hka_wavelet_compressed_animation_sample_individual_transform_tracks(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(2), At(4)]),
                Region(4, 0x60),
                Set32(Global(0x010c_71b0), Sample(9)),
                Set32(Global(0x010c_71b4), Sample(11)),
                Set32(Global(0x010c_71b8), Sample(13)),
                Set32(Global(0x010c_71bc), Sample(15)),
                Set32(Global(0x0101_2068), Sample(17)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_case_paths() {
    Diff::new(entry!(
        0x00e3_1510,
        allocator_tables::initialize_case(u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(2), At(1)]),
                Region(1, 4),
                Region(2, 4),
                Set32(Member(1, 0), At(2)),
            ],
            &[
                Arguments(&[Bits(4), At(1)]),
                Region(1, 4),
                Region(2, 4),
                Set32(Member(1, 0), At(2)),
            ],
            &[
                Arguments(&[Bits(0x8000_0004), At(1)]),
                Region(1, 4),
                Set32(Member(1, 0), Bits(0x3432_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_mask_paths() {
    Diff::new(entry!(0x00e3_1570, allocator_tables::update_mask(u8, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Bits(0x80), At(1)]),
                    Region(1, 4),
                    Region(3, 4),
                    Prefix(3, 2),
                    Set32(Member(1, 0), At(3)),
                    Answer(0x00e3_1510, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_array_update_in_order_paths() {
    Diff::new(entry!(
        0x00e3_17c0,
        allocator_tables::hk_array_update_in_order(u8, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0x14),
                Region(4, 0x11),
                Set32(Member(1, 8), Bits(0x3434_0000)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(1, 0), Bits(0x10)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(4, 0x11),
                Set32(Member(1, 8), Bits(0x1434_0000)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(1, 0), Bits(0x10)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkasplinecompressedanimation_update_knot_search_paths() {
    Diff::new(entry!(0x00e3_2f10, allocator_tables::hkasplinecompressedanimation_update_knot_search(u32, u32, u32, u32, f32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Zero]), Region(0,4), Region(6,4), Region(1,4), Region(2,4), Set32(Member(0,0),At(6)), Set8(Member(6,2),Zero), Answer(0x00e3_2d90, &[Zero])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), At(5)]), Region(0,4), Region(6,0x16), Region(5,8), Region(1,4), Region(2,4), Set32(Member(0,0),At(6)), Set8(Member(6,2),Bits(1)), Answer(0x00e3_2d90, &[Bits(0x11)])]], true).run().assert_same();
}

#[test]
fn hkp_rotational_constraint_data_is_valid_paths() {
    Diff::new(
        entry!(0x00e3_b550, allocator_tables::hkp_rotational_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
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
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_vertex_buffer_copy_paths() {
    Diff::new(entry!(
        0x00e3_e670,
        allocator_tables::hkx_vertex_buffer_copy(Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), Bits(1)]),
                Region(1, 0x48),
                Set32(Member(1, 0x44), Zero),
                Answer(0x00e3_dee0, &[Zero]),
                Answer(0x00e3_e3a0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Zero, At(1), Zero]),
                Region(1, 0x48),
                Set32(Member(1, 0x44), Zero),
                Answer(0x00e3_dee0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 0x48),
                Region(0, 0x5c),
                Set32(Member(1, 0x44), Zero),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x58), Bits(1)),
                Set32(Member(0, 0x54), Bits(1)),
                Set32(Member(0, 0x50), Bits(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x48), Bits(1)),
                Answer(0x00e3_dee0, &[Bits(0x80)]),
                Answer(
                    0x00cb_1260,
                    &[Sample(10), Sample(14), Sample(18), Sample(22), Sample(26)],
                ),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 0x48),
                Region(0, 0x5c),
                Set32(Member(1, 0x44), Bits(0x4000_0000)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x58), Bits(1)),
                Set32(Member(0, 0x54), Bits(1)),
                Set32(Member(0, 0x50), Bits(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x48), Bits(1)),
                Answer(0x00e3_dee0, &[Bits(0x80)]),
                Answer(
                    0x00cb_1260,
                    &[Sample(10), Sample(14), Sample(18), Sample(22), Sample(26)],
                ),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 0x48),
                Region(0, 0x5c),
                Set32(Member(1, 0x44), Bits(0x4000_0000)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x58), Bits(1)),
                Set32(Member(0, 0x54), Bits(1)),
                Set32(Member(0, 0x50), Bits(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00e3_dee0, &[Bits(0x80)]),
                Answer(
                    0x00cb_1260,
                    &[Sample(10), Sample(14), Sample(18), Sample(22)],
                ),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Zero]),
                Region(1, 0x48),
                Set32(Member(1, 0x44), Bits(2)),
                Answer(0x00e3_dee0, &[Zero]),
                Answer(0x00e3_e030, &[Sample(27), Sample(28)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_current_ratio_paths() {
    Diff::new(entry!(0x00e4_3c30, allocator_tables::get_current_ratio(Ptr, u32, Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 0xe),
                    Region(0, 0x1c),
                    Set8(Member(2, 0xd), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 0xf),
                    Region(0, 0x20),
                    Region(6, 0x14),
                    Set8(Member(2, 0xd), Zero),
                    Set8(Member(2, 0xe), Bits(4)),
                    Set32(Member(0, 0x1c), At(6)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_current_gear_paths() {
    Diff::new(entry!(
        0x00e4_3ea0,
        allocator_tables::update_current_gear(Ptr, f32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2), At(3)]),
                Region(3, 0x14),
                Set8(Member(3, 0xf), Bits(1)),
                Set32(Member(3, 0x10), Zero),
                Set8(Member(3, 0xd), Bits(0x40)),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Bits(0x40)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(0, 0x10),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Zero),
                Set32(Member(3, 0), Bits(0x4000)),
                Set32(Member(0, 8), Bits(0xff80_4001)),
                Set32(Member(0, 0xc), Bits(0xff82_0001)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(0, 0x18),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Zero),
                Set32(Member(3, 0), Bits(0x4000)),
                Set32(Member(0, 8), Bits(0x6f80_4001)),
                Set8(Member(3, 0xe), Bits(1)),
                Set32(Member(0, 0xc), Bits(0xff82_0001)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(0, 0x10),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Zero),
                Set32(Member(3, 0), Bits(0x4000)),
                Set32(Member(0, 8), Bits(0x6f80_4001)),
                Set8(Member(3, 0xe), Bits(0x82)),
                Set32(Member(0, 0xc), Bits(0xff82_0001)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(0, 0x24),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Zero),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 8), Bits(0x6f80_0001)),
                Set8(Member(3, 0xe), Bits(0x82)),
                Set32(Member(0, 0xc), Bits(0x8f80_0008)),
                Set32(Member(0, 0x20), Bits(0x7fff_ff87)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(0, 0x24),
                Set8(Member(3, 0xf), Zero),
                Set8(Member(3, 0xd), Zero),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 8), Bits(0x6f80_0001)),
                Set8(Member(3, 0xe), Bits(0x82)),
                Set32(Member(0, 0xc), Bits(0x8f80_0008)),
                Set32(Member(0, 0x20), Bits(0xbfff_ff87)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_invoke_offset_paths() {
    Diff::new(entry!(
        0x00e4_4de0,
        allocator_tables::hkpprojectilegun_invoke_offset(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0x8000_0009)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x34),
                Region(3, 8),
                Set32(Member(0, 0x30), Bits(2)),
                Set32(Member(0, 0x2c), At(3)),
                Answer(0x00e4_4d20, &[Sample(5), Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_clear_offset_paths() {
    Diff::new(entry!(
        0x00e4_4e10,
        allocator_tables::hkpprojectilegun_clear_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(2, 8),
                Region(3, 0xd),
                Region(5, 0xd),
                Set32(Member(0, 0x30), Bits(2)),
                Set32(Member(0, 0x2c), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_projectile_gun_clear_projectiles_paths() {
    Diff::new(entry!(
        0x00e4_4eb0,
        allocator_tables::hkp_projectile_gun_clear_projectiles(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(2, 8),
                Set32(Member(0, 0x30), Bits(2)),
                Set32(Member(0, 0x2c), At(2)),
                Answer(0x00e4_4c70, &[Sample(4), Sample(7)]),
                Answer(0x00c9_05b0, &[Sample(5), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn take_object_paths() {
    Diff::new(entry!(0x00e4_6000, allocator_tables::take_object(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x2c),
                    Region(3, 0x14),
                    Region(8, 0x14),
                    Region(1, 0x1b0),
                    Set32(Member(0, 0x28), Bits(4)),
                    Set32(Member(0, 0x24), Bits(4)),
                    Set32(Member(0, 0x20), At(8)),
                    Set32(Global(0x0101_7a40), Sample(11)),
                    Set32(Global(0x0101_7a44), Sample(12)),
                    Answer(0x00c9_0510, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c9_0940, &[Sample(7)]),
                    Answer(0x00ca_88e0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x2c),
                    Region(8, 0x14),
                    Region(1, 0x1b0),
                    Set32(Member(0, 0x28), Bits(4)),
                    Set32(Member(0, 0x24), Bits(0x8000_0004)),
                    Set32(Member(0, 0x20), At(8)),
                    Set32(Global(0x0101_7a40), Sample(11)),
                    Set32(Global(0x0101_7a44), Sample(12)),
                    Answer(0x00c9_0510, &[Sample(2)]),
                    Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
                    Answer(0x00ca_88e0, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_mesh_primitive_util_calculate_num_indices_paths() {
    Diff::new(
        entry!(0x00e6_0cb0, allocator_tables::hk_mesh_primitive_util_calculate_num_indices(u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Sample(1)])],
            &[Arguments(&[Bits(2), Sample(1)])],
            &[Arguments(&[Bits(3), Sample(1)])],
            &[Arguments(&[Bits(4), Sample(1)])],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_array_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x00d7_9f90,
        allocator_tables::hk_array_invoke_frame_bytes(Ptr, Ptr, Ptr, Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(6, 4),
                Set32(Global(0x0106_c288), Sample(9)),
                Answer(0x00d7_9ab0, &[Sample(5)]),
                Answer(0x00d7_6cf0, &[At(6)]),
                Answer(0x00d7_4d90, &[Sample(7)]),
                Answer(0x00d7_8720, &[Sample(8)]),
                Answer(0x00d7_9580, &[Sample(10)]),
                Slot(6, 0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Set32(Global(0x0106_c288), Sample(9)),
                Answer(0x00d7_9ab0, &[Sample(5)]),
                Answer(0x00d7_6cf0, &[Zero]),
                Answer(0x00d7_4d90, &[Sample(7)]),
                Answer(0x00d7_8720, &[Sample(8)]),
                Answer(0x00d7_9580, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_convex_hull_impl_destruct_paths() {
    Diff::new(entry!(
        0x00d7_ce20,
        allocator_tables::hkgp_convex_hull_impl_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(2, 0x14),
            Region(0, 0x6c),
            Region(3, 4),
            Region(8, 0x14),
            Region(14, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(0, 0x68), Zero),
            Set32(Member(8, 0x10), Zero),
            Set32(Member(0, 0x5c), Bits(0x8000_0000)),
            Set32(Member(14, 0x10), Zero),
            Set32(Member(0, 0x50), Bits(0x8000_0000)),
            Answer(0x00d7_ac40, &[Sample(1)]),
            Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
            Slot(3, 0x10, &[Sample(7)]),
            Answer(0x00d7_c250, &[Sample(21)]),
            Answer(0x00d7_c8d0, &[Sample(22)]),
            Answer(0x00d7_c200, &[Sample(23)]),
            Answer(0x00d7_c850, &[Sample(24)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_point_to_path_constraint_cinfo_create_data_paths() {
    Diff::new(
        entry!(0x00d8_6470, allocator_tables::hk_point_to_path_constraint_cinfo_create_data(Ptr) -> u32),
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
                Answer(0x00de_e750, &[Sample(7)]),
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
fn hkp_simple_contact_constraint_atom_util_allocate_atom_paths() {
    Diff::new(entry!(0x00d9_2510, allocator_tables::hkp_simple_contact_constraint_atom_util_allocate_atom(u32, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(7,0x30), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Answer(0x00d9_2440, &[Sample(6)]), Slot(5,4, &[At(7)])]], false).run().assert_same();
}

#[test]
fn hkp_agent_sector_header_allocate_paths() {
    Diff::new(
        entry!(0x00d9_6530, allocator_tables::hkp_agent_sector_header_allocate(i32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Bits(2), Sample(1)]),
                Region(2, 0x14),
                Region(3, 4),
                Region(4, 0x14),
                Region(8, 0x14),
                Region(9, 4),
                Region(10, 0x1c),
                Region(15, 0x14),
                Region(16, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(15, 0x10), At(16)),
                Answer(0x00c8_5750, &[At(2), At(8), At(15)]),
                Slot(3, 4, &[At(4)]),
                Slot(9, 4, &[At(10)]),
                Slot(16, 4, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x8000_0002), Sample(1)]),
                Region(2, 0x14),
                Region(3, 4),
                Region(4, 0xc),
                Set32(Member(2, 0x10), At(3)),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 4, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_2_paths() {
    Diff::new(entry!(0x00d9_a260, allocator_tables::destruct_2(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Region(4, 0x14),
                    Region(5, 4),
                    Prefix(0, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(6)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4), Prefix(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_default_toi_resource_mgr_begin_toi_and_setup_resources_paths() {
    Diff::new(entry!(0x00d9_fbb0, allocator_tables::hkp_default_toi_resource_mgr_begin_toi_and_setup_resources(Ptr, u32, u32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Zero, Sample(1), Sample(2), Zero]), Region(4,4), Set8(Member(4,0),Zero), Answer(0x00d9_fb40, &[At(4)])], &[Arguments(&[At(0), Sample(1), Sample(2), At(3)]), Region(4,4), Region(0,0x10), Region(3,0x20), Region(9,0x1c), Region(10,4), Set8(Member(4,0),Bits(1)), Set32(Member(9,0x18),At(10)), Answer(0x00d9_fb40, &[At(4)]), Answer(0x00c8_5750, &[At(9)]), Slot(10,0xc, &[Sample(11)])]], false).run().assert_same();
}

#[test]
fn hk_bsd_socket_listen_paths() {
    Diff::new(entry!(0x00da_30d0, allocator_tables::hk_bsd_socket_listen(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00da_2de0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Answer(0x00da_2de0, &[Zero]),
                    Answer(0x00ee_6d74, &[Sample(3)]),
                    Answer(0x00ee_6d9e, &[Sample(5)]),
                    Answer(0x00ee_6d98, &[Bits(u32::MAX)]),
                    Slot(0, 0x10, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(16, 4),
                    Set32(Global(0x0126_8360), At(16)),
                    Answer(0x00da_2de0, &[Zero]),
                    Answer(0x00ee_6d74, &[Sample(3)]),
                    Answer(0x00ee_6d9e, &[Sample(5)]),
                    Answer(0x00ee_6d98, &[Bits(0x7fff_ffff)]),
                    Answer(0x00ee_6d92, &[Zero]),
                    Answer(0x00cb_bd80, &[Sample(8)]),
                    Answer(0x00ee_6d8c, &[Sample(9)]),
                    Answer(0x00d6_1c10, &[Sample(10)]),
                    Answer(0x00cb_1600, &[Sample(11)]),
                    Answer(0x00cc_01c0, &[Sample(12), Sample(14)]),
                    Answer(0x00cc_05f0, &[Sample(13)]),
                    Answer(0x00cc_0280, &[Sample(15)]),
                    Slot(16, 0xc, &[Sample(17)]),
                    Answer(0x00cc_00e0, &[Sample(18)]),
                    Answer(0x00cb_bd40, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Answer(0x00da_2de0, &[Zero]),
                    Answer(0x00ee_6d74, &[Sample(3)]),
                    Answer(0x00ee_6d9e, &[Sample(5)]),
                    Answer(0x00ee_6d98, &[Bits(0x7fff_ffff)]),
                    Answer(0x00ee_6d92, &[Bits(u32::MAX)]),
                    Slot(0, 0x10, &[Sample(20)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writer_listener_cache_call_listener_and_cache_paths() {
    Diff::new(entry!(0x00db_edd0, allocator_tables::writer_listener_cache_call_listener_and_cache(Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set32(Member(0,0),Bits(1)), Answer(0x00db_a980, &[Bits(1)]), Answer(0x00db_a780, &[Sample(29)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Set32(Member(0,0),Zero), Answer(0x00db_a780, &[Sample(29)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Region(3,4), Set32(Member(0,0),At(3)), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(u32::MAX)]), Slot(3,0xc, &[Sample(11)]), Answer(0x00db_af90, &[Zero]), Answer(0x00db_a7f0, &[Sample(28)]), Answer(0x00db_a780, &[Sample(29)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x14), Region(7,0x14), Region(8,4), Set32(Member(0,0),Bits(0x3433_0000)), Set32(Member(0,0x10),At(7)), Set32(Member(7,0x10),At(8)), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(0xc000_0004)]), Answer(0x00db_a760, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x1c), Region(3,4), Region(14,0x14), Region(17,0x14), Region(18,4), Region(21,0x10), Region(7,0x24), Set32(Member(0,0),At(3)), Set32(Member(0,0x10),At(7)), Set32(Member(0,0x14),Bits(8)), Set32(Member(17,0x10),At(18)), Set32(Member(0,0x18),Zero), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(u32::MAX)]), Slot(3,0xc, &[Sample(11)]), Answer(0x00db_af90, &[Bits(2)]), Answer(0x00c8_5750, &[At(14), At(17), At(21)]), Answer(0x00db_e810, &[Sample(16)]), Slot(18,4, &[Bits(2)]), Answer(0x00db_a780, &[Sample(20), Sample(26)]), Answer(0x00db_a7f0, &[Sample(27)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x1c), Region(3,4), Region(14,0x14), Region(17,0x14), Region(18,4), Region(21,0x10), Region(7,0x24), Set32(Member(0,0),At(3)), Set32(Member(0,0x10),At(7)), Set32(Member(0,0x14),Bits(8)), Set32(Member(17,0x10),At(18)), Set32(Member(0,0x18),Zero), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(u32::MAX)]), Slot(3,0xc, &[Sample(11)]), Answer(0x00db_af90, &[Bits(2)]), Answer(0x00c8_5750, &[At(14), At(17), At(21)]), Answer(0x00db_e810, &[Sample(16)]), Slot(18,4, &[Zero]), Answer(0x00db_a780, &[Sample(26)]), Answer(0x00db_a7f0, &[Sample(27)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x1c), Region(3,4), Region(14,0x14), Region(17,0x14), Region(18,4), Region(21,0x10), Region(7,0x24), Set32(Member(0,0),At(3)), Set32(Member(0,0x10),At(7)), Set32(Member(0,0x14),Bits(8)), Set32(Member(17,0x10),At(18)), Set32(Member(0,0x18),Bits(8)), Answer(0x00db_a980, &[Zero]), Answer(0x00db_a810, &[Sample(5)]), Answer(0x00db_e8c0, &[Bits(u32::MAX)]), Slot(3,0xc, &[Sample(11)]), Answer(0x00db_af90, &[Bits(2)]), Answer(0x00c8_5750, &[At(14), At(17), At(21)]), Answer(0x00db_e810, &[Sample(16)]), Slot(18,4, &[Zero]), Answer(0x00c9_0940, &[Sample(24)]), Answer(0x00db_a780, &[Sample(26)]), Answer(0x00db_a7f0, &[Sample(27)])]], false).run().assert_same();
}

#[test]
fn cloner_copy_value_paths() {
    Diff::new(entry!(
        0x00dc_4210,
        allocator_tables::cloner_copy_value(Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0xc),
                Region(9, 4),
                Set32(Member(3, 8), Bits(0x10)),
                Answer(0x00db_a890, &[Sample(6)]),
                Answer(0x00db_afb0, &[Sample(7)]),
                Answer(0x00db_a850, &[Sample(8)]),
                Answer(0x00db_a6c0, &[At(9)]),
                Slot(9, 0x14, &[Sample(10)]),
                Answer(0x00db_ab50, &[Sample(11)]),
                Answer(0x00db_a660, &[Sample(12)]),
                Answer(0x00db_ac00, &[Sample(16), Sample(18)]),
                Answer(0x00db_abe0, &[Sample(17)]),
                Answer(0x00dc_3d40, &[Sample(19)]),
                Answer(0x00db_ab70, &[Sample(20), Sample(21)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0xc),
                Set32(Member(3, 8), Zero),
                Answer(0x00db_a870, &[Sample(22)]),
                Answer(0x00db_a890, &[Sample(23)]),
                Answer(0x00dc_5ab0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
                Region(3, 0x14),
                Region(9, 4),
                Set32(Member(3, 8), Bits(0x20)),
                Answer(0x00db_a890, &[Sample(6)]),
                Answer(0x00db_afb0, &[Sample(7)]),
                Answer(0x00db_a850, &[Sample(8)]),
                Answer(0x00db_a6c0, &[At(9)]),
                Slot(9, 0x14, &[Sample(10)]),
                Answer(0x00db_ab50, &[Sample(11)]),
                Answer(0x00db_a660, &[Sample(12)]),
                Answer(0x00db_abe0, &[Sample(14)]),
                Answer(0x00dc_3d40, &[Sample(15)]),
                Answer(0x00db_ab70, &[Sample(20), Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn cloner_copy_object_paths() {
    Diff::new(entry!(0x00dc_5970, allocator_tables::cloner_copy_object(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x00db_a980, &[Bits(1)]),
                    Answer(0x00db_a760, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(5, 8),
                    Region(0, 4),
                    Region(8, 4),
                    Set32(Member(0, 0), At(8)),
                    Answer(0x00db_a980, &[Zero]),
                    Answer(0x00db_a810, &[At(5)]),
                    Answer(0x00dc_3b90, &[Zero]),
                    Slot(8, 0x28, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(5, 8),
                    Region(0, 4),
                    Region(8, 4),
                    Region(18, 8),
                    Region(21, 8),
                    Region(24, 0x14),
                    Set32(Member(0, 0), At(8)),
                    Answer(0x00db_a980, &[Zero]),
                    Answer(0x00db_a810, &[At(5), At(18), At(21)]),
                    Answer(0x00dc_3b90, &[Bits(0x8000_0000)]),
                    Answer(0x00db_a850, &[Sample(11)]),
                    Answer(0x00db_a680, &[Sample(12)]),
                    Answer(0x00dc_5440, &[Sample(13)]),
                    Answer(0x00db_a650, &[Sample(14)]),
                    Answer(0x00db_a660, &[Sample(15), Sample(30)]),
                    Slot(8, 0x10, &[Sample(16)]),
                    Answer(0x00db_a760, &[Sample(17)]),
                    Answer(0x00c8_5750, &[At(24)]),
                    Answer(0x00dc_3740, &[Sample(26)]),
                    Answer(0x00dc_58a0, &[Sample(27)]),
                    Answer(0x00db_a780, &[Sample(28)]),
                    Answer(0x00db_a7f0, &[Sample(29)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_data_array_impl_set_paths() {
    Diff::new(entry!(
        0x00dc_af70,
        allocator_tables::hk_data_array_impl_set(u32, i32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(5, 4),
                Slot(0, 4, &[Bits(0x20)]),
                Answer(0x00db_afb0, &[At(5)]),
                Slot(0, 0x5c, &[Sample(7)]),
                Answer(0x00db_ab70, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Slot(0, 4, &[Zero, Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Slot(0, 4, &[Zero, Bits(2)]),
                Answer(0x00db_a990, &[Sample(10)]),
                Slot(0, 0x44, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Slot(0, 4, &[Zero, Bits(3)]),
                Answer(0x00db_aa00, &[Sample(12)]),
                Slot(0, 0x34, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Slot(0, 4, &[Zero, Bits(7), Sample(14)]),
                Answer(0x00db_a9a0, &[Sample(15)]),
                Slot(0, 0x24, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(17, 4),
                Slot(0, 4, &[Zero, Bits(8)]),
                Answer(0x00db_a9d0, &[At(17)]),
                Slot(0, 0x54, &[Sample(19)]),
                Answer(0x00db_a7f0, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Slot(0, 4, &[Zero, Bits(0xa)]),
                Answer(0x00db_a9c0, &[Sample(21)]),
                Slot(0, 0x2c, &[Sample(22)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_large_block_allocator_resize_single_block_server_page_paths() {
    Diff::new(entry!(0x00dd_8400, allocator_tables::hk_large_block_allocator_resize_single_block_server_page(Ptr, Ptr, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2)]), Region(0,0xac), Region(3,0x10), Region(4,4), Region(6,4), Region(1,4), Set32(Member(0,0xa8),At(3)), Set32(Member(0,0x98),At(4)), Set32(Member(3,0xc),Bits(0x343f_fffd)), Set8(Member(6,0),Zero), Slot(4,0x14, &[At(6)])], &[Arguments(&[At(0), At(1), Sample(2)]), Region(0,0xac), Region(3,0x18), Region(4,4), Region(6,4), Region(10,0x28), Region(1,4), Set32(Member(0,0xa8),At(3)), Set32(Member(0,0x98),At(4)), Set32(Member(3,0xc),Bits(0x342f_ffed)), Set8(Member(6,0),Bits(0x80)), Set32(Member(0,0x14),Bits(0x10)), Set32(Member(0,0x10),At(10)), Slot(4,0x14, &[At(6)])]], false).run().assert_same();
}

#[test]
fn hk_large_block_allocator_critical_free_paths() {
    Diff::new(entry!(
        0x00dd_8750,
        allocator_tables::hk_large_block_allocator_critical_free(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 0x9c),
                Region(4, 4),
                Prefix(1, 0x10),
                Set32(Before(1, 0x10), Zero),
                Set32(Member(0, 0x98), At(4)),
                Slot(4, 0x28, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 4),
                Prefix(1, 0x10),
                Set32(Before(1, 0x10), Bits(1)),
                Slot(0, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2)]),
                Region(1, 4),
                Prefix(1, 0x10),
                Set32(Before(1, 0x10), Bits(0x8000_0001)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_2_paths() {
    Diff::new(
        entry!(0x00dd_c8e0, allocator_tables::get_step_2(Ptr, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 4),
            Prefix(0, 8),
            Set32(Before(0, 8), At(6)),
            Set32(Global(0x0126_9cdc), Sample(7)),
            Slot(6, 4, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_3_paths() {
    Diff::new(
        entry!(0x00dd_c900, allocator_tables::get_step_3(Ptr, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 4),
            Prefix(0, 8),
            Set32(Before(0, 8), At(6)),
            Set32(Global(0x0126_9cdc), Sample(7)),
            Slot(6, 8, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_4_paths() {
    Diff::new(
        entry!(0x00dd_c920, allocator_tables::get_step_4(Ptr, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 4),
            Prefix(0, 8),
            Set32(Before(0, 8), At(6)),
            Set32(Global(0x0126_9cdc), Sample(7)),
            Slot(6, 0x3c, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_5_paths() {
    Diff::new(entry!(0x00dd_c940, allocator_tables::get_step_5(Ptr, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 4),
                Region(5, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(5)),
                Set32(Global(0x0126_9cdc), Sample(6)),
                Slot(5, 0x38, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_6_paths() {
    Diff::new(entry!(0x00dd_c960, allocator_tables::get_step_6(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(4, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(4)),
                Set32(Global(0x0126_9cdc), Sample(5)),
                Slot(4, 0xc, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_7_paths() {
    Diff::new(entry!(0x00dd_c980, allocator_tables::get_step_7(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(4, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(4)),
                Set32(Global(0x0126_9cdc), Sample(5)),
                Slot(4, 0x10, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_8_paths() {
    Diff::new(entry!(0x00dd_c9a0, allocator_tables::get_step_8(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Region(4, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(4)),
                Set32(Global(0x0126_9cdc), Sample(5)),
                Slot(4, 0x14, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_9_paths() {
    Diff::new(entry!(0x00dd_ca10, allocator_tables::get_step_9(Ptr, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 4),
                Region(5, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(5)),
                Set32(Global(0x0126_9cdc), Sample(6)),
                Slot(5, 0x20, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_10_paths() {
    Diff::new(
        entry!(0x00dd_ca30, allocator_tables::get_step_10(Ptr, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 4),
            Prefix(0, 8),
            Set32(Before(0, 8), At(6)),
            Set32(Global(0x0126_9cdc), Sample(7)),
            Slot(6, 0x24, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_11_paths() {
    Diff::new(entry!(0x00dd_ca50, allocator_tables::get_step_11(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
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
                Region(0, 4),
                Region(7, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(7)),
                Set32(Global(0x0126_9cdc), Sample(8)),
                Slot(7, 0x28, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_12_paths() {
    Diff::new(entry!(0x00dd_ca70, allocator_tables::get_step_12(Ptr, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 4),
                Region(5, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(5)),
                Set32(Global(0x0126_9cdc), Sample(6)),
                Slot(5, 0x2c, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_13_paths() {
    Diff::new(
        entry!(0x00dd_ca90, allocator_tables::get_step_13(Ptr, u32, u32, u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 4),
            Prefix(0, 8),
            Set32(Before(0, 8), At(6)),
            Set32(Global(0x0126_9cdc), Sample(7)),
            Slot(6, 0x30, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn set_step_paths() {
    Diff::new(entry!(0x00de_2a00, allocator_tables::set_step(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 0x74),
                    Region(3, 4),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0x70), Bits(1)),
                    Set32(Member(1, 0x6c), At(3)),
                    SlotAt(Member(0, 0x18), 128, 4, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpconvexradiusbuilder_update_display_convex_constructor_paths() {
    Diff::new(entry!(0x00de_4340, allocator_tables::hkpconvexradiusbuilder_update_display_convex_constructor(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x10), Region(3,0x14), Region(4,4), Region(5,0x18), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(22,0x14), Set32(Member(0,0xc),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Zero), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), Zero]), Slot(4,4, &[At(5)]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x10), Set32(Member(0,0xc),Bits(0x8000_0000))], &[Arguments(&[At(0), At(1)]), Region(0,0x10), Region(3,0x14), Region(4,4), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(22,0x14), Set32(Member(0,0xc),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Zero), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), Zero]), Slot(4,4, &[Zero]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)])], &[Arguments(&[At(0), At(1)]), Region(0,0x10), Region(3,0x14), Region(4,4), Region(12,0x14), Region(13,4), Region(14,6), Region(1,0xc), Region(17,0x14), Region(22,0x14), Set32(Member(0,0xc),Zero), Set32(Member(3,0x10),At(4)), Set32(Member(12,0x10),At(13)), Set32(Member(1,8),Bits(4)), Set32(Member(1,4),Bits(4)), Set32(Member(1,0),At(22)), Answer(0x00c8_5750, &[At(3), At(12), At(17)]), Slot(4,4, &[Zero]), Slot(13,4, &[At(14)]), Answer(0x00de_1d20, &[Sample(16)]), Answer(0x00c9_0940, &[Sample(21)])]], false).run().assert_same();
}

#[test]
fn hkp_pair_collision_filter_is_collision_enabled_paths() {
    Diff::new(entry!(0x00de_f120, allocator_tables::hkp_pair_collision_filter_is_collision_enabled(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,0x2c), Region(4,0x18), Region(5,4), Region(1,4), Set32(Member(0,0x28),At(4)), Set8(Member(5,0),Bits(1)), SlotAt(Member(4,0x14),128,4, &[At(5)])], &[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,0x2c), Region(1,4), Set32(Member(0,0x28),Zero)], &[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,0x2c), Region(4,0x18), Region(5,4), Region(1,4), Set32(Member(0,0x28),At(4)), Set8(Member(5,0),Zero), SlotAt(Member(4,0x14),128,4, &[At(5)])]], false).run().assert_same();
}

#[test]
fn hka_delta_compressed_animation_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00df_bb80, allocator_tables::hka_delta_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x78), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x74),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)]), Answer(0x00df_b720, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x78), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x74),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x00df_b720, &[Sample(8)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x78), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x74),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Answer(0x00df_b720, &[Sample(8)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn hk_array_destruct_paths() {
    Diff::new(entry!(
        0x00df_cfd0,
        allocator_tables::hk_array_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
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
fn hk_array_release_paths() {
    Diff::new(entry!(0x00df_d380, allocator_tables::hk_array_release(Ptr)))
        .with_paths(
            &[
                &[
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
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Region(7, 0x14),
                    Region(13, 0x14),
                    Region(19, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0x30), Bits(0x8000_0000)),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(19, 0x10), Zero),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Region(19, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(19, 0x10), Zero),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                    Slot(8, 0x10, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Region(14, 4),
                    Region(19, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(13, 0x10), At(14)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(19, 0x10), Zero),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                    Slot(8, 0x10, &[Sample(12)]),
                    Slot(14, 0x10, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Region(14, 4),
                    Region(19, 0x14),
                    Region(20, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(13, 0x10), At(14)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(19, 0x10), At(20)),
                    Set32(Member(0, 0x18), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                    Slot(8, 0x10, &[Sample(12)]),
                    Slot(14, 0x10, &[Sample(18)]),
                    Slot(20, 0x10, &[Sample(24)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_array_release_2_paths() {
    Diff::new(entry!(
        0x00df_d440,
        allocator_tables::hk_array_release_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x18), Zero),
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
fn hk_array_release_3_paths() {
    Diff::new(entry!(
        0x00df_d5a0,
        allocator_tables::hk_array_release_3(Ptr)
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
fn hk_array_release_4_paths() {
    Diff::new(entry!(
        0x00df_d680,
        allocator_tables::hk_array_release_4(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x3c),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(26, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(25, 0x10), At(26)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
                Slot(26, 0x10, &[Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_interleaved_uncompressed_animation_destructor_paths() {
    Diff::new(entry!(
        0x00df_e360,
        allocator_tables::hka_interleaved_uncompressed_animation_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x40),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00df_b720, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x40),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Answer(0x00df_b720, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x40),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x30), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
                Answer(0x00df_b720, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_default_animated_reference_frame_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00df_e520, allocator_tables::hka_default_animated_reference_frame_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x40), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x3c),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x40), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x3c),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x40), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x3c),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn hka_bone_attachment_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x00df_e620, allocator_tables::hka_bone_attachment_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x54), Set32(Member(0,0x50),Bits(1)), Answer(0x00cb_0c00, &[Sample(2), Sample(5)]), Answer(0x00c9_05b0, &[Sample(4)])], &[Arguments(&[At(0), Zero]), Region(0,0x54), Set32(Member(0,0x50),Zero), Answer(0x00cb_0c00, &[Sample(2), Sample(5)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x54), Region(7,0x14), Region(8,4), Set32(Member(0,0x50),Zero), Set32(Member(7,0x10),At(8)), Answer(0x00cb_0c00, &[Sample(2), Sample(5)]), Answer(0x00c8_5750, &[At(7)]), Slot(8,8, &[Sample(10)])]], false).run().assert_same();
}

#[test]
fn hka_animation_binding_destructor_paths() {
    Diff::new(entry!(
        0x00df_e9e0,
        allocator_tables::hka_animation_binding_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Answer(0x00cb_0c00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
                Answer(0x00cb_0c00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
                Answer(0x00cb_0c00, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkplinearparametriccurveclass_destruct_paths() {
    Diff::new(entry!(
        0x00e0_0000,
        allocator_tables::hkplinearparametriccurveclass_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(0, 0x38),
            Region(2, 4),
            Region(7, 0x14),
            Set32(Member(1, 0x10), At(2)),
            Set32(Member(0, 0x34), Zero),
            Set32(Member(7, 0x10), Zero),
            Set32(Member(0, 0x28), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(1), At(7)]),
            Slot(2, 0x10, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn delete_word_array_owner_paths() {
    Diff::new(entry!(0x00e0_15d0, allocator_tables::delete_word_array_owner(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x14),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x14),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x10), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(2, 0x14),
                    Region(0, 0x14),
                    Region(9, 0x14),
                    Region(10, 4),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x10), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), At(10)),
                    Answer(0x00c8_5750, &[At(2), At(9)]),
                    Slot(10, 8, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_array_destruct_2_paths() {
    Diff::new(entry!(
        0x00e0_5d10,
        allocator_tables::hk_array_destruct_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x70), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x70), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x70), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x70), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x70), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x70), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x64), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x58), Zero),
                Answer(0x00e0_5c20, &[Sample(6)]),
                Answer(0x00c8_5750, &[At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_default_assembler_release_node_paths() {
    Diff::new(entry!(
        0x00e0_6aa0,
        allocator_tables::hkp_mopp_default_assembler_release_node(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 5),
                Region(0, 0x75),
                Set8(Member(1, 4), Zero),
                Set8(Member(0, 0x74), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 5),
                Set8(Member(1, 4), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x78),
                Region(0, 0x75),
                Region(4, 4),
                Set8(Member(1, 4), Zero),
                Set8(Member(0, 0x74), Bits(0x80)),
                Set32(Member(0, 0xc), At(4)),
                Slot(4, 0xc, &[Sample(6), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn copy_code_and_embed_terminals_paths() {
    Diff::new(
        entry!(0x00e0_8380, allocator_tables::copy_code_and_embed_terminals(Ptr, Ptr, Ptr, Ptr) -> i32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(3, 8),
                Region(0, 0x14),
                Set32(Member(1, 0x1c), Zero),
                Set32(Member(3, 4), Bits(1)),
                Answer(0x00e0_6a60, &[Sample(19)]),
                Answer(0x00cb_1260, &[Sample(22)]),
                Answer(0x00e0_6480, &[Sample(23), Sample(25)]),
                Answer(0x00e0_8320, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(2, 0x14),
                Region(1, 0x20),
                Region(3, 8),
                Region(5, 4),
                Region(10, 4),
                Region(0, 0x14),
                Region(17, 4),
                Set32(Member(1, 0x1c), At(5)),
                Set32(Member(3, 4), Bits(1)),
                Slot(5, 4, &[Sample(8)]),
                Answer(0x00e0_6a60, &[Sample(9), Sample(19)]),
                Answer(0x00c8_5750, &[At(10), At(17)]),
                Slot(5, 8, &[Sample(12)]),
                Answer(0x00cb_1260, &[Sample(16), Sample(22)]),
                Answer(0x00e0_6480, &[Sample(23), Sample(25)]),
                Answer(0x00e0_8320, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_footstep_analysis_info_destructor_paths() {
    Diff::new(entry!(
        0x00e4_0cb0,
        allocator_tables::hka_footstep_analysis_info_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Region(2, 0x14),
                Region(3, 4),
                Region(8, 0x14),
                Region(14, 0x14),
                Region(20, 0x14),
                Region(26, 0x14),
                Region(32, 0x14),
                Region(38, 0x14),
                Region(44, 0x14),
                Region(50, 0x14),
                Region(56, 0x14),
                Region(62, 0x14),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x88), Zero),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x7c), Bits(0x8000_0000)),
                Set32(Member(14, 0x10), Zero),
                Set32(Member(0, 0x70), Bits(0x8000_0000)),
                Set32(Member(20, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(26, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Set32(Member(32, 0x10), Zero),
                Set32(Member(0, 0x4c), Bits(0x8000_0000)),
                Set32(Member(38, 0x10), Zero),
                Set32(Member(0, 0x40), Bits(0x8000_0000)),
                Set32(Member(44, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(50, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(56, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(62, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(
                    0x00c8_5750,
                    &[
                        At(2),
                        At(8),
                        At(14),
                        At(20),
                        At(26),
                        At(32),
                        At(38),
                        At(44),
                        At(50),
                        At(56),
                        At(62),
                    ],
                ),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Region(2, 0x14),
                Region(3, 4),
                Region(8, 0x14),
                Region(14, 0x14),
                Region(20, 0x14),
                Region(26, 0x14),
                Region(32, 0x14),
                Region(38, 0x14),
                Region(39, 4),
                Region(44, 0x14),
                Region(50, 0x14),
                Region(56, 0x14),
                Region(62, 0x14),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x88), Zero),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x7c), Bits(0x8000_0000)),
                Set32(Member(14, 0x10), Zero),
                Set32(Member(0, 0x70), Bits(0x8000_0000)),
                Set32(Member(20, 0x10), Zero),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Set32(Member(26, 0x10), Zero),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
                Set32(Member(32, 0x10), Zero),
                Set32(Member(0, 0x4c), Bits(0x8000_0000)),
                Set32(Member(38, 0x10), At(39)),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(44, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(50, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(56, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(62, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(
                    0x00c8_5750,
                    &[
                        At(2),
                        At(8),
                        At(14),
                        At(20),
                        At(26),
                        At(32),
                        At(38),
                        At(44),
                        At(50),
                        At(56),
                        At(62),
                    ],
                ),
                Slot(3, 0x10, &[Sample(7)]),
                Slot(39, 0x10, &[Sample(43)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_array_destruct_3_paths() {
    Diff::new(entry!(
        0x00e4_1e20,
        allocator_tables::hk_array_destruct_3(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn calc_main_transmitted_torque_paths() {
    Diff::new(
        entry!(0x00e4_3d00, allocator_tables::calc_main_transmitted_torque(Ptr, Ptr, Ptr) -> f32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, At(2)]),
                Region(2, 0x10),
                Set8(Member(2, 0xf), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x10),
                Region(1, 0xb8),
                Region(0, 4),
                Set8(Member(2, 0xf), Zero),
                Slot(0, 0x20, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_set_offset_paths() {
    Diff::new(entry!(
        0x00e4_4d20,
        allocator_tables::hkpprojectilegun_set_offset(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd),
                Set8(Member(0, 0xc), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set8(Member(0, 0xc), Zero),
                Slot(0, 0x14, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_set_step_paths() {
    Diff::new(entry!(
        0x00e4_5090,
        allocator_tables::hkpprojectilegun_set_step(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Prefix(0, 8),
            SlotAt(Before(0, 8), 128, 0x10, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_constrained_system_filter_is_collision_enabled_ov3_paths() {
    Diff::new(entry!(0x00e4_6cf0, allocator_tables::hkp_constrained_system_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x2c), Region(7,0x10), Region(8,4), Region(1,4), Set32(Member(0,0x28),At(7)), Set8(Member(8,0),Bits(1)), SlotAt(Member(7,0xc),128,4, &[At(8)])], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x2c), Region(1,4), Set32(Member(0,0x28),Zero)], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x2c), Region(7,0x10), Region(8,4), Region(1,4), Set32(Member(0,0x28),At(7)), Set8(Member(8,0),Zero), SlotAt(Member(7,0xc),128,4, &[At(8)])]], false).run().assert_same();
}

#[test]
fn hkp_constrained_system_filter_is_collision_enabled_ov4_paths() {
    Diff::new(entry!(0x00e4_6d40, allocator_tables::hkp_constrained_system_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x2c), Region(9,0x10), Region(10,4), Region(1,4), Set32(Member(0,0x28),At(9)), Set8(Member(10,0),Bits(1)), SlotAt(Member(9,0xc),128,0, &[At(10)])], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x2c), Region(1,4), Set32(Member(0,0x28),Zero)], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x2c), Region(9,0x10), Region(10,4), Region(1,4), Set32(Member(0,0x28),At(9)), Set8(Member(10,0),Zero), SlotAt(Member(9,0xc),128,0, &[At(10)])]], false).run().assert_same();
}

#[test]
fn hkpconstrainedsystemfilterclass_destruct_paths() {
    Diff::new(entry!(0x00e4_6da0, allocator_tables::hkpconstrainedsystemfilterclass_destruct(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0x28), Region(6,0x14), Region(7,4), Region(1,4), Set32(Member(0,0x24),At(6)), Set8(Member(7,0),Bits(1)), SlotAt(Member(6,0x10),128,0, &[At(7)])], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0x28), Region(1,4), Set32(Member(0,0x24),Zero)], &[Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0x28), Region(6,0x14), Region(7,4), Region(1,4), Set32(Member(0,0x24),At(6)), Set8(Member(7,0),Zero), SlotAt(Member(6,0x10),128,0, &[At(7)])]], false).run().assert_same();
}

#[test]
fn get_step_14_paths() {
    Diff::new(entry!(0x00e4_6df0, allocator_tables::get_step_14(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                    Region(0, 0x24),
                    Region(4, 0x18),
                    Region(5, 4),
                    Region(1, 4),
                    Set32(Member(0, 0x20), At(4)),
                    Set8(Member(5, 0), Bits(1)),
                    SlotAt(Member(4, 0x14), 128, 4, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                    Region(0, 0x24),
                    Region(1, 4),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                    Region(0, 0x24),
                    Region(4, 0x18),
                    Region(5, 4),
                    Region(1, 4),
                    Set32(Member(0, 0x20), At(4)),
                    Set8(Member(5, 0), Zero),
                    SlotAt(Member(4, 0x14), 128, 4, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_15_paths() {
    Diff::new(entry!(0x00e4_9290, allocator_tables::get_step_15(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 0x10),
                    Region(2, 0x1c),
                    Region(4, 0x14),
                    Region(6, 0x28),
                    Region(10, 0x14),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x18), Bits(0x3fff_fff1)),
                    Set32(Member(2, 0x14), At(4)),
                    Set32(Member(4, 0x10), Bits(8)),
                    Set32(Member(2, 8), At(6)),
                    Set32(Member(0, 0xc), At(10)),
                    SlotAt(Member(10, 0x10), 128, 0x10, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0004)]),
                    Region(0, 0x10),
                    Region(2, 0x24),
                    Region(8, 0x34),
                    Region(10, 0x14),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x18), Bits(0x3fff_fff8)),
                    Set32(Member(2, 0x20), At(8)),
                    Set32(Member(0, 0xc), At(10)),
                    SlotAt(Member(10, 0x10), 128, 0x10, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_array_update_step_paths() {
    Diff::new(entry!(
        0x00e5_0ca0,
        allocator_tables::hk_array_update_step(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_math_util_update_set_bottom_row_paths() {
    Diff::new(entry!(
        0x00d7_3390,
        allocator_tables::hk_math_util_update_set_bottom_row(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x30),
            Set32(Global(0x0126_7e30), Sample(14)),
            Set32(Global(0x0126_7e34), Sample(15)),
            Set32(Global(0x0126_7e38), Sample(16)),
            Set32(Global(0x0126_7e3c), Sample(17)),
            Answer(0x00de_8f10, &[Sample(18)]),
            Answer(0x00d7_3380, &[Sample(19)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn collapse_shape_with_new_shared_data_paths() {
    Diff::new(entry!(0x00d7_4420, allocator_tables::collapse_shape_with_new_shared_data(Ptr, Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]), Region(3,4), Answer(0x00d7_38f0, &[Sample(4)]), Answer(0x00d7_4a20, &[Sample(5)]), Answer(0x00d7_39f0, &[Sample(6)]), Answer(0x00d7_4aa0, &[Sample(8)])]], false).run().assert_same();
}

#[test]
fn hkgp_convex_hull_impl_construct_paths() {
    Diff::new(entry!(0x00d7_f6a0, allocator_tables::hkgp_convex_hull_impl_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1b4),
                Answer(0x00d7_4d40, &[Sample(1)]),
                Answer(0x00fd_f1ec, &[Sample(23)]),
                Answer(0x00d7_ac40, &[Sample(25)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpconstraintdatacloningutil_construct_paths() {
    Diff::new(
        entry!(0x00d8_4bd0, allocator_tables::hkpconstraintdatacloningutil_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xa3)]], true)
    .run()
    .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_atoms_assign_paths() {
    Diff::new(entry!(0x00d8_5a20, allocator_tables::hkp_limited_hinge_constraint_data_atoms_assign(Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,0xcc), Region(0,0xcc), Answer(0x00d8_5300, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn hkpconstraintdatacloningutil_initialize_paths() {
    Diff::new(
        entry!(0x00d8_5af0, allocator_tables::hkpconstraintdatacloningutil_initialize(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0xc0),
            Region(0, 0xc0),
            Answer(0x00d8_5300, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconstraintdatacloningutil_initialize_2_paths() {
    Diff::new(
        entry!(0x00d8_5ba0, allocator_tables::hkpconstraintdatacloningutil_initialize_2(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x130),
            Region(0, 0x130),
            Answer(0x00d8_5300, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_kd_tree_world_linear_caster_has_hit_paths() {
    Diff::new(
        entry!(0x00d9_83f0, allocator_tables::hkp_kd_tree_world_linear_caster_has_hit(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x10),
            Region(2, 8),
            Region(1, 4),
            Set32(Member(0, 0xc), At(2)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_binary_packfile_writer_hk_binary_packfile_writer_paths() {
    Diff::new(entry!(0x00db_c670, allocator_tables::hk_binary_packfile_writer_hk_binary_packfile_writer(Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0)]), Region(0,4), Set32(Global(0x011b_7a7c),Sample(3)), Set32(Global(0x011b_7aec),Sample(5)), Answer(0x00db_e4d0, &[Sample(1)]), Answer(0x00db_def0, &[Sample(4)]), Answer(0x00db_df30, &[Sample(6), Sample(7), Sample(8), Sample(9)])]], false).run().assert_same();
}

#[test]
fn hkp_packfile_writer_construct_paths() {
    Diff::new(entry!(0x00db_e4d0, allocator_tables::hkp_packfile_writer_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Region(9, 0x14),
                Region(15, 0x14),
                Region(21, 0x14),
                Region(29, 0x14),
                Region(46, 0x14),
                Region(51, 0x14),
                Region(54, 0x14),
                Region(57, 0x14),
                Answer(
                    0x00c8_5750,
                    &[
                        At(9),
                        At(15),
                        At(21),
                        At(29),
                        At(46),
                        At(51),
                        At(54),
                        At(57),
                    ],
                ),
                Answer(
                    0x00cb_1fe0,
                    &[Sample(11), Sample(17), Sample(23), Sample(31), Sample(48)],
                ),
                Answer(
                    0x00d8_7790,
                    &[Sample(24), Sample(25), Sample(35), Sample(49)],
                ),
                Answer(0x00dc_9e70, &[Sample(50)]),
                Answer(0x00cb_1870, &[Sample(53), Sample(56), Sample(59)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_istream_update_offset_paths() {
    Diff::new(entry!(0x00dc_c5e0, allocator_tables::hk_istream_update_offset(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 8),
                Answer(0x00dc_c3b0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpsavecontactpointsutil_construct_paths() {
    Diff::new(
        entry!(0x00dc_e930, allocator_tables::hkpsavecontactpointsutil_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x134)]], false)
    .run()
    .assert_same();
}

#[test]
fn hkpmopplongrayvirtualmachine_initialize_limit_paths() {
    Diff::new(entry!(
        0x00dd_1f00,
        allocator_tables::hkpmopplongrayvirtualmachine_initialize_limit(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x20), Region(0, 0x20)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hklargeblockallocator_initialize_offset_paths() {
    Diff::new(entry!(
        0x00dd_7f10,
        allocator_tables::hklargeblockallocator_initialize_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc4)]], false)
    .run()
    .assert_same();
}

#[test]
fn hklargeblockallocator_initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00dd_83a0,
        allocator_tables::hklargeblockallocator_initialize_offset_2(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Region(1, 0x14),
            Set32(Member(0, 0x10), At(1)),
            Set32(Member(0, 0x14), Bits(0x10)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_low_paths() {
    Diff::new(entry!(0x00de_87c0, allocator_tables::initialize_low(Ptr)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x3c)]], true)
        .run()
        .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(
        0x00de_9080,
        allocator_tables::initialize_count(Ptr, Ptr)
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
fn hkp_mopp_assembler_node_info_update_extents_paths() {
    Diff::new(entry!(
        0x00e0_94a0,
        allocator_tables::hkp_mopp_assembler_node_info_update_extents(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(2, 0x10),
            Region(1, 0x24),
            Region(0, 0x24),
            Answer(
                0x00cb_fe20,
                &[
                    Sample(6),
                    Sample(9),
                    Sample(13),
                    Sample(16),
                    Sample(20),
                    Sample(23),
                ],
            ),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_constructor_paths() {
    Diff::new(
        entry!(0x00e3_8b20, allocator_tables::hkp_vehicle_instance_constructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xcc),
            Answer(0x00d2_b260, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_stiff_spring_chain_data_get_constraint_info_paths() {
    Diff::new(entry!(
        0x00e3_af40,
        allocator_tables::hkp_stiff_spring_chain_data_get_constraint_info(Ptr, Ptr)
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
fn update_query_recurse_paths() {
    Diff::new(entry!(
        0x00e6_5d90,
        allocator_tables::update_query_recurse(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), Sample(3)]),
            Region(0, 0xc1),
            Region(1, 0x24),
            Region(2, 0x10),
            Set32(Global(0x0109_1c00), Sample(15)),
            Set32(Global(0x0109_1c04), Sample(16)),
            Set32(Global(0x0101_1590), Sample(25)),
            Set32(Global(0x0101_1594), Sample(26)),
            Answer(0x00e6_5140, &[Sample(56)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_convex_hull_get_sphericity_paths() {
    Diff::new(entry!(0x00d7_5440, allocator_tables::hkgp_convex_hull_get_sphericity(Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x010d_35e8), Sample(2)),
                Set32(Global(0x010d_35ec), Sample(3)),
                Set32(Global(0x010d_35e0), Sample(5)),
                Set32(Global(0x010d_35e4), Sample(6)),
                Answer(0x00d7_52e0, &[Sample(1)]),
                Answer(0x00ec_9b00, &[Sample(4)]),
                Answer(0x00d7_5390, &[Sample(7)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_large_block_allocator_get_allocated_size_paths() {
    Diff::new(entry!(0x00dd_8a80, allocator_tables::hk_large_block_allocator_get_allocated_size(Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,4), Prefix(1,0xc)]], false).run().assert_same();
}

#[test]
fn hk_large_block_allocator_get_allocated_size_with_overhead_paths() {
    Diff::new(entry!(0x00dd_8a90, allocator_tables::hk_large_block_allocator_get_allocated_size_with_overhead(Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,4), Prefix(1,0xc)]], false).run().assert_same();
}

#[test]
fn draw_pivots_paths() {
    Diff::new(entry!(
        0x00de_44c0,
        allocator_tables::draw_pivots(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x20),
            Answer(0x00e1_0bf0, &[Sample(5), Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_f32_paths() {
    Diff::new(entry!(0x00df_9ae0, allocator_tables::get_f32(u32) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0102_29b8), Sample(1)),
                Set32(Global(0x0102_29bc), Sample(2)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_compressed_sampled_height_field_shape_get_height_at_impl_paths() {
    Diff::new(entry!(0x00e0_1150, allocator_tables::hkp_compressed_sampled_height_field_shape_get_height_at_impl(Ptr, i32, i32) -> f32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(0x784f_81bb), Bits(0xb36c_4523)]), Region(0,0x78), Region(4,0x12), Set32(Member(0,0x10),Bits(0x097b_fdcf)), Set32(Member(0,0x60),At(4))]], true).run().assert_same();
}

#[test]
fn get_offset_4_paths() {
    Diff::new(entry!(0x00e1_0740, allocator_tables::get_offset_4(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 8), Region(0, 8)]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_matrix3_invoke_matrix3_set_transpose_paths() {
    Diff::new(entry!(
        0x00e2_9250,
        allocator_tables::hk_matrix3_invoke_matrix3_set_transpose(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00cd_4ba0, &[Sample(2), Sample(3), Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_linear_parametric_curve_get_end_paths() {
    Diff::new(
        entry!(0x00e4_7c20, allocator_tables::hkp_linear_parametric_curve_get_end(Ptr) -> f64),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x28)]], true)
    .run()
    .assert_same();
}

#[test]
fn query_crt_sqrt_paths() {
    Diff::new(entry!(0x00e5_4ae0, allocator_tables::query_crt_sqrt(Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x00e5_4ad0, &[Sample(1)]),
                Answer(0x00ec_6040, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}
