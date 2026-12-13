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

use engine_typed::havok::{vehicle_meshes, HAVOK};

#[test]
fn destroy_convex_piece_stream_data_paths() {
    Diff::new(entry!(
        0x00df_fca0,
        vehicle_meshes::destroy_convex_piece_stream_data(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(0, 0x2c),
            Region(2, 4),
            Region(7, 0x14),
            Region(13, 0x14),
            Set32(Member(1, 0x10), At(2)),
            Set32(Member(0, 0x28), Zero),
            Set32(Member(7, 0x10), Zero),
            Set32(Member(0, 0x1c), Bits(0x8000_0000)),
            Set32(Member(13, 0x10), Zero),
            Set32(Member(0, 0x10), Bits(0x8000_0000)),
            Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
            Slot(2, 0x10, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpconvexverticesconnectivityclass_destruct_paths() {
    Diff::new(entry!(
        0x00e0_0dd0,
        vehicle_meshes::hkpconvexverticesconnectivityclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_sparsely_animated_string_destructor_paths() {
    Diff::new(entry!(
        0x00e0_1900,
        vehicle_meshes::hkx_sparsely_animated_string_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(2, 4),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
                Slot(8, 0x10, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
                Slot(8, 0x10, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Bits(0x3438_0000)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_skin_binding_destructor_paths() {
    Diff::new(entry!(
        0x00e0_1b30,
        vehicle_meshes::hkx_skin_binding_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Answer(0x00cb_0c00, &[Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 8), Bits(0x0100_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(14)]),
                Answer(0x00c9_05b0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_material_shader_destructor_paths() {
    Diff::new(entry!(
        0x00e0_21d0,
        vehicle_meshes::hkx_material_shader_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x24), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00cb_0c00, &[Sample(7), Sample(8), Sample(9), Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x28),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(7), Sample(8), Sample(9), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_object_resource_destructor_paths() {
    Diff::new(entry!(
        0x00e0_4f80,
        vehicle_meshes::hk_object_resource_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 1),
                Set32(Member(0, 0xc), Bits(1)),
                Set8(Member(3, 0), Bits(1)),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00d4_6d80, &[At(3)]),
                Answer(0x00c9_05b0, &[Sample(6), Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c9_05b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 1),
                Region(7, 4),
                Region(11, 0x14),
                Region(12, 4),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set8(Member(3, 0), Zero),
                Set32(Member(0, 0x14), At(7)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00d4_6d80, &[At(3)]),
                Answer(0x00d4_6d40, &[Sample(8)]),
                Slot(7, 0x14, &[Sample(9)]),
                Answer(0x00d4_70d0, &[Sample(10)]),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 8, &[Sample(13)]),
                Answer(0x00c9_05b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 1),
                Region(11, 0x14),
                Region(12, 4),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set8(Member(3, 0), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00d4_6d80, &[At(3)]),
                Answer(0x00d4_70d0, &[Sample(10)]),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 8, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 1),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set8(Member(3, 0), Bits(0x80)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00d4_6d80, &[At(3)]),
                Answer(0x00c9_05b0, &[Sample(6), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_object_resource_get_contents_pointer_paths() {
    Diff::new(
        entry!(0x00e0_5030, vehicle_meshes::hk_object_resource_get_contents_pointer(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(8, 1),
                Set32(Member(0, 0x10), At(3)),
                Set8(Member(8, 0), Bits(1)),
                Answer(0x00d4_6d40, &[Sample(5)]),
                Slot(3, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0xc)],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2)]),
                Region(0, 0x14),
                Region(3, 4),
                Region(8, 1),
                Set32(Member(0, 0x10), At(3)),
                Set8(Member(8, 0), Zero),
                Answer(0x00d4_6d40, &[Sample(5)]),
                Slot(3, 0x10, &[Sample(6), Sample(7)]),
                Answer(0x00d4_6d80, &[At(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultsplitter_initialize_paths() {
    Diff::new(entry!(0x00e0_9f80, vehicle_meshes::hkpmoppdefaultsplitter_initialize(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 0x38),
                Region(3, 0x64),
                Region(2, 8),
                Region(18, 4),
                Set32(Member(0, 0x18), At(3)),
                Set32(Member(0, 0x28), At(18)),
                Answer(0x00e0_98b0, &[Sample(17)]),
                Slot(18, 0x1c, &[Sample(21), Sample(22), Sample(23)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_install_table_and_call_paths() {
    Diff::new(
        entry!(0x00e1_20e0, vehicle_meshes::hkgpmesh_install_table_and_call(Ptr, Ptr, f32, u8) -> u8),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
            Region(0, 0x3c),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(5)]),
            Answer(0x00d1_d570, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkawaveletcompressedanimation_get_slot_paths() {
    Diff::new(entry!(0x00e2_f910, vehicle_meshes::hkawaveletcompressedanimation_get_slot(u32, u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), At(2), Sample(3)]), Region(0,0x30), Region(2,4), Region(6,4), Set32(Member(2,0),At(6)), Slot(0,0x40, &[Sample(4)]), Slot(6,0x2c, &[Sample(7)]), Slot(6,0x1c, &[Sample(8)]), Slot(6,0x30, &[Sample(9)])]], false).run().assert_same();
}

#[test]
fn collide_wheels_paths() {
    Diff::new(entry!(
        0x00e3_61b0,
        vehicle_meshes::collide_wheels(Ptr, u32, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), At(2), Sample(3)]),
                Region(2, 0x20),
                Region(4, 0x21),
                Set32(Member(2, 0x1c), At(4)),
                Set8(Member(4, 0x20), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Sample(3)]),
                Region(2, 0x20),
                Region(4, 0x21),
                Region(0, 4),
                Region(6, 1),
                Set32(Member(2, 0x1c), At(4)),
                Set8(Member(4, 0x20), Bits(1)),
                Set8(Member(6, 0), Bits(1)),
                Slot(0, 0x40, &[At(6)]),
                Slot(0, 0x44, &[Sample(8)]),
                Slot(0, 0x2c, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Sample(3)]),
                Region(2, 0x20),
                Region(4, 0x21),
                Region(0, 4),
                Region(6, 1),
                Set32(Member(2, 0x1c), At(4)),
                Set8(Member(4, 0x20), Bits(1)),
                Set8(Member(6, 0), Zero),
                Slot(0, 0x40, &[At(6)]),
                Slot(0, 0x48, &[Sample(9)]),
                Slot(0, 0x2c, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2), Sample(3)]),
                Region(2, 0x20),
                Region(4, 0x21),
                Region(0, 4),
                Region(6, 1),
                Region(11, 1),
                Set32(Member(2, 0x1c), At(4)),
                Set8(Member(4, 0x20), Bits(2)),
                Set8(Member(6, 0), Zero),
                Set8(Member(11, 0), Bits(1)),
                Slot(0, 0x40, &[At(6), At(11)]),
                Slot(0, 0x48, &[Sample(9)]),
                Slot(0, 0x2c, &[Sample(10), Sample(15)]),
                Slot(0, 0x44, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_total_num_commands_paths() {
    Diff::new(entry!(0x00e3_6360, vehicle_meshes::get_total_num_commands(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(2)),
                    Slot(0, 0x34, &[Sample(2), Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0004)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpvehicleinstance_initialize_offset_paths() {
    Diff::new(entry!(
        0x00e3_6fa0,
        vehicle_meshes::hkpvehicleinstance_initialize_offset(Ptr, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0xd4),
            Region(3, 0x21),
            Region(2, 0x14),
            Region(14, 4),
            Set32(Member(0, 0x1c), At(3)),
            Set32(Member(0, 0x2c), At(14)),
            Slot(14, 0xc, &[Sample(15)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpvehicleinstance_initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00e3_7020,
        vehicle_meshes::hkpvehicleinstance_initialize_offset_2(Ptr, f32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0xbc),
            Region(6, 4),
            Set32(Member(0, 0x28), At(6)),
            Slot(6, 0xc, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_remove_from_world_paths() {
    Diff::new(entry!(
        0x00e3_7910,
        vehicle_meshes::hkp_vehicle_instance_remove_from_world(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x40),
            Region(1, 4),
            Region(3, 0xc),
            Set32(Member(0, 0x3c), At(1)),
            Set32(Member(0, 0x18), At(3)),
            Slot(1, 0x24, &[Sample(2)]),
            Answer(0x00c9_1620, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_destructor_paths() {
    Diff::new(entry!(
        0x00e3_8bf0,
        vehicle_meshes::hkp_vehicle_instance_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xcc),
                Region(26, 0x14),
                Region(32, 0x14),
                Region(38, 0x14),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Member(0, 0x24), Bits(1)),
                Set32(Member(0, 0x28), Bits(1)),
                Set32(Member(0, 0x2c), Bits(1)),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(26, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(32, 0x10), Zero),
                Set32(Member(0, 0xa8), Bits(0x8000_0000)),
                Set32(Member(38, 0x10), Zero),
                Set32(Member(0, 0x50), Bits(0x8000_0000)),
                Answer(
                    0x00c9_05b0,
                    &[
                        Sample(3),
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
                    ],
                ),
                Answer(0x00c8_5750, &[At(26), At(32), At(38)]),
                Answer(0x00d2_b2b0, &[Sample(44)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xcc),
                Region(26, 0x14),
                Region(32, 0x14),
                Region(38, 0x14),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Member(0, 0x24), Bits(1)),
                Set32(Member(0, 0x28), Bits(1)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x3c), Bits(1)),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(26, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(32, 0x10), Zero),
                Set32(Member(0, 0xa8), Bits(0x8000_0000)),
                Set32(Member(38, 0x10), Zero),
                Set32(Member(0, 0x50), Bits(0x8000_0000)),
                Answer(
                    0x00c9_05b0,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(7),
                        Sample(9),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(19),
                        Sample(21),
                        Sample(23),
                        Sample(25),
                    ],
                ),
                Answer(0x00c8_5750, &[At(26), At(32), At(38)]),
                Answer(0x00d2_b2b0, &[Sample(44)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xcc),
                Region(26, 0x14),
                Region(27, 4),
                Region(32, 0x14),
                Region(38, 0x14),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(26, 0x10), At(27)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(32, 0x10), Zero),
                Set32(Member(0, 0xa8), Bits(0x8000_0000)),
                Set32(Member(38, 0x10), Zero),
                Set32(Member(0, 0x50), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(26), At(32), At(38)]),
                Slot(27, 0x10, &[Sample(31)]),
                Answer(0x00d2_b2b0, &[Sample(44)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xcc),
                Region(26, 0x14),
                Region(27, 4),
                Region(32, 0x14),
                Region(33, 4),
                Region(38, 0x14),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(26, 0x10), At(27)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(32, 0x10), At(33)),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(38, 0x10), Zero),
                Set32(Member(0, 0x50), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(26), At(32), At(38)]),
                Slot(27, 0x10, &[Sample(31)]),
                Slot(33, 0x10, &[Sample(37)]),
                Answer(0x00d2_b2b0, &[Sample(44)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xcc),
                Region(26, 0x14),
                Region(27, 4),
                Region(32, 0x14),
                Region(33, 4),
                Region(38, 0x14),
                Region(39, 4),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(26, 0x10), At(27)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(32, 0x10), At(33)),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(38, 0x10), At(39)),
                Set32(Member(0, 0x50), Zero),
                Answer(0x00c8_5750, &[At(26), At(32), At(38)]),
                Slot(27, 0x10, &[Sample(31)]),
                Slot(33, 0x10, &[Sample(37)]),
                Slot(39, 0x10, &[Sample(43)]),
                Answer(0x00d2_b2b0, &[Sample(44)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_instance_clone_paths() {
    Diff::new(
        entry!(0x00e3_9210, vehicle_meshes::hkp_vehicle_instance_clone(Ptr, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(9, 0xa0),
                Region(0, 0xa0),
                Region(14, 4),
                Region(15, 9),
                Region(18, 4),
                Set32(Member(1, 0), At(3)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 0x3c), At(14)),
                Set32(Member(0, 0x9c), At(18)),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00e3_8b20, &[At(9)]),
                Answer(0x00e3_9480, &[Sample(10)]),
                Slot(14, 0x1c, &[At(15)]),
                Slot(18, 0xc, &[Sample(19)]),
                Answer(
                    0x00c9_0510,
                    &[
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                        Sample(32),
                        Sample(34),
                        Sample(36),
                        Sample(38),
                        Sample(41),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Region(5, 0x14),
                Region(6, 4),
                Region(7, 6),
                Region(9, 0xa0),
                Region(0, 0xa0),
                Region(14, 4),
                Region(15, 9),
                Region(18, 4),
                Set32(Member(1, 0), At(3)),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 0x3c), At(14)),
                Set32(Member(0, 0x9c), At(18)),
                Set32(Member(0, 0x40), Zero),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 4, &[At(7)]),
                Answer(0x00e3_8b20, &[At(9)]),
                Answer(0x00e3_9480, &[Sample(10)]),
                Slot(14, 0x1c, &[At(15)]),
                Slot(18, 0xc, &[Sample(19)]),
                Answer(
                    0x00c9_0510,
                    &[
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                        Sample(32),
                        Sample(34),
                        Sample(36),
                        Sample(38),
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
fn hkx_attribute_holder_destructor_paths() {
    Diff::new(entry!(
        0x00e3_eaa0,
        vehicle_meshes::hkx_attribute_holder_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0020)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00df_d840, &[Sample(6), Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00df_d840, &[Sample(6), Sample(7)]),
                Slot(3, 0x10, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_environment_destructor_paths() {
    Diff::new(entry!(
        0x00e3_f820,
        vehicle_meshes::hkx_environment_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0020)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_0c00, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection_paths() {
    Diff::new(entry!(
        0x00e4_1e70,
        vehicle_meshes::hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection(
            Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Slot(0, 0x34, &[Sample(2)]),
            Answer(0x00cf_24a0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn set_step_paths() {
    Diff::new(entry!(0x00e4_2650, vehicle_meshes::set_step(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(3, 8),
                    Region(4, 4),
                    Region(6, 4),
                    Set32(Member(0, 0xc), Bits(2)),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(3, 4), At(6)),
                    Slot(4, 0x24, &[Sample(5)]),
                    Slot(6, 0x24, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn set_step_2_paths() {
    Diff::new(entry!(0x00e4_2680, vehicle_meshes::set_step_2(Ptr)))
        .family(&HAVOK)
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
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 4),
                    Region(5, 4),
                    Set32(Member(0, 0xc), Bits(2)),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(2, 4), At(5)),
                    Slot(3, 0x28, &[Sample(4)]),
                    Slot(5, 0x28, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_vehicle_driver_input_analog_status_clone_paths() {
    Diff::new(
        entry!(0x00e4_3a60, vehicle_meshes::hkp_vehicle_driver_input_analog_status_clone(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(2, 4),
            Region(3, 0x12),
            Region(0, 0x12),
            Set32(Member(1, 0x10), At(2)),
            Answer(0x00c8_5750, &[At(1)]),
            Slot(2, 4, &[At(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_projectile_gun_destructor_paths() {
    Diff::new(entry!(
        0x00e4_5040,
        vehicle_meshes::hkp_projectile_gun_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0x34), Zero),
                Answer(0x00e4_4eb0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 0x10, &[Sample(8)]),
                Answer(0x00e4_66e0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 0x14),
                Set32(Member(3, 0x10), Bits(0x3434_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Answer(0x00e4_4eb0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00e4_66e0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn write_ulong_array_paths() {
    Diff::new(entry!(
        0x00e0_3300,
        vehicle_meshes::write_ulong_array(Ptr, i32, Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(2), Sample(2), Bits(4)]),
                Answer(0x00d6_0600, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Sample(2), Bits(0x8000_0004)]),
                Region(5, 4),
                Region(0, 8),
                Region(6, 0x10),
                Region(14, 4),
                Set32(Member(5, 0), At(6)),
                Answer(0x00c8_5750, &[At(5), At(14)]),
                Answer(0x00d6_0600, &[Sample(13)]),
            ],
            &[
                Arguments(&[
                    Bits(0x3430_0000),
                    Bits(0x8000_0000),
                    Sample(2),
                    Bits(0x8000_0004),
                ]),
                Region(5, 4),
                Region(14, 4),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Answer(0x00c8_5750, &[At(5), At(14)]),
                Answer(0x00d6_0600, &[Sample(13)]),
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
        0x00e0_6bc0,
        vehicle_meshes::hkpmoppdefaultassembler_invoke_offset(Ptr, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                Region(0, 0x14),
                Answer(0x00e0_69a0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x14),
                Answer(0x00e0_67b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x4000_0000)]),
                Region(0, 0x14),
                Answer(0x00e0_69a0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000)]),
                Region(0, 0x14),
                Answer(0x00e0_6800, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_default_assembler_check_and_add_properties_paths() {
    Diff::new(entry!(
        0x00e0_6d70,
        vehicle_meshes::hkp_mopp_default_assembler_check_and_add_properties(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Answer(0x00e0_67b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x200)]),
                Region(0, 0x14),
                Answer(0x00e0_6800, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0000)]),
                Region(0, 0x14),
                Answer(0x00e0_69a0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_default_assembler_add_jump_paths() {
    Diff::new(entry!(
        0x00e0_6ed0,
        vehicle_meshes::hkp_mopp_default_assembler_add_jump(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xf6ff_9cd9)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 0xc), Bits(0x8120_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x5f44_2439)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 0xc), Bits(0x9f44_304c)),
                Answer(0x00e0_69a0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1f44_303b)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 0xc), Bits(0x1f44_304d)),
                Answer(0x00e0_67b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1f44_303b)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 0xc), Bits(0x1f44_704d)),
                Answer(0x00e0_6800, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1f44_303b)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(2, 0xc), Bits(0x1f45_704d)),
                Answer(0x00e0_6880, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_monitor_stream_color_table_add_color_paths() {
    Diff::new(entry!(
        0x00e0_d980,
        vehicle_meshes::hk_monitor_stream_color_table_add_color(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(4, 0x14),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(0xffff_fff8)),
                Answer(0x00cb_0b80, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(4, 0x14),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(0xffff_fff8)),
                Answer(0x00cb_0b80, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(4, 0x14),
                Region(0, 0x14),
                Region(9, 0x18),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(2)),
                Set32(Member(0, 8), At(9)),
                Answer(0x00cb_0b80, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00cb_0bd0, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgp_mesh_internals_simple_collector_add_leaf_paths() {
    Diff::new(
        entry!(0x00e2_37b0, vehicle_meshes::hkgp_mesh_internals_simple_collector_add_leaf(Ptr, Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(3, 0x14),
                Region(0, 0x10),
                Region(8, 0x14),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), Bits(4)),
                Set32(Member(0, 4), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(3, 0x14),
                Region(0, 0x10),
                Region(8, 0x14),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(4)),
                Set32(Member(0, 4), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_sample_individual_float_tracks_paths() {
    Diff::new(entry!(
        0x00e2_f950,
        vehicle_meshes::hka_wavelet_compressed_animation_sample_individual_float_tracks(
            Ptr, u32, u32, u32, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(2), At(4)]),
                Region(4, 8),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_wavelet_compressed_animation_get_max_size_of_combined_data_chunks_paths() {
    Diff::new(entry!(0x00e2_fb30, vehicle_meshes::hka_wavelet_compressed_animation_get_max_size_of_combined_data_chunks(Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x60), Set32(Member(0,0x58),Bits(1)), Set32(Member(0,0x5c),Bits(0x7fff_ffd4)), Answer(0x00e2_fa60, &[Sample(3)])], &[Arguments(&[At(0)]), Region(0,0x5c), Set32(Member(0,0x58),Zero)], &[Arguments(&[At(0)]), Region(0,0x60), Set32(Member(0,0x58),Bits(2)), Set32(Member(0,0x5c),Bits(0x7fff_ffd4)), Answer(0x00e2_fa60, &[Sample(3), Sample(4), Sample(5)])], &[Arguments(&[At(0)]), Region(0,0x60), Set32(Member(0,0x58),Bits(2)), Set32(Member(0,0x5c),Bits(0x74f8_e400)), Answer(0x00e2_fa60, &[Sample(3), Sample(4), Sample(5)])]], false).run().assert_same();
}

#[test]
fn hka_spline_compressed_animation_get_data_chunks_paths() {
    Diff::new(entry!(
        0x00e3_3350,
        vehicle_meshes::hka_spline_compressed_animation_get_data_chunks(Ptr, u32, f32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 0x21),
                Region(0, 0x7c),
                Region(8, 4),
                Set32(Member(0, 0x44), At(8)),
                Set32(Member(0, 0x2c), Bits(1)),
                Answer(0x00e3_4720, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 0x21),
                Region(0, 0x78),
                Region(8, 8),
                Set32(Member(0, 0x44), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x00e3_4720, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkasplinecompressedanimation_update_static_or_animated_paths() {
    Diff::new(entry!(
        0x00e3_3f10,
        vehicle_meshes::hkasplinecompressedanimation_update_static_or_animated(
            Ptr, f32, u32, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Zero, Sample(4), At(5), At(6)]),
                Region(6, 4),
                Region(5, 4),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(0x80),
                    Sample(4),
                    At(5),
                    At(6),
                ]),
                Region(0, 0x44),
                Region(6, 4),
                Region(5, 4),
                Answer(0x00e3_3a30, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn sample_individual_float_tracks_paths() {
    Diff::new(entry!(
        0x00e3_4a90,
        vehicle_meshes::sample_individual_float_tracks(Ptr, u32, u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(2), At(4)]),
                Region(4, 8),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn delta_animation_block_range_paths() {
    Diff::new(entry!(
        0x00e3_4bb0,
        vehicle_meshes::delta_animation_block_range(Ptr, u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(2), At(3)]),
                Region(0, 0x70),
                Region(3, 9),
                Set32(Member(0, 0x64), Bits(8)),
                Set32(Member(0, 0x6c), Bits(8)),
                Set32(Member(0, 0x44), Bits(8)),
                Set32(Member(0, 0x68), Bits(0xffff_fff7)),
            ],
            &[
                Arguments(&[At(0), Bits(8), Bits(2), At(3)]),
                Region(0, 0x70),
                Region(3, 9),
                Set32(Member(0, 0x64), Bits(0xffff_fff7)),
                Set32(Member(0, 0x6c), Bits(8)),
                Set32(Member(0, 0x44), Bits(8)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn sample_individual_transform_tracks_paths() {
    Diff::new(entry!(
        0x00e3_4d30,
        vehicle_meshes::sample_individual_transform_tracks(Ptr, u32, u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero]),
                Set32(Global(0x0101_2068), Sample(5)),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(2), At(4)]),
                Region(4, 0x60),
                Set32(Global(0x0101_2068), Sample(5)),
                Set32(Global(0x010c_71b0), Sample(7)),
                Set32(Global(0x010c_71b4), Sample(11)),
                Set32(Global(0x010c_71b8), Sample(15)),
                Set32(Global(0x010c_71bc), Sample(19)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn add_to_world_paths() {
    Diff::new(entry!(0x00e3_6870, vehicle_meshes::add_to_world(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0009)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(3, 0x64),
                    Set32(Member(0, 0x14), Bits(2)),
                    Set32(Member(0, 0x10), At(3)),
                    Answer(0x00c9_36a0, &[Sample(5), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn remove_from_world_paths() {
    Diff::new(entry!(0x00e3_68a0, vehicle_meshes::remove_from_world(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0003)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(2, 0x64),
                    Region(3, 0xc),
                    Region(6, 0xc),
                    Set32(Member(0, 0x14), Bits(2)),
                    Set32(Member(0, 0x10), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(2, 0x60), At(6)),
                    Answer(0x00c9_2c70, &[Sample(5), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn set_collision_filter_info_paths() {
    Diff::new(entry!(
        0x00e3_68d0,
        vehicle_meshes::set_collision_filter_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(4, 0x64),
                Set32(Member(0, 0x14), Bits(2)),
                Set32(Member(0, 0x10), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 0x60), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(4, 0x64),
                Region(7, 0x30),
                Set32(Member(0, 0x14), Bits(2)),
                Set32(Member(0, 0x10), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 0x60), At(7)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkxenvironment_update_string_ptr_destruct_paths() {
    Diff::new(entry!(
        0x00e3_f370,
        vehicle_meshes::hkxenvironment_update_string_ptr_destruct(Ptr)
    ))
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
                Set32(Member(0, 0xc), Bits(2)),
                Answer(0x00cb_0c00, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_num_data_chunks_paths() {
    Diff::new(entry!(0x00e3_f950, vehicle_meshes::get_num_data_chunks(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x10), Bits(0x8000_0001)),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x14), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpprojectilegun_invoke_world_remove_entity_paths() {
    Diff::new(entry!(
        0x00e4_4cc0,
        vehicle_meshes::hkpprojectilegun_invoke_world_remove_entity(Ptr)
    ))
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
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Set8(Member(0, 0xc), Zero),
                Answer(0x00c9_1620, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Set8(Member(0, 0xc), Bits(4)),
                Answer(0x00c9_1620, &[Sample(3)]),
                Answer(0x00c9_c140, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_step_paths() {
    Diff::new(entry!(0x00e4_55f0, vehicle_meshes::get_step(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Zero, Bits(1)]),
                    Region(0, 0x31),
                    Region(1, 1),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0xfec5_d622), Bits(1)]),
                    Region(0, 0xb4),
                    Region(1, 1),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_release_item_paths() {
    Diff::new(entry!(
        0x00e4_6880,
        vehicle_meshes::invoke_release_item(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x00e4_6820, &[Sample(2)]),
                Answer(0x00c9_c670, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x30), Bits(1)]),
                Answer(0x00e4_6820, &[Sample(2)]),
                Answer(0x00c9_c670, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_linear_parametric_curve_transform_points_paths() {
    Diff::new(entry!(
        0x00e4_7e50,
        vehicle_meshes::hkp_linear_parametric_curve_transform_points(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Bits(2)),
                Answer(0x00c7_f640, &[Sample(4), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_kd_tree_cpu_broadphase_bundle_cast_collector_get_hit_fractions_paths() {
    Diff::new(entry!(
        0x00e4_dd90,
        vehicle_meshes::hk_kd_tree_cpu_broadphase_bundle_cast_collector_get_hit_fractions(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 0xc8),
                Region(3, 0x134),
                Region(1, 0x10),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0xc4), At(3)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn calc_dynamic_stats_paths() {
    Diff::new(entry!(
        0x00e4_e610,
        vehicle_meshes::calc_dynamic_stats(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Zero, At(4)]),
                Region(4, 0x2c),
                Answer(0x00e4_e570, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(2), At(4)]),
                Region(4, 0x2c),
                Region(1, 4),
                Set16(Member(1, 0), Zero),
                Set16(Member(1, 2), Bits(1)),
                Answer(0x00e4_e570, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop_paths() {
    Diff::new(entry!(
        0x00e6_5040,
        vehicle_meshes::hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(Ptr, u8, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xad),
                Region(3, 0x6e),
                Set32(Member(0, 0x40), At(3)),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xad),
                Region(3, 0x6e),
                Set32(Member(0, 0x40), At(3)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_15_paths() {
    Diff::new(entry!(0x00df_e5e0, vehicle_meshes::construct_15() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0), Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_16_paths() {
    Diff::new(entry!(0x00df_e9b0, vehicle_meshes::construct_16() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_17_paths() {
    Diff::new(entry!(0x00df_ef90, vehicle_meshes::construct_17() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_18_paths() {
    Diff::new(entry!(0x00df_f130, vehicle_meshes::construct_18() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_19_paths() {
    Diff::new(entry!(0x00df_f220, vehicle_meshes::construct_19() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_20_paths() {
    Diff::new(entry!(0x00df_f2b0, vehicle_meshes::construct_20() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_21_paths() {
    Diff::new(entry!(0x00df_f380, vehicle_meshes::construct_21() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_22_paths() {
    Diff::new(entry!(0x00df_f9f0, vehicle_meshes::construct_22() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_23_paths() {
    Diff::new(entry!(0x00df_fc20, vehicle_meshes::construct_23() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_24_paths() {
    Diff::new(entry!(0x00e0_01f0, vehicle_meshes::construct_24() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_25_paths() {
    Diff::new(entry!(0x00e0_0290, vehicle_meshes::construct_25() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_26_paths() {
    Diff::new(entry!(0x00e0_1490, vehicle_meshes::construct_26() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_27_paths() {
    Diff::new(entry!(0x00e0_1710, vehicle_meshes::construct_27() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0), Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_28_paths() {
    Diff::new(entry!(0x00e0_1830, vehicle_meshes::construct_28() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x00cb_0a70, &[Sample(0), Sample(1), Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_29_paths() {
    Diff::new(entry!(0x00e0_1c60, vehicle_meshes::construct_29() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0), Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_30_paths() {
    Diff::new(entry!(0x00e0_1d10, vehicle_meshes::construct_30() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_31_paths() {
    Diff::new(entry!(0x00e0_1eb0, vehicle_meshes::construct_31() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0), Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_32_paths() {
    Diff::new(entry!(0x00e0_2180, vehicle_meshes::construct_32() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x00cb_0a70, &[Sample(0), Sample(1), Sample(2), Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_33_paths() {
    Diff::new(entry!(0x00e0_22a0, vehicle_meshes::construct_33() -> u32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00cb_0a70, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn copy_object_paths() {
    Diff::new(
        entry!(0x00e0_4920, vehicle_meshes::copy_object(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0x15),
            Region(12, 1),
            Answer(0x00d6_0830, &[Sample(7)]),
            Answer(0x00e0_36b0, &[Sample(8)]),
            Answer(0x00e0_3360, &[Sample(9), Sample(11)]),
            Answer(0x00e0_3ea0, &[Sample(10)]),
            Answer(0x00d6_07e0, &[At(12)]),
            Answer(0x00d6_0590, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_9_paths() {
    Diff::new(entry!(0x00e0_5de0, vehicle_meshes::initialize_count_9(Ptr)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
}

#[test]
fn hkp_mopp_default_splitter_constructor_paths() {
    Diff::new(
        entry!(0x00e0_9ba0, vehicle_meshes::hkp_mopp_default_splitter_constructor(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], false)
    .run()
    .assert_same();
}

#[test]
fn hkpmoppdefaultsplitter_initialize_offset_paths() {
    Diff::new(
        entry!(0x00e0_a020, vehicle_meshes::hkpmoppdefaultsplitter_initialize_offset(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Region(1, 0x78),
            Set32(Member(0, 0x10), At(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn save_to_tga_paths() {
    Diff::new(entry!(0x00e0_c150, vehicle_meshes::save_to_tga(u32, u32, u32, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00cb_1280, &[Sample(4)]),
                Answer(0x00cc_0470, &[Sample(5), Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_update_in_order_paths() {
    Diff::new(entry!(
        0x00e1_1ba0,
        vehicle_meshes::hkgpmesh_update_in_order(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x0126_8370), Sample(2)),
            Set32(Global(0x0126_8374), Sample(3)),
            Set32(Global(0x0126_8378), Sample(4)),
            Set32(Global(0x0126_837c), Sample(5)),
            Set32(Global(0x0126_8380), Sample(6)),
            Set32(Global(0x0126_8384), Sample(7)),
            Set32(Global(0x0126_8388), Sample(8)),
            Set32(Global(0x0126_838c), Sample(9)),
            Set32(Global(0x0126_8390), Sample(10)),
            Set32(Global(0x0126_8394), Sample(11)),
            Set32(Global(0x0126_8398), Sample(12)),
            Set32(Global(0x0126_839c), Sample(13)),
            Set32(Global(0x0126_83a0), Sample(14)),
            Set32(Global(0x0126_83a4), Sample(15)),
            Set32(Global(0x0126_83a8), Sample(16)),
            Set32(Global(0x0126_83ac), Sample(17)),
            Answer(0x00cb_2d90, &[Sample(18)]),
            Answer(0x00e1_1a90, &[Sample(19)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_update_frame_bytes_paths() {
    Diff::new(
        entry!(0x00e1_9cf0, vehicle_meshes::hkgpmesh_update_frame_bytes(Ptr, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Region(4, 0x34),
            Answer(0x00e2_41a0, &[At(4)]),
            Answer(0x00e1_1710, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mesh_append_from_convex_hull_paths() {
    Diff::new(entry!(
        0x00e1_d900,
        vehicle_meshes::mesh_append_from_convex_hull(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d7_6410, &[Sample(2)]),
            Answer(0x00e1_ce10, &[Sample(3)]),
            Answer(0x00cc_e530, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkgpmesh_initialize_count_paths() {
    Diff::new(entry!(0x00e2_2ec0, vehicle_meshes::hkgpmesh_initialize_count(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x48), Region(0, 0x48)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_initialize_count_2_paths() {
    Diff::new(entry!(0x00e2_2f20, vehicle_meshes::hkgpmesh_initialize_count_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x44), Region(0, 0x44)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkgpmesh_initialize_count_3_paths() {
    Diff::new(entry!(0x00e2_3080, vehicle_meshes::hkgpmesh_initialize_count_3(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x24), Region(0, 0x24)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpvehicleinstance_update_offset_paths() {
    Diff::new(entry!(
        0x00e3_8080,
        vehicle_meshes::hkpvehicleinstance_update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x10),
            Region(0, 0x20),
            Answer(0x00e5_9a40, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_count_paths() {
    Diff::new(entry!(0x00e3_9e50, vehicle_meshes::clear_count(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], false)
        .run()
        .assert_same();
}

#[test]
fn update_2_paths() {
    Diff::new(entry!(0x00e3_b630, vehicle_meshes::update_2(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Answer(0x00cb_2d90, &[Sample(14)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_shape_collection_construct_paths() {
    Diff::new(entry!(0x00e3_dae0, vehicle_meshes::hkp_shape_collection_construct(Ptr, f32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xf0),
                Set32(Global(0x0101_2068), Sample(10)),
                Answer(0x00d2_1410, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkxvertexbuffer_clear_offset_paths() {
    Diff::new(entry!(
        0x00e3_e220,
        vehicle_meshes::hkxvertexbuffer_clear_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x54)]], false)
    .run()
    .assert_same();
}

#[test]
fn construct_34_paths() {
    Diff::new(entry!(0x00e4_5530, vehicle_meshes::construct_34(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Answer(0x00cb_fba0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn clear_count_2_paths() {
    Diff::new(entry!(0x00e4_6e80, vehicle_meshes::clear_count_2(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn hkp_default_world_memory_watch_dog_reduce_constraints_in_island_paths() {
    Diff::new(entry!(
        0x00e4_8270,
        vehicle_meshes::hkp_default_world_memory_watch_dog_reduce_constraints_in_island(
            Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 0x4c),
            Region(3, 4),
            Set32(Member(1, 0x48), At(3)),
            Answer(0x00c9_1620, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkx_scene_hkx_scene_paths() {
    Diff::new(entry!(0x00e4_a6a0, vehicle_meshes::hkx_scene_hkx_scene(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb0),
                Region(31, 0x30),
                Answer(0x00cb_0a60, &[Sample(3), Sample(4)]),
                Answer(0x00cd_4b50, &[At(31)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpcpukdtreeraycastjob_construct_paths() {
    Diff::new(entry!(0x00e4_dde0, vehicle_meshes::hkpcpukdtreeraycastjob_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x90)]], false)
        .run()
        .assert_same();
}

#[test]
fn signedquaternion_initialize_count_paths() {
    Diff::new(entry!(
        0x00e5_2860,
        vehicle_meshes::signedquaternion_initialize_count(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn signedquaternion_initialize_count_2_paths() {
    Diff::new(entry!(
        0x00e5_2ef0,
        vehicle_meshes::signedquaternion_initialize_count_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 0x10)]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_10_paths() {
    Diff::new(entry!(0x00e5_3180, vehicle_meshes::initialize_count_10(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x10)]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_insert_pointer_paths() {
    Diff::new(entry!(
        0x00e5_c460,
        vehicle_meshes::update_insert_pointer(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 0x14),
            Answer(0x00c8_5750, &[At(2)]),
            Answer(0x00d1_0710, &[Sample(4)]),
            Answer(0x00c9_0510, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_step_paths() {
    Diff::new(entry!(
        0x00e6_06c0,
        vehicle_meshes::initialize_step(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x1c),
            Region(2, 0x10),
            Region(1, 0x10),
            Set32(Member(0, 0x18), At(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkasplinecompressedanimationctor_get_stride_paths() {
    Diff::new(
        entry!(0x00e3_0f40, vehicle_meshes::hkasplinecompressedanimationctor_get_stride(u8, u8) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0), Zero])]], false)
    .run()
    .assert_same();
}

#[test]
fn query_frame_bytes_paths() {
    Diff::new(entry!(0x00e5_4b20, vehicle_meshes::query_frame_bytes(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00e5_32b0, &[Sample(2)]),
                Answer(0x00e5_4ae0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_frame_bytes_2_paths() {
    Diff::new(entry!(0x00e5_4ba0, vehicle_meshes::query_frame_bytes_2(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00e5_32b0, &[Sample(2)]),
                Answer(0x00e5_4ae0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}
