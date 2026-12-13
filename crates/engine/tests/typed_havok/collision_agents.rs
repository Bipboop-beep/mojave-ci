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

use engine_typed::havok::{collision_agents, HAVOK};

#[test]
fn hkp_shape_container_get_num_child_shapes_paths() {
    Diff::new(
        entry!(0x00d1_f1e0, collision_agents::hkp_shape_container_get_num_child_shapes(Ptr) -> i32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 8, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 8, &[Bits(0xffff_fffe)]),
                Slot(0, 0xc, &[Bits(0xffff_fffe), Bits(u32::MAX)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_obb_paths() {
    Diff::new(entry!(
        0x00d2_68f0,
        collision_agents::query_obb(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 4),
            Answer(0x00c9_e120, &[Sample(5)]),
            Slot(0, 0x30, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_writer_flush_buffer_paths() {
    Diff::new(
        entry!(0x00d2_7210, collision_agents::hk_buffered_stream_writer_flush_buffer(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Slot(1, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Set32(Member(0, 0x10), Bits(0x0410_0001)),
                Slot(1, 0x10, &[Bits(0x0010_0000), Bits(0x0600_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_writer_is_ok_paths() {
    Diff::new(
        entry!(0x00d2_7300, collision_agents::hk_buffered_stream_writer_is_ok(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Region(3, 1),
                Region(1, 1),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x18),
                Region(1, 1),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_writer_seek_tell_supported_paths() {
    Diff::new(
        entry!(0x00d2_7340, collision_agents::hk_buffered_stream_writer_seek_tell_supported(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Region(3, 1),
                Region(1, 1),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0x18, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 1),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_reader_read_paths() {
    Diff::new(
        entry!(0x00d2_ba00, collision_agents::hk_buffered_stream_reader_read(Ptr, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x0081_d603)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x1d2a_29a0)),
                Set32(Member(0, 0x10), Bits(0x1ca5_c69e)),
                Answer(0x00cb_1260, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x4081_d603)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x0500_0001)),
                Set32(Member(0, 0x10), Bits(0x0500_0001)),
                Answer(0x00cb_1260, &[Sample(6), Sample(8)]),
                Slot(0, 0x30, &[Zero, Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_reader_skip_paths() {
    Diff::new(
        entry!(0x00d2_ba80, collision_agents::hk_buffered_stream_reader_skip(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x5def_fd01)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x7e00_0000)),
                Set32(Member(0, 0x10), Bits(0x8010_0400)),
                Slot(0, 0x30, &[Bits(0x4000)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc1e1_6101)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0xe334_8c00)),
                Set32(Member(0, 0x10), Bits(0x8153_6400)),
            ],
            &[
                Arguments(&[At(0), Bits(0x55e2_5101)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x73d4_8c00)),
                Set32(Member(0, 0x10), Bits(0x51f3_6400)),
                Slot(0, 0x30, &[Zero, Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_slot_paths() {
    Diff::new(entry!(0x00d2_d3e0, collision_agents::update_slot(u32, u32, u32, Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    At(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                ]),
                Region(3, 4),
                Region(7, 4),
                Set32(Member(3, 0), At(7)),
                Slot(7, 0x10, &[Sample(8)]),
                Answer(0x00da_48e0, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_convex_list_agent_update_shape_collection_filter_paths() {
    Diff::new(entry!(
        0x00d3_38e0,
        collision_agents::hkp_convex_list_agent_update_shape_collection_filter(
            Ptr, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3), Sample(4)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Sample(3), Sample(4)]),
                Region(0, 0x85),
                Region(2, 4),
                Region(7, 4),
                Set8(Member(0, 0x84), Zero),
                Set32(Member(2, 0), At(7)),
                Slot(7, 0x10, &[Sample(8)]),
                Answer(0x00da_48e0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_list_agent_update_shape_collection_filter_paths() {
    Diff::new(entry!(
        0x00d3_68c0,
        collision_agents::hkp_list_agent_update_shape_collection_filter(Ptr, u32, Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2), Sample(3), Sample(4)]),
            Region(0, 0xc),
            Region(2, 4),
            Region(6, 4),
            Set32(Member(2, 0), At(6)),
            Slot(6, 0x10, &[Sample(7)]),
            Answer(0x00da_48e0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_multi_ray_convex_agent_cleanup_paths() {
    Diff::new(entry!(
        0x00d3_6fc0,
        collision_agents::hkp_multi_ray_convex_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Slot(0, 0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Slot(0, 0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(5, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0xc), At(3)),
                Set16(Member(3, 0), Zero),
                Set32(Member(0, 8), At(5)),
                Set16(Member(3, 2), Zero),
                Slot(5, 0x14, &[Sample(6), Sample(8)]),
                Slot(0, 0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(5, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0xc), At(3)),
                Set16(Member(3, 0), Bits(0xffff)),
                Set32(Member(0, 8), At(5)),
                Set16(Member(3, 2), Zero),
                Slot(5, 0x14, &[Sample(8)]),
                Slot(0, 0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_5_paths() {
    Diff::new(
        entry!(0x00d3_7da0, collision_agents::install_table_and_call_5(u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
            Region(4, 0x14),
            Region(5, 4),
            Region(6, 0x2c),
            Region(1, 4),
            Set32(Member(4, 0x10), At(5)),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 4, &[At(6)]),
            Answer(0x00cd_7160, &[Sample(16)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmultispheretriangleagent_install_table_and_call_paths() {
    Diff::new(entry!(0x00d3_7e60, collision_agents::hkpmultispheretriangleagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,0x2c), Region(0,4), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00cd_7160, &[Sample(16)])]], false).run().assert_same();
}

#[test]
fn get_count_3_paths() {
    Diff::new(entry!(0x00d3_90e0, collision_agents::get_count_3(u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
                    Region(1, 6),
                    Region(2, 4),
                    Set16(Member(1, 0), Zero),
                    Set16(Member(1, 2), Zero),
                    Set16(Member(1, 4), Zero),
                    Slot(2, 0x14, &[Sample(5), Sample(7), Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
                    Region(1, 6),
                    Region(2, 4),
                    Set16(Member(1, 0), Zero),
                    Set16(Member(1, 2), Bits(0xffff)),
                    Set16(Member(1, 4), Zero),
                    Slot(2, 0x14, &[Sample(5), Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_transform_agent_linear_cast_paths() {
    Diff::new(entry!(
        0x00d4_2cf0,
        collision_agents::hkp_transform_agent_linear_cast(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(1, 0xc),
            Region(6, 0x18),
            Region(0, 0x10),
            Region(10, 4),
            Set32(Member(1, 0), At(6)),
            Set32(Member(0, 0xc), At(10)),
            Answer(0x00cb_2240, &[Sample(8)]),
            Slot(10, 0x14, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_bv_agent_update_shape_collection_filter_paths() {
    Diff::new(entry!(
        0x00d4_5350,
        collision_agents::hkp_bv_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(1, 0xc),
                Region(5, 0x1c),
                Region(0, 0x14),
                Region(8, 4),
                Region(10, 4),
                Set32(Member(1, 0), At(5)),
                Set32(Member(0, 0xc), At(8)),
                Set32(Member(0, 0x10), At(10)),
                Slot(8, 0x20, &[Sample(9)]),
                Slot(10, 0x20, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(1, 0xc),
                Region(5, 0x14),
                Region(0, 0x14),
                Region(8, 4),
                Set32(Member(1, 0), At(5)),
                Set32(Member(0, 0xc), At(8)),
                Set32(Member(0, 0x10), Zero),
                Slot(8, 0x20, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn memory_track_stream_reader_read_paths() {
    Diff::new(entry!(0x00d4_6710, collision_agents::memory_track_stream_reader_read(Ptr, u32, i32) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 4),
                    Region(3, 1),
                    Set8(Member(3, 0), Zero),
                    Slot(0, 0xc, &[At(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x10),
                    Region(3, 1),
                    Region(5, 0x10),
                    Set8(Member(3, 0), Bits(0x80)),
                    Set32(Member(0, 8), At(5)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(5, 0xc), Zero),
                    Set32(Member(5, 0), Zero),
                    Set32(Member(5, 4), Zero),
                    Slot(0, 0xc, &[At(3)]),
                    Answer(0x00d4_6660, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x10),
                    Region(3, 1),
                    Region(5, 0x10),
                    Set8(Member(3, 0), Bits(0x80)),
                    Set32(Member(0, 8), At(5)),
                    Set32(Member(0, 0xc), Bits(0x7fff_fffd)),
                    Set32(Member(5, 0xc), Bits(0x3fe9_1854)),
                    Set32(Member(5, 0), Bits(0x8859_7894)),
                    Set32(Member(5, 4), Bits(0x2cf4_0800)),
                    Slot(0, 0xc, &[At(3)]),
                    Answer(0x00d4_6660, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn load_stream_into_buffer_paths() {
    Diff::new(entry!(
        0x00d4_8680,
        collision_agents::load_stream_into_buffer(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(6, 0x10),
                Region(1, 0xc),
                Set8(Member(2, 0), Bits(1)),
                Set32(Member(1, 8), Bits(3)),
                Set32(Member(1, 4), Zero),
                Slot(0, 0x24, &[At(2)]),
                Slot(0, 0x28, &[Sample(4), Sample(11)]),
                Slot(0, 0x2c, &[Bits(0xfffe_0004)]),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(0, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(1, 0xc),
                Region(14, 0x10),
                Set8(Member(2, 0), Zero),
                Set32(Member(1, 8), Bits(3)),
                Set32(Member(1, 4), Bits(0x7ffe_0004)),
                Slot(0, 0x24, &[At(2)]),
                Answer(0x00c8_5750, &[At(14)]),
                Slot(0, 0x10, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(6, 0x10),
                Region(1, 0xc),
                Set8(Member(2, 0), Bits(8)),
                Set32(Member(1, 8), Bits(3)),
                Set32(Member(1, 4), Bits(0x7ffe_0004)),
                Slot(0, 0x24, &[At(2)]),
                Slot(0, 0x28, &[Sample(4), Sample(11)]),
                Slot(0, 0x2c, &[Bits(0x7ffe_0004)]),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Slot(0, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(6, 0x10),
                Region(1, 0xc),
                Set8(Member(2, 0), Bits(8)),
                Set32(Member(1, 8), Bits(0x3fff_0003)),
                Set32(Member(1, 4), Bits(0x7ffe_0004)),
                Slot(0, 0x24, &[At(2)]),
                Slot(0, 0x28, &[Sample(4), Sample(11)]),
                Slot(0, 0x2c, &[Bits(0x7ffe_0004)]),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_08c0, &[Sample(9)]),
                Slot(0, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(1, 0xc),
                Region(14, 0x10),
                Region(18, 0x10),
                Set8(Member(2, 0), Zero),
                Set32(Member(1, 8), Bits(3)),
                Set32(Member(1, 4), Bits(0xfffe_8004)),
                Slot(0, 0x24, &[At(2)]),
                Answer(0x00c8_5750, &[At(14), At(18)]),
                Answer(0x00c9_08c0, &[Sample(16), Sample(20)]),
                Slot(0, 0x10, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 1),
                Region(1, 0xc),
                Region(14, 0x10),
                Region(18, 0x10),
                Set8(Member(2, 0), Zero),
                Set32(Member(1, 8), Bits(0x3d2d_980d)),
                Set32(Member(1, 4), Bits(0x6101_5208)),
                Slot(0, 0x24, &[At(2)]),
                Answer(0x00c8_5750, &[At(14), At(18)]),
                Answer(0x00c9_08c0, &[Sample(16), Sample(20)]),
                Slot(0, 0x10, &[Bits(0x16fe_5208), Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpphysicsdata_install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d4_c2d0,
        collision_agents::hkpphysicsdata_install_table_and_call(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(0, 8), Zero),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00c9_0b80, &[Sample(8)]),
                Answer(0x00c9_1c50, &[Sample(9)]),
                Answer(0x00c9_3b30, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x0008_0000)),
                Answer(0x00c9_1c50, &[Sample(9)]),
                Answer(0x00c9_3b30, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x10)]),
                Region(0, 0x18),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x50),
                Region(22, 0x14),
                Region(27, 0x14),
                Set32(Member(0, 8), Bits(0x0008_0000)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0x14), Bits(0x0020_0000)),
                Set32(Member(0, 0xc), At(27)),
                Answer(0x00c9_1c50, &[Sample(9)]),
                Answer(0x00c9_3b30, &[Sample(10)]),
                Answer(0x00c8_5750, &[At(11), At(22)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d0_65e0, &[Sample(15)]),
                Answer(0x00dc_da40, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x10)]),
                Region(0, 0x18),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x50),
                Region(22, 0x14),
                Region(27, 0x14),
                Set32(Member(0, 8), Bits(0x0008_0000)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0x14), Bits(4)),
                Set32(Member(0, 0xc), At(27)),
                Answer(0x00c9_1c50, &[Sample(9)]),
                Answer(0x00c9_3b30, &[Sample(10)]),
                Answer(0x00c8_5750, &[At(11), At(22)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00d0_65e0, &[Sample(15)]),
                Answer(0x00dc_da40, &[Sample(20)]),
                Answer(0x00c9_0940, &[Sample(26)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpextendedmeshshape_destruct_paths() {
    Diff::new(entry!(
        0x00d5_6800,
        collision_agents::hkpextendedmeshshape_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(4, 8),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x14), At(4)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), Bits(0x100)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00c9_05b0, &[Sample(6), Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(4, 8),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x14), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), Bits(0x100)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(4, 8),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x14), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), Bits(0x100)),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_transform_shape_get_aabb_impl_paths() {
    Diff::new(entry!(
        0x00d5_d800,
        collision_agents::hkp_convex_transform_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x1c),
            Region(4, 4),
            Set32(Member(0, 0x18), At(4)),
            Answer(0x00cb_2240, &[Sample(5)]),
            Slot(4, 0x1c, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_leak_detect_allocator_checked_alloc_paths() {
    Diff::new(
        entry!(0x00d5_f0a0, collision_agents::hk_leak_detect_allocator_checked_alloc(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x48),
                Region(4, 4),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(0, 4), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(4, 0x2c, &[Sample(6)]),
                Answer(0x00d5_f480, &[Sample(13)]),
                Answer(0x00fd_f100, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x48),
                Region(4, 4),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(4, 0x2c, &[Sample(6)]),
                Answer(0x00da_2b20, &[Sample(9)]),
                Answer(0x00da_2bd0, &[Sample(10)]),
                Answer(0x00d5_f480, &[Sample(13)]),
                Answer(0x00fd_f100, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_reset_peak_memory_statistics_paths() {
    Diff::new(entry!(
        0x00d5_f850,
        collision_agents::hk_free_list_allocator_reset_peak_memory_statistics(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x24),
            Slot(0, 0x28, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_free_list_allocator_block_alloc_paths() {
    Diff::new(
        entry!(0x00d5_f970, collision_agents::hk_free_list_allocator_block_alloc(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0xc, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_update_class_derives_paths() {
    Diff::new(entry!(
        0x00d6_35e0,
        collision_agents::hkp_vehicle_instance_update_class_derives(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Region(5, 4),
                Set32(Global(0x0126_8b08), At(2)),
                Slot(2, 0x10, &[At(3)]),
                Slot(3, 0x10, &[Zero]),
                Slot(2, 0x14, &[At(5)]),
                Slot(5, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Region(5, 4),
                Region(7, 1),
                Set32(Global(0x0126_8b08), At(2)),
                Set8(Member(7, 0), Zero),
                Slot(2, 0x10, &[At(3)]),
                Slot(3, 0x10, &[Bits(0x2000_0000)]),
                Slot(2, 0x14, &[At(5)]),
                Slot(5, 0x10, &[Bits(1)]),
                Answer(0x00d4_6d80, &[At(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Region(5, 4),
                Region(7, 1),
                Region(0, 0x14),
                Region(15, 0x14),
                Set32(Global(0x0126_8b08), At(2)),
                Set8(Member(7, 0), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(15)),
                Slot(2, 0x10, &[At(3)]),
                Slot(3, 0x10, &[Bits(0x2000_0000)]),
                Slot(2, 0x14, &[At(5)]),
                Slot(5, 0x10, &[Bits(1)]),
                Answer(0x00d4_6d80, &[At(7)]),
                Answer(0x00c9_0510, &[Sample(9)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Region(5, 4),
                Region(7, 1),
                Region(0, 0x14),
                Region(10, 0x14),
                Region(15, 0x14),
                Set32(Global(0x0126_8b08), At(2)),
                Set8(Member(7, 0), Bits(2)),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(15)),
                Slot(2, 0x10, &[At(3)]),
                Slot(3, 0x10, &[Bits(0x2000_0000)]),
                Slot(2, 0x14, &[At(5)]),
                Slot(5, 0x10, &[Bits(1)]),
                Answer(0x00d4_6d80, &[At(7)]),
                Answer(0x00c9_0510, &[Sample(9)]),
                Answer(0x00c8_5750, &[At(10)]),
                Answer(0x00c9_0940, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_world_viewer_base_destruct_paths() {
    Diff::new(entry!(0x00d6_48c0, collision_agents::hkp_world_viewer_base_destruct(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Set32(Member(0, 0x34), Bits(0x8000_0001)),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(9)]),
                    Answer(0x00dd_cc60, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Set32(Member(0, 0x34), Bits(2)),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x00d6_4800, &[Sample(7), Sample(8)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Answer(0x00dd_cc60, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(9, 0x14),
                    Region(10, 4),
                    Set32(Member(0, 0x34), Bits(2)),
                    Set32(Member(9, 0x10), At(10)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x00d6_4800, &[Sample(7), Sample(8)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Slot(10, 0x10, &[Sample(13)]),
                    Answer(0x00dd_cc60, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_stride_paths() {
    Diff::new(entry!(
        0x00d1_a300,
        collision_agents::initialize_stride(Ptr, i32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[Zero, Bits(0x8000_0000)])],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 8),
                Region(2, 0x44),
                Region(5, 0x44),
                Set32(Member(0, 0), At(2)),
                Set32(Member(0, 4), At(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_shape_phantom_ensure_deterministic_order_paths() {
    Diff::new(entry!(
        0x00d1_f6f0,
        collision_agents::hkp_simple_shape_phantom_ensure_deterministic_order(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16d),
                Set8(Member(0, 0x16c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16d),
                Set8(Member(0, 0x16c), Bits(0x80)),
                Set32(Member(0, 0x164), Bits(0xc000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16d),
                Set8(Member(0, 0x16c), Bits(0x80)),
                Set32(Member(0, 0x164), Bits(0x0020_0000)),
                Answer(0x00cf_2ed0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_buffered_stream_writer_write_paths() {
    Diff::new(entry!(0x00d2_7260, collision_agents::hk_buffered_stream_writer_write(Ptr, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x0010_1401)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x304a_a200)),
                    Set32(Member(0, 0x10), Bits(0x2fc0_8e00)),
                    Answer(0x00cb_1260, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x0050_0001)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x0e9c_9000)),
                    Set32(Member(0, 0x10), Bits(0x0e9c_9000)),
                    Answer(0x00cb_1260, &[Sample(6), Sample(8)]),
                    Answer(0x00d2_7210, &[Bits(0x0e9c_9000), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkstdiostreamwriter_update_crt_fclose_paths() {
    Diff::new(entry!(
        0x00d2_be50,
        collision_agents::hkstdiostreamwriter_update_crt_fclose(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd),
                Set32(Member(0, 8), Bits(1)),
                Set8(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd),
                Set32(Member(0, 8), Bits(1)),
                Set8(Member(0, 0xc), Bits(1)),
                Answer(0x00ec_9907, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkstdiostreamwriter_construct_paths() {
    Diff::new(
        entry!(0x00d2_bf30, collision_agents::hkstdiostreamwriter_construct(Ptr, i32) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0xd),
                Answer(0x00ec_df44, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xd),
                Answer(0x00ec_df44, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkstdiostreamwriter_construct_2_paths() {
    Diff::new(
        entry!(0x00d2_bf70, collision_agents::hkstdiostreamwriter_construct_2(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xd),
                Answer(0x00d2_be30, &[Sample(6)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0xd)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_mem_util_mem_move_paths() {
    Diff::new(entry!(
        0x00d2_cc70,
        collision_agents::hk_mem_util_mem_move(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Zero, Sample(2)]),
                Answer(0x00d2_cb70, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(0x4000_0000), Sample(2)]),
                Answer(0x00d2_caa0, &[Sample(4)]),
            ],
            &[Arguments(&[
                Bits(0xf193_e1c1),
                Bits(0xf193_e1c1),
                Sample(2),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn init_mt_system_update_in_order_paths() {
    Diff::new(entry!(
        0x00d2_cca0,
        collision_agents::init_mt_system_update_in_order(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Set32(Global(0x0126_8a90), Sample(1)),
                Set32(Global(0x0126_8a94), Sample(2)),
                Set32(Global(0x0126_8a98), Sample(3)),
                Set32(Global(0x0126_8a9c), Sample(4)),
                Set32(Global(0x0126_8aa0), Sample(5)),
                Set32(Global(0x0126_8aa4), Sample(6)),
                Set32(Global(0x0126_8aa8), Sample(7)),
                Set32(Global(0x0126_8aac), Sample(8)),
                Set32(Global(0x0126_8ab0), Sample(9)),
                Set32(Global(0x0126_8ab4), Sample(10)),
                Set32(Global(0x0126_8ab8), Sample(11)),
                Set32(Global(0x0126_8abc), Sample(12)),
                Set32(Global(0x0126_8ac0), Sample(13)),
                Set32(Global(0x0126_8ac4), Sample(14)),
                Set32(Global(0x0126_8ac8), Sample(15)),
                Set32(Global(0x0126_8acc), Sample(16)),
                Set32(Global(0x0126_8ad0), Sample(17)),
                Set32(Member(0, 0x60), Zero),
                Answer(0x00d0_4a20, &[Sample(19)]),
                Answer(0x00d0_44c0, &[Sample(20), Sample(21)]),
                Answer(0x00da_3400, &[Sample(22)]),
                Answer(0x00da_3480, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Set32(Global(0x0126_8a90), Sample(1)),
                Set32(Global(0x0126_8a94), Sample(2)),
                Set32(Global(0x0126_8a98), Sample(3)),
                Set32(Global(0x0126_8a9c), Sample(4)),
                Set32(Global(0x0126_8aa0), Sample(5)),
                Set32(Global(0x0126_8aa4), Sample(6)),
                Set32(Global(0x0126_8aa8), Sample(7)),
                Set32(Global(0x0126_8aac), Sample(8)),
                Set32(Global(0x0126_8ab0), Sample(9)),
                Set32(Global(0x0126_8ab4), Sample(10)),
                Set32(Global(0x0126_8ab8), Sample(11)),
                Set32(Global(0x0126_8abc), Sample(12)),
                Set32(Global(0x0126_8ac0), Sample(13)),
                Set32(Global(0x0126_8ac4), Sample(14)),
                Set32(Global(0x0126_8ac8), Sample(15)),
                Set32(Global(0x0126_8acc), Sample(16)),
                Set32(Global(0x0126_8ad0), Sample(17)),
                Set32(Member(0, 0x60), Bits(0x4000_0000)),
                Answer(0x00d0_4a20, &[Sample(19)]),
                Answer(0x00d0_44c0, &[Sample(20), Sample(21)]),
                Answer(0x00da_3400, &[Sample(22)]),
                Answer(0x00da_3480, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent3_update_predicate_sep_normal_paths() {
    Diff::new(entry!(0x00d3_2ca0, collision_agents::hkpconvexlistagent3_update_predicate_sep_normal(u32, u32, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2), Zero]), Region(2,0xc), Set8(Member(2,0xb),Bits(0x20)), Answer(0x00d4_1930, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1), At(2), At(3)]), Region(2,0xc), Region(3,0x10), Set8(Member(2,0xb),Zero), Set32(Global(0x010c_eb6c),Sample(6)), Set32(Global(0x0126_8370),Sample(7)), Set32(Global(0x0126_8374),Sample(9)), Set32(Global(0x0126_8378),Sample(11)), Set32(Global(0x0126_837c),Sample(13))]], true).run().assert_same();
}

#[test]
fn get_count_paths() {
    Diff::new(entry!(0x00d3_9030, collision_agents::get_count(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 4),
                Set16(Member(1, 0), Bits(1)),
                Set16(Member(1, 2), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_count_2_paths() {
    Diff::new(entry!(0x00d3_9060, collision_agents::get_count_2(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Set16(Member(1, 0), Zero),
                Set16(Member(1, 2), Bits(0xffff)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_count_paths() {
    Diff::new(entry!(
        0x00d4_09d0,
        collision_agents::update_count(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 8),
            Region(0, 4),
            Region(3, 4),
            Region(4, 4),
            Set32(Member(1, 0), Bits(1)),
            Set32(Member(0, 0), At(3)),
            Set32(Member(3, 0), At(4)),
            Set32(Member(1, 4), Zero),
            Answer(0x00c9_05b0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkclass_update_str_cmp_paths() {
    Diff::new(entry!(0x00d4_6d80, collision_agents::hkclass_update_str_cmp(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), At(1), Zero]), Region(1, 1)],
                &[
                    Arguments(&[Sample(0), At(1), Bits(0x0040_0000)]),
                    Region(1, 1),
                    Answer(0x00d4_6d40, &[Sample(3), Sample(4), Sample(8), Sample(9)]),
                    Answer(0x00cb_0fa0, &[Bits(1), Zero]),
                    Answer(0x00d4_6d50, &[Bits(0x0040_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_class_get_signature_paths() {
    Diff::new(entry!(0x00d4_7690, collision_agents::hk_class_get_signature(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x00db_7870, &[Sample(2)]),
                    Answer(0x00db_7860, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x0100_0000), Zero]),
                    Answer(0x00db_7870, &[Sample(2)]),
                    Answer(0x00d4_7490, &[Sample(3), Sample(5)]),
                    Answer(0x00d4_6d50, &[Bits(0x0100_0000), Zero]),
                    Answer(0x00db_7860, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x1000), Bits(1)]),
                    Answer(0x00db_7870, &[Sample(2)]),
                    Answer(0x00d4_7490, &[Sample(3)]),
                    Answer(0x00db_7860, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn load_binary_tagfile_into_world_paths() {
    Diff::new(
        entry!(0x00d4_8a90, collision_agents::load_binary_tagfile_into_world(u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                Set32(Global(0x0126_9b70), Sample(7)),
                Answer(0x00dc_5d30, &[Sample(4)]),
                Answer(0x00dc_5d50, &[Sample(5)]),
                Answer(0x00db_a7f0, &[Sample(6)]),
                Answer(0x00d4_8950, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Sample(3)]),
                Set32(Global(0x0126_9b70), Sample(7)),
                Answer(0x00dc_5d30, &[Sample(4)]),
                Answer(0x00dc_5d50, &[Sample(5)]),
                Answer(0x00db_a7f0, &[Sample(6)]),
                Answer(0x00db_a0d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                Set32(Global(0x0126_9b70), Sample(7)),
                Answer(0x00dc_5d30, &[Sample(4)]),
                Answer(0x00dc_5d50, &[Sample(5)]),
                Answer(0x00db_a7f0, &[Sample(6)]),
                Answer(0x00d4_8950, &[Bits(1)]),
                Answer(0x00db_a0d0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpbreakableconstraintdata_update_instance_broken_paths() {
    Diff::new(entry!(
        0x00d4_e020,
        collision_agents::hkpbreakableconstraintdata_update_instance_broken(Ptr, Ptr, u8, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Zero, Sample(3)]),
                Region(1, 0x34),
                Region(0, 0x1e),
                Region(4, 0x20),
                Region(6, 0x11),
                Set32(Member(1, 0x30), At(4)),
                Set16(Member(0, 0x1c), Bits(0x10)),
                Set32(Member(4, 0x1c), At(6)),
                Set8(Member(6, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Sample(3)]),
                Region(1, 0x34),
                Region(0, 0x24),
                Region(4, 0x20),
                Region(6, 0x11),
                Region(9, 0x1c),
                Set32(Member(1, 0x30), At(4)),
                Set16(Member(0, 0x1c), Bits(0x10)),
                Set32(Member(4, 0x1c), At(6)),
                Set8(Member(6, 0x10), Zero),
                Set32(Member(1, 8), At(9)),
                Set16(Member(1, 0x24), Zero),
                Answer(0x00d0_0b40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, Sample(3)]),
                Region(1, 0x34),
                Region(0, 0x1e),
                Region(4, 0x20),
                Region(6, 0x11),
                Region(9, 0x1c),
                Set32(Member(1, 0x30), At(4)),
                Set16(Member(0, 0x1c), Bits(0x10)),
                Set32(Member(4, 0x1c), At(6)),
                Set8(Member(6, 0x10), Bits(0x80)),
                Set32(Member(1, 8), At(9)),
                Set16(Member(1, 0x24), Zero),
                Answer(0x00d0_0bf0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Sample(3)]),
                Region(1, 0x34),
                Region(0, 0x24),
                Region(4, 0x20),
                Region(6, 0x11),
                Region(9, 0x1c),
                Set32(Member(1, 0x30), At(4)),
                Set16(Member(0, 0x1c), Bits(0x10)),
                Set32(Member(4, 0x1c), At(6)),
                Set8(Member(6, 0x10), Bits(0x80)),
                Set32(Member(1, 8), At(9)),
                Set16(Member(1, 0x24), Bits(1)),
                Answer(0x00d8_5fa0, &[Sample(13)]),
                Answer(0x00d0_0b40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, Sample(3)]),
                Region(1, 0x34),
                Region(0, 0x1e),
                Region(4, 0x20),
                Region(6, 0x11),
                Region(9, 0x1c),
                Set32(Member(1, 0x30), At(4)),
                Set16(Member(0, 0x1c), Bits(0x10)),
                Set32(Member(4, 0x1c), At(6)),
                Set8(Member(6, 0x10), Bits(0x80)),
                Set32(Member(1, 8), At(9)),
                Set16(Member(1, 0x24), Bits(1)),
                Answer(0x00d8_6050, &[Sample(15)]),
                Answer(0x00d0_0bf0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_geometry_utility_create_convex_geometry_paths() {
    Diff::new(entry!(
        0x00d5_a5e0,
        collision_agents::hk_geometry_utility_create_convex_geometry(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d7_6ca0, &[Sample(2)]),
                Answer(0x00d7_4d40, &[Sample(3)]),
                Answer(0x00d7_7200, &[Zero]),
                Answer(0x00d7_6410, &[Sample(5)]),
                Answer(0x00d7_6940, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d7_6ca0, &[Sample(2)]),
                Answer(0x00d7_4d40, &[Sample(3)]),
                Answer(0x00d7_7200, &[Bits(u32::MAX)]),
                Answer(0x00d7_6940, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_process_is_ok_paths() {
    Diff::new(entry!(0x00d6_11e0, collision_agents::hk_process_is_ok(u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(2, 1),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x00d6_07e0, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_fixed_rigid_motion_get_position_and_velocities_paths() {
    Diff::new(entry!(
        0x00d1_e190,
        collision_agents::hkp_fixed_rigid_motion_get_position_and_velocities(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xf0),
            Answer(0x00c8_6660, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpboxmotion_construct_paths() {
    Diff::new(entry!(0x00d1_e690, collision_agents::hkpboxmotion_construct(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd0),
                Set32(Global(0x0101_2068), Sample(4)),
                Answer(0x00c8_6530, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkadetectragdollpenetration_construct_paths() {
    Diff::new(
        entry!(0x00d1_f9f0, collision_agents::hkadetectragdollpenetration_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x30)]], false)
    .run()
    .assert_same();
}

#[test]
fn hk_sampled_height_field_shape_cast_ray_impl_paths() {
    Diff::new(entry!(0x00d2_6080, collision_agents::hk_sampled_height_field_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), At(3)]), Region(3,0x14), Region(1,1), Answer(0x00d2_4b50, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn hkp_multi_sphere_shape_cast_ray_impl_paths() {
    Diff::new(entry!(0x00d2_ab90, collision_agents::hkp_multi_sphere_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,0x14), Region(1,1), Answer(0x00d2_a960, &[Sample(5)]), Answer(0x00d2_a610, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn hk_liquid_action_hk_liquid_action_paths() {
    Diff::new(entry!(0x00d2_c910, collision_agents::hk_liquid_action_hk_liquid_action(u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x30),
                Set32(Global(0x0101_1d78), Sample(4)),
                Answer(0x00d2_b260, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpbvtreestreamagent_construct_paths() {
    Diff::new(
        entry!(0x00d2_def0, collision_agents::hkpbvtreestreamagent_construct(Ptr, u32, u32, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
            Region(0, 0x3c),
            Region(3, 4),
            Answer(0x00da_4430, &[Sample(21)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmoppagent_install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d2_f3f0,
        collision_agents::hkpmoppagent_install_table_and_call(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_15f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_4_paths() {
    Diff::new(entry!(
        0x00d3_1730,
        collision_agents::install_table_and_call_4(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0104_da48), Sample(5)),
            Answer(0x00d3_15d0, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn register_convex_list_agent_paths() {
    Diff::new(entry!(
        0x00d3_31a0,
        collision_agents::register_convex_list_agent(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d3_3140, &[Sample(1)]),
            Answer(0x00cf_bd60, &[Sample(2), Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_convex_list_agent_ctor_paths() {
    Diff::new(
        entry!(0x00d3_3940, collision_agents::hkp_convex_list_agent_ctor(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), At(3), Sample(4)]),
            Region(0, 0x86),
            Region(3, 4),
            Region(1, 0xc),
            Region(2, 0xc),
            Set32(Global(0x0101_2054), Sample(17)),
            Answer(0x00da_cbd0, &[Sample(5)]),
            Answer(0x00cb_22f0, &[Sample(15)]),
            Answer(0x00da_fcd0, &[Sample(16)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d3_4790,
        collision_agents::hkpconvexlistagent_install_table_and_call(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d4_3dc0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_install_table_and_call_2_paths() {
    Diff::new(entry!(
        0x00d3_47d0,
        collision_agents::hkpconvexlistagent_install_table_and_call_2(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Set32(Global(0x0104_da48), Sample(4)),
            Answer(0x00d4_3960, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_install_table_and_call_3_paths() {
    Diff::new(entry!(
        0x00d3_4930,
        collision_agents::hkpconvexlistagent_install_table_and_call_3(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d3_3b90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexlistagent_install_table_and_call_4_paths() {
    Diff::new(entry!(
        0x00d3_4970,
        collision_agents::hkpconvexlistagent_install_table_and_call_4(Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Set32(Global(0x0104_da48), Sample(4)),
            Answer(0x00d3_39d0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_convex_list_get_penetrations_paths() {
    Diff::new(entry!(
        0x00d3_4ac0,
        collision_agents::hkp_symmetric_agent_linear_cast_convex_list_get_penetrations(
            Ptr, Ptr, Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_3c80, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_convex_list_get_closest_points_paths() {
    Diff::new(entry!(
        0x00d3_4b00,
        collision_agents::hkp_symmetric_agent_linear_cast_convex_list_get_closest_points(
            Ptr, Ptr, Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0104_da48), Sample(5)),
            Answer(0x00d3_3b70, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_2_paths() {
    Diff::new(entry!(
        0x00d3_67d0,
        collision_agents::update_frame_bytes_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d3_67b0, &[Sample(1)]),
            Answer(0x00cf_bd60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkplistagent_update_register_agent_paths() {
    Diff::new(entry!(
        0x00d3_6c60,
        collision_agents::hkplistagent_update_register_agent(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d3_6c30, &[Sample(1)]),
            Answer(0x00cf_bbe0, &[Sample(2), Sample(4)]),
            Answer(0x00d3_6bb0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points_paths() {
    Diff::new(entry!(
        0x00d3_6ce0,
        collision_agents::hkp_symmetric_agent_linear_cast_hkp_list_agent_get_closest_points(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0104_da48), Sample(5)),
            Answer(0x00d3_6940, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations_paths() {
    Diff::new(entry!(
        0x00d3_6d20,
        collision_agents::hkp_symmetric_agent_linear_cast_hkp_list_agent_get_penetrations(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_6b00, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmultirayconvexagent_install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d3_7860,
        collision_agents::hkpmultirayconvexagent_install_table_and_call(Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d3_74f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmultirayconvexagent_install_table_and_call_2_paths() {
    Diff::new(entry!(
        0x00d3_78a0,
        collision_agents::hkpmultirayconvexagent_install_table_and_call_2(Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Set32(Global(0x0104_da48), Sample(4)),
            Answer(0x00d3_7280, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points_paths() {
    Diff::new(entry!(
        0x00d3_7b90,
        collision_agents::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_closest_points(
            u32, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0104_da48), Sample(5)),
            Answer(0x00d3_7010, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations_paths() {
    Diff::new(entry!(
        0x00d3_7bd0,
        collision_agents::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_get_penetrations(
            u32, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_7690, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations_paths() {
    Diff::new(entry!(
        0x00d3_cf80,
        collision_agents::hkp_symmetric_agent_linear_cast_sphere_box_agent_get_penetrations(
            u32, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_c590, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpsphereboxagent_destruct_paths() {
    Diff::new(entry!(
        0x00d3_cfc0,
        collision_agents::hkpsphereboxagent_destruct(u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d3_c440, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points_paths() {
    Diff::new(entry!(
        0x00d3_d000,
        collision_agents::hkp_symmetric_agent_linear_cast_sphere_box_agent_get_closest_points(
            u32, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x0104_da48), Sample(5)),
            Answer(0x00d3_c910, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpsphereboxagent_install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d3_d040,
        collision_agents::hkpsphereboxagent_install_table_and_call(u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Set32(Global(0x0104_da48), Sample(4)),
            Answer(0x00d3_cc00, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_3_paths() {
    Diff::new(entry!(
        0x00d3_fd00,
        collision_agents::update_frame_bytes_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d3_fce0, &[Sample(1)]),
            Answer(0x00cf_bbe0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_4_paths() {
    Diff::new(entry!(
        0x00d4_0130,
        collision_agents::update_frame_bytes_4(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d4_00f0, &[Sample(1)]),
            Answer(0x00cf_bd60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_5_paths() {
    Diff::new(entry!(
        0x00d4_0910,
        collision_agents::update_frame_bytes_5(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d4_08e0, &[Sample(1)]),
            Answer(0x00cf_bbe0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_frame_bytes_6_paths() {
    Diff::new(entry!(
        0x00d4_1f00,
        collision_agents::update_frame_bytes_6(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d4_1ec0, &[Sample(3)]),
            Answer(0x00cf_bd60, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_paths() {
    Diff::new(entry!(0x00d4_1fd0, collision_agents::update(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00cf_bbe0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_in_order_paths() {
    Diff::new(entry!(0x00d4_2960, collision_agents::update_in_order(Ptr)))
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
fn hk_serialize_util_detect_format_ov2_paths() {
    Diff::new(
        entry!(0x00d4_9310, collision_agents::hk_serialize_util_detect_format_ov2(u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x00cb_0a60, &[Sample(2)]),
            Answer(0x00d4_8af0, &[Sample(3)]),
            Answer(0x00cb_0c00, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpstorageextendedmeshshape_construct_paths() {
    Diff::new(
        entry!(0x00d4_aef0, collision_agents::hkpstorageextendedmeshshape_construct(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x68)]], false)
    .run()
    .assert_same();
}

#[test]
fn hk_array_construct_2_paths() {
    Diff::new(entry!(0x00d4_bbb0, collision_agents::hk_array_construct_2(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x50)]], false)
        .run()
        .assert_same();
}

#[test]
fn hkp_stiff_spring_constraint_data_construct_paths() {
    Diff::new(entry!(0x00d4_f0f0, collision_agents::hkp_stiff_spring_constraint_data_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x48)]], true)
        .run()
        .assert_same();
}

#[test]
fn hkp_generic_constraint_data_paths() {
    Diff::new(entry!(0x00d5_0c90, collision_agents::hkp_generic_constraint_data(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x58),
                Answer(0x00d2_1ce0, &[Sample(21)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpgenericconstraintdata_update_four_vector_build_paths() {
    Diff::new(entry!(
        0x00d5_1060,
        collision_agents::hkpgenericconstraintdata_update_four_vector_build(
            Ptr, Ptr, Ptr, Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), At(3), Sample(4), Sample(5)]),
            Region(0, 4),
            Region(6, 0xc),
            Region(1, 4),
            Region(11, 8),
            Region(3, 0xbc),
            Set32(Member(0, 0), At(6)),
            Set32(Global(0x0101_6248), Sample(9)),
            Set32(Member(1, 0), At(11)),
            Answer(0x00dc_fec0, &[Sample(10)]),
            Answer(0x00d6_cb30, &[Sample(14)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn set_angular_friction_w_paths() {
    Diff::new(entry!(
        0x00d5_1390,
        collision_agents::set_angular_friction_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), At(3), At(4), Sample(5)]),
            Region(4, 0x68),
            Region(0, 4),
            Region(7, 8),
            Region(1, 4),
            Region(9, 4),
            Region(3, 0xbc),
            Set32(Member(0, 0), At(7)),
            Set32(Member(1, 0), At(9)),
            Answer(0x00dc_efb0, &[Sample(12)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_constraint_construction_kit_begin_paths() {
    Diff::new(entry!(
        0x00d5_1720,
        collision_agents::hkp_constraint_construction_kit_begin(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1a),
            Answer(0x00d5_04f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_hinge_limits_data_construct_paths() {
    Diff::new(entry!(0x00d5_2fc0, collision_agents::hkp_hinge_limits_data_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x93),
                Set32(Global(0x0106_b648), Sample(33)),
                Set32(Global(0x0102_b3c8), Sample(36)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpmoppbvtreeshape_construct_paths() {
    Diff::new(
        entry!(0x00d5_4490, collision_agents::hkpmoppbvtreeshape_construct(Ptr, u32, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0x30),
            Region(2, 0x28),
            Answer(0x00c9_0510, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_2_paths() {
    Diff::new(entry!(
        0x00d5_54c0,
        collision_agents::initialize_count_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x90)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpextendedmeshshape_initialize_count_paths() {
    Diff::new(entry!(
        0x00d5_7090,
        collision_agents::hkpextendedmeshshape_initialize_count(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x60), Region(0, 0x60)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpextendedmeshshape_initialize_count_2_paths() {
    Diff::new(entry!(
        0x00d5_70d0,
        collision_agents::hkpextendedmeshshape_initialize_count_2(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x40), Region(0, 0x40)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_solver_allocator_hk_solver_allocator_paths() {
    Diff::new(
        entry!(0x00d5_e900, collision_agents::hk_solver_allocator_hk_solver_allocator(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x24),
            Answer(0x00cf_6da0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_stride_paths() {
    Diff::new(entry!(0x00d1_bb40, collision_agents::get_stride(Ptr, u16) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Zero]), Region(0, 4)]], false)
        .run()
        .assert_same();
}

#[test]
fn hkp_triangle_shape_get_num_collision_spheres_impl_paths() {
    Diff::new(
        entry!(0x00d1_ff10, collision_agents::hkp_triangle_shape_get_num_collision_spheres_impl(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Set8(Member(0, 0x17), Bits(0xfd)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_thread_memory_get_cached_size_unchecked_paths() {
    Diff::new(entry!(0x00d2_c350, collision_agents::hk_thread_memory_get_cached_size_unchecked(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd8)]], false)
        .run()
        .assert_same();
}

#[test]
fn query_obb_2_paths() {
    Diff::new(entry!(
        0x00d5_4350,
        collision_agents::query_obb_2(Ptr, u32, u32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x18),
            Answer(0x00dd_1bf0, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}
