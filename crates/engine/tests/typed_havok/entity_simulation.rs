//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};

use super::snapshot;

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

use engine_typed::havok::{entity_simulation, HAVOK};

#[test]
fn bhkworld_update_sp_world_object_paths() {
    Diff::new(entry!(
        0x00c6_7260,
        entity_simulation::bhkworld_update_sp_world_object(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(5, 1),
                Region(1, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), Bits(1)),
                Set8(Member(5, 0), Bits(1)),
                Slot(2, 0x40, &[At(3)]),
                Answer(0x00c9_bff0, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(1, 5),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), Zero),
                Slot(2, 0x40, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(5, 1),
                Region(1, 5),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), Bits(0x8000_0000)),
                Set8(Member(5, 0), Zero),
                Slot(2, 0x40, &[At(3)]),
                Answer(0x00c9_bff0, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_get_frame_bytes_paths() {
    Diff::new(
        entry!(0x00c7_47b0, entity_simulation::bhkragdollcontroller_get_frame_bytes(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0xb4, &[Bits(1)])],
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0xb4, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_update_offset_paths() {
    Diff::new(entry!(
        0x00c7_6180,
        entity_simulation::bhkragdollcontroller_update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Slot(0, 4, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(7)]),
                Answer(0x00c7_49f0, &[Sample(8)]),
                Slot(0, 8, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hka_skeleton_destruct_paths() {
    Diff::new(entry!(
        0x00c7_dc40,
        entity_simulation::hka_skeleton_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x40), Bits(0x8000_0000)),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Bits(0x0001_0000)),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(6), Sample(8)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Bits(0x8000_0000)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(0x8000_0001)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(29), Sample(30), Sample(39)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(
                    0x00cb_0c00,
                    &[Sample(15), Sample(16), Sample(29), Sample(30), Sample(39)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(19, 0x14),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(
                    0x00cb_0c00,
                    &[Sample(15), Sample(16), Sample(29), Sample(30), Sample(39)],
                ),
                Slot(12, 0x10, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(2)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(
                    0x00cb_0c00,
                    &[Sample(15), Sample(16), Sample(29), Sample(30), Sample(39)],
                ),
                Slot(12, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0002)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(15), Sample(16), Sample(39)]),
                Slot(12, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(26, 4),
                Region(33, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(25, 0x10), At(26)),
                Set32(Member(0, 0x1c), Bits(0x8000_0002)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(33, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(15), Sample(16), Sample(39)]),
                Slot(12, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
                Slot(26, 0x10, &[Sample(32)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x48),
                Region(4, 0xc),
                Region(2, 4),
                Region(11, 0x14),
                Region(12, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(26, 4),
                Region(33, 0x14),
                Region(34, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x40), Bits(2)),
                Set32(Member(0, 0x3c), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 8), Bits(0x2000)),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x34), Bits(2)),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(25, 0x10), At(26)),
                Set32(Member(0, 0x1c), Bits(0x8000_0002)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(33, 0x10), At(34)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(1), At(11), At(19), At(25), At(33)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Slot(2, 0x10, &[Sample(10)]),
                Answer(0x00cb_0c00, &[Sample(15), Sample(16), Sample(39)]),
                Slot(12, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
                Slot(26, 0x10, &[Sample(32)]),
                Slot(34, 0x10, &[Sample(38)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkmemoryrouter_get_offset_paths() {
    Diff::new(entry!(0x00c8_56f0, entity_simulation::hkmemoryrouter_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 4),
                Region(3, 4),
                Region(5, 4),
                Region(7, 4),
                Region(9, 4),
                Set32(Member(0, 0x14), At(1)),
                Set32(Member(0, 0x1c), At(3)),
                Set32(Member(0, 0x10), At(5)),
                Set32(Member(0, 0x18), At(7)),
                Set32(Member(0, 0xc), At(9)),
                Slot(1, 0x30, &[Sample(2)]),
                Slot(3, 0x30, &[Sample(4)]),
                Slot(5, 0x30, &[Sample(6)]),
                Slot(7, 0x30, &[Sample(8)]),
                Slot(9, 0x30, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhk_list_shape_load_binary_paths() {
    Diff::new(entry!(
        0x00c8_b1d0,
        entity_simulation::bhk_list_shape_load_binary(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 0x1e6),
                Set8(Member(1, 0x1e5), Zero),
                Answer(0x00a6_4670, &[Sample(2)]),
                Answer(0x00c8_4d00, &[Sample(3)]),
                Slot(0, 0xb4, &[Sample(4)]),
                Slot(0, 0xa8, &[Sample(6)]),
                Answer(0x00cf_0930, &[Sample(7), Sample(8)]),
                Answer(0x00cf_10f0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 0x1e6),
                Set8(Member(1, 0x1e5), Bits(1)),
                Answer(0x00a6_4670, &[Sample(2)]),
                Answer(0x00c8_4d00, &[Sample(3)]),
                Slot(0, 0xb4, &[Sample(4)]),
                Answer(0x00cf_10f0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_create_display_geometry_paths() {
    Diff::new(entry!(0x00c8_d2f0, entity_simulation::bhk_rigid_body_create_display_geometry(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00c8_5d70, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Global(0x0105_0c48), Sample(5)),
                    Answer(0x00c8_5d70, &[Bits(1)]),
                    Slot(0, 0xec, &[Sample(3)]),
                    Answer(0x0045_8620, &[Sample(4)]),
                    Answer(0x00c5_9200, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(6, 0x64),
                    Region(2, 4),
                    Set32(Global(0x0105_0c48), Sample(5)),
                    Answer(0x00c8_5d70, &[At(2)]),
                    Slot(0, 0xec, &[Sample(3)]),
                    Answer(0x0045_8620, &[Sample(4)]),
                    Answer(0x00c5_9200, &[At(6)]),
                    Slot(2, 0xdc, &[Sample(10)]),
                ],
            ],
            true,
        )
        .goes_by_address(&[0x00c5_9200])
.run()
        .assert_same();
}

#[test]
fn bhk_rigid_body_set_havok_assert_state_paths() {
    Diff::new(entry!(
        0x00c8_d440,
        entity_simulation::bhk_rigid_body_set_havok_assert_state(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 4),
            Set32(Global(0x0126_8360), At(2)),
            Slot(2, 0x10, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_entity_set_cached_shape_data_paths() {
    Diff::new(entry!(
        0x00c9_c040,
        entity_simulation::hkp_entity_set_cached_shape_data(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Bits(1)),
                Answer(0x00d0_1a80, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0x58),
                Region(2, 0x10),
                Region(1, 0x84),
                Region(6, 0x124),
                Set32(Member(0, 0x54), Zero),
                Set32(Member(2, 0xc), Bits(4)),
                Set32(Member(1, 0x80), At(6)),
                Set32(Member(6, 0x120), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0xe9),
                Region(2, 0x10),
                Region(1, 0x84),
                Region(6, 0x124),
                Region(8, 4),
                Set32(Member(0, 0x54), Zero),
                Set32(Member(2, 0xc), Bits(4)),
                Set32(Member(1, 0x80), At(6)),
                Set32(Member(6, 0x120), Bits(0x80)),
                Set8(Member(0, 0xe8), Bits(4)),
                Slot(2, 0x10, &[At(8)]),
                Slot(8, 4, &[Sample(10)]),
                Answer(0x00d0_1ae0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0xe9),
                Region(2, 0x10),
                Region(1, 0x84),
                Region(6, 0x124),
                Region(8, 4),
                Set32(Member(0, 0x54), Zero),
                Set32(Member(2, 0xc), Bits(4)),
                Set32(Member(1, 0x80), At(6)),
                Set32(Member(6, 0x120), Bits(0x80)),
                Set8(Member(0, 0xe8), Bits(5)),
                Slot(2, 0x10, &[At(8)]),
                Slot(8, 4, &[Sample(10)]),
                Answer(0x00d0_1ae0, &[Sample(11)]),
                Answer(0x00c9_bfa0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0xe9),
                Region(2, 0x10),
                Region(1, 0x84),
                Region(6, 0x124),
                Region(8, 4),
                Set32(Member(0, 0x54), Zero),
                Set32(Member(2, 0xc), Bits(4)),
                Set32(Member(1, 0x80), At(6)),
                Set32(Member(6, 0x120), Bits(0x80)),
                Set8(Member(0, 0xe8), Bits(0x85)),
                Slot(2, 0x10, &[At(8)]),
                Slot(8, 4, &[Sample(10)]),
                Answer(0x00d0_1ae0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0xe9),
                Region(2, 0x10),
                Region(1, 0x84),
                Region(6, 0x124),
                Set32(Member(0, 0x54), Zero),
                Set32(Member(2, 0xc), Bits(4)),
                Set32(Member(1, 0x80), At(6)),
                Set32(Member(6, 0x120), Bits(0x100)),
                Set8(Member(0, 0xe8), Bits(4)),
                Slot(2, 0x10, &[Bits(0x3438_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_entity_destruct_paths() {
    Diff::new(entry!(
        0x00c9_cf60,
        entity_simulation::hkp_entity_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(1, 4),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), At(1)),
                Set32(Member(0, 0x214), Zero),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Bits(0x8000)),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00c9_c140, &[Sample(3)]),
                Slot(1, 0, &[Sample(4)]),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c8_5750, &[At(24), At(30)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Zero),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Bits(0x8000)),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c8_5750, &[At(24), At(30)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Bits(0x8000)),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Bits(1)),
                Set16(Member(0, 0x20e), Bits(0x8000)),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Answer(0x00c9_05b0, &[Sample(12)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(15, 0x14),
                Region(16, 4),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set32(Member(15, 0x10), At(16)),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(15), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Slot(16, 8, &[Sample(17)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(15, 0x14),
                Region(16, 4),
                Region(20, 0x14),
                Region(21, 4),
                Region(24, 0x14),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set32(Member(15, 0x10), At(16)),
                Set16(Member(0, 0x206), Zero),
                Set32(Member(20, 0x10), At(21)),
                Set32(Member(24, 0x10), Zero),
                Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(15), At(20), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Slot(16, 8, &[Sample(17)]),
                Slot(21, 8, &[Sample(22)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(15, 0x14),
                Region(16, 4),
                Region(20, 0x14),
                Region(21, 4),
                Region(24, 0x14),
                Region(25, 4),
                Region(30, 0x14),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set32(Member(15, 0x10), At(16)),
                Set16(Member(0, 0x206), Zero),
                Set32(Member(20, 0x10), At(21)),
                Set32(Member(24, 0x10), At(25)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(30, 0x10), Zero),
                Set32(Member(0, 0xbc), Bits(0x8000_0000)),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(15), At(20), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Slot(16, 8, &[Sample(17)]),
                Slot(21, 8, &[Sample(22)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Slot(25, 0x10, &[Sample(29)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(15, 0x14),
                Region(16, 4),
                Region(20, 0x14),
                Region(21, 4),
                Region(24, 0x14),
                Region(25, 4),
                Region(30, 0x14),
                Region(31, 4),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set32(Member(15, 0x10), At(16)),
                Set16(Member(0, 0x206), Zero),
                Set32(Member(20, 0x10), At(21)),
                Set32(Member(24, 0x10), At(25)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(30, 0x10), At(31)),
                Set32(Member(0, 0xbc), Zero),
                Set16(Member(0, 0xb2), Bits(0x8000)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(0x00c8_5750, &[At(8), At(15), At(20), At(24), At(30)]),
                Slot(9, 8, &[Sample(10)]),
                Slot(16, 8, &[Sample(17)]),
                Slot(21, 8, &[Sample(22)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Slot(25, 0x10, &[Sample(29)]),
                Slot(31, 0x10, &[Sample(35)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x218),
                Region(8, 0x14),
                Region(9, 4),
                Region(15, 0x14),
                Region(16, 4),
                Region(20, 0x14),
                Region(21, 4),
                Region(24, 0x14),
                Region(25, 4),
                Region(30, 0x14),
                Region(31, 4),
                Region(38, 0x14),
                Region(39, 4),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x214), Bits(0x8000_0000)),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x210), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set32(Member(15, 0x10), At(16)),
                Set16(Member(0, 0x206), Zero),
                Set32(Member(20, 0x10), At(21)),
                Set32(Member(24, 0x10), At(25)),
                Set32(Member(0, 0xc8), Zero),
                Set32(Member(30, 0x10), At(31)),
                Set32(Member(0, 0xbc), Zero),
                Set16(Member(0, 0xb2), Zero),
                Set32(Member(38, 0x10), At(39)),
                Answer(0x00cf_fe50, &[Sample(5)]),
                Answer(0x00c9_d340, &[Sample(7)]),
                Answer(
                    0x00c8_5750,
                    &[At(8), At(15), At(20), At(24), At(30), At(38)],
                ),
                Slot(9, 8, &[Sample(10)]),
                Slot(16, 8, &[Sample(17)]),
                Slot(21, 8, &[Sample(22)]),
                Answer(0x00d1_dff0, &[Sample(23)]),
                Slot(25, 0x10, &[Sample(29)]),
                Slot(31, 0x10, &[Sample(35)]),
                Slot(39, 8, &[Sample(40)]),
                Answer(0x00c9_d3b0, &[Sample(41)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpentity_destruct_paths() {
    Diff::new(entry!(
        0x00c9_d340,
        entity_simulation::hkpentity_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(3, 0x14),
                Region(4, 4),
                Set16(Member(0, 0xe), Zero),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Bits(0x8000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 8, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set16(Member(0, 0xe), Bits(0x8000)),
                Set16(Member(0, 6), Bits(0x8000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(8, 0x14),
                Region(9, 4),
                Set16(Member(0, 0xe), Bits(0x8000)),
                Set16(Member(0, 6), Zero),
                Set32(Member(8, 0x10), At(9)),
                Answer(0x00c8_5750, &[At(8)]),
                Slot(9, 8, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_load_binary_paths() {
    Diff::new(entry!(
        0x00cb_3070,
        entity_simulation::bhk_rigid_body_t_load_binary(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x00c8_ea30, &[Sample(2)]),
            Slot(0, 0xb4, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_get_transform_paths() {
    Diff::new(
        entry!(0x00cb_3310, entity_simulation::bhk_rigid_body_t_get_transform(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0xd4, &[Sample(2)]),
            Slot(0, 0xd8, &[Sample(3)]),
            Answer(0x00cb_2d90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_sp_collision_object_hk_to_ni_transform_paths() {
    Diff::new(entry!(
        0x00cb_7750,
        entity_simulation::bhk_sp_collision_object_hk_to_ni_transform(Ptr)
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
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Set32(Member(1, 8), Bits(1)),
                Answer(0x00c9_ec60, &[Sample(3)]),
                Slot(0, 0xb8, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdolltemplate_update_array_reallocate_paths() {
    Diff::new(entry!(
        0x00cb_adf0,
        entity_simulation::bhkragdolltemplate_update_array_reallocate(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x40), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0xc), Bits(0x41)),
                Answer(0x00cb_9d50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00cb_a0d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00cb_a0d0, &[Sample(5)]),
                Slot(0, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00cb_9ce0, &[Sample(9)]),
                Answer(0x00cb_9d50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(8)]),
                Answer(0x00cb_9d50, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Answer(0x00cb_a0d0, &[Sample(10)]),
                Answer(0x00cb_9ce0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(0x1000_0000)),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Answer(0x00cb_a0d0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_ostream_shl_ov2_paths() {
    Diff::new(entry!(0x00cc_01a0, entity_simulation::hk_ostream_shl_ov2(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0x10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_fixed_constraint_cinfo_fix_paths() {
    Diff::new(entry!(
        0x00cc_7fe0,
        entity_simulation::hk_fixed_constraint_cinfo_fix(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Set32(Global(0x0101_e2bc), Sample(17)),
            Slot(0, 0x10, &[Sample(2)]),
            Answer(0x00d5_1720, &[Sample(4)]),
            Answer(0x00cb_22f0, &[Sample(7), Sample(8)]),
            Answer(0x00d5_2000, &[Sample(9)]),
            Answer(0x00d5_1c30, &[Sample(10)]),
            Answer(0x00d5_20a0, &[Sample(11)]),
            Answer(0x00d5_1d40, &[Sample(13)]),
            Answer(0x00d5_1bc0, &[Sample(15)]),
            Answer(0x00d5_1f90, &[Sample(16)]),
            Answer(0x00d5_2ae0, &[Sample(18)]),
            Answer(0x00d5_2ba0, &[Sample(19)]),
            Answer(0x00d5_2ca0, &[Sample(20)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_mopp_bv_tree_shape_load_binary_paths() {
    Diff::new(entry!(
        0x00cc_a0e0,
        entity_simulation::bhk_mopp_bv_tree_shape_load_binary(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Region(3, 0xc),
            Answer(0x00ca_4ec0, &[Sample(2)]),
            Slot(0, 0xb4, &[At(3)]),
            Answer(0x00cf_1270, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_position_constraint_motor_clone_paths() {
    Diff::new(
        entry!(0x00cd_f5b0, entity_simulation::hkp_position_constraint_motor_clone(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(2, 4),
            Region(3, 0x24),
            Region(0, 0x24),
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
fn get_aabb_impl_paths() {
    Diff::new(entry!(
        0x00cf_59e0,
        entity_simulation::get_aabb_impl(Ptr, Ptr, f32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x18),
            Region(5, 4),
            Set32(Member(0, 0x14), At(5)),
            Answer(0x00cb_2240, &[Sample(4)]),
            Slot(5, 0x1c, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_multi_threaded_simulation_destruct_paths() {
    Diff::new(entry!(
        0x00d0_2da0,
        entity_simulation::hkp_multi_threaded_simulation_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x9c),
                Region(5, 0x14),
                Region(6, 4),
                Region(12, 0x14),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(12, 0x10), Zero),
                Set32(Member(0, 0x74), Bits(0x8000_0000)),
                Answer(0x00fd_f058, &[Sample(2), Sample(3), Sample(4), Sample(11)]),
                Answer(0x00c8_5750, &[At(5), At(12)]),
                Slot(6, 0x10, &[Sample(10)]),
                Answer(0x00d0_d0d0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x9c),
                Region(5, 0x14),
                Region(12, 0x14),
                Set32(Member(5, 0x10), Bits(0x3436_0000)),
                Set32(Member(0, 0x98), Bits(0x8000_0000)),
                Set32(Member(12, 0x10), Zero),
                Set32(Member(0, 0x74), Bits(0x8000_0000)),
                Answer(0x00fd_f058, &[Sample(2), Sample(3), Sample(4), Sample(11)]),
                Answer(0x00c8_5750, &[At(5), At(12)]),
                Answer(0x00d0_d0d0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x9c),
                Region(5, 0x14),
                Region(12, 0x14),
                Region(13, 4),
                Set32(Member(5, 0x10), Bits(0x3436_0000)),
                Set32(Member(0, 0x98), Bits(0x8000_0000)),
                Set32(Member(12, 0x10), At(13)),
                Set32(Member(0, 0x74), Zero),
                Answer(0x00fd_f058, &[Sample(2), Sample(3), Sample(4), Sample(11)]),
                Answer(0x00c8_5750, &[At(5), At(12)]),
                Slot(13, 0x10, &[Sample(17)]),
                Answer(0x00d0_d0d0, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(
        0x00d0_6cb0,
        entity_simulation::update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Set16(Member(0, 4), Zero),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Bits(0x8000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_44d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Set16(Member(0, 4), Bits(1)),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Bits(0x8000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_44d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(9, 0x14),
                Region(10, 4),
                Set16(Member(0, 4), Bits(1)),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Zero),
                Set32(Member(9, 0x10), At(10)),
                Answer(0x00c8_5750, &[At(3), At(9)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_44d0, &[Sample(7)]),
                Slot(10, 8, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x00d0_bb20, entity_simulation::destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(17, 0x14),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set32(Member(0, 0x28), Bits(1)),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(17, 0x10), Zero),
                    Set32(Member(0, 0x40), Bits(0x8000_0000)),
                    Answer(
                        0x00c9_05b0,
                        &[
                            Sample(6),
                            Sample(8),
                            Sample(10),
                            Sample(12),
                            Sample(14),
                            Sample(16),
                        ],
                    ),
                    Answer(0x00c8_5750, &[At(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(17, 0x14),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set32(Member(0, 0x28), Bits(1)),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(17, 0x10), Zero),
                    Set32(Member(0, 0x40), Bits(0x8000_0000)),
                    Answer(
                        0x00c9_05b0,
                        &[Sample(8), Sample(10), Sample(12), Sample(14), Sample(16)],
                    ),
                    Answer(0x00c8_5750, &[At(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(17, 0x14),
                    Region(18, 4),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(17, 0x10), At(18)),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x00c8_5750, &[At(17)]),
                    Slot(18, 0x10, &[Sample(22)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bhkworld_update_i_batch_remove_paths() {
    Diff::new(entry!(
        0x00c6_8f00,
        entity_simulation::bhkworld_update_i_batch_remove(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(2)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x54),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x50), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x00c6_8a00, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x54),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x50), Bits(1)),
                Answer(0x00c6_79a0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_world_add_objects_paths() {
    Diff::new(
        entry!(0x00c6_9e10, entity_simulation::bhk_world_add_objects(Ptr, Ptr, u8, u8, u32, u8) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Zero,
                Sample(2),
                Bits(1),
                Sample(4),
                Zero,
            ])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000), Sample(2), Bits(1), Sample(4), Zero]),
                Answer(0x00c4_3490, &[Zero]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x8000_0000),
                    Sample(2),
                    Zero,
                    Sample(4),
                    Bits(2),
                ]),
                Region(0, 0x15),
                Set8(Global(0x0126_77a1), Bits(1)),
                Set32(Global(0x011a_feb0), Bits(1)),
                Set32(Global(0x011a_fe88), Zero),
                Answer(0x00c6_8900, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2), Zero, Sample(4), Zero]),
                Region(6, 0x10),
                Region(0, 0x15),
                Set32(Member(6, 0xc), Bits(2)),
                Set8(Global(0x0126_77a1), Bits(1)),
                Set32(Global(0x011a_feb0), Bits(1)),
                Set32(Global(0x011a_fe88), Zero),
                Answer(0x00c4_3490, &[At(6)]),
                Answer(0x00c6_8900, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2), Zero, Sample(4), Zero]),
                Region(6, 0x10),
                Region(0, 0x15),
                Set32(Member(6, 0xc), Bits(2)),
                Set8(Global(0x0126_77a1), Zero),
                Set32(Global(0x011a_fe88), Zero),
                Answer(0x00c4_3490, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2), Zero, Sample(4), Zero]),
                Region(6, 0x10),
                Region(0, 0x15),
                Set32(Member(6, 0xc), Bits(2)),
                Set8(Global(0x0126_77a1), Bits(1)),
                Set32(Global(0x011a_feb0), Zero),
                Set32(Global(0x011a_fe88), Zero),
                Answer(0x00c4_3490, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Bits(0x80), Sample(4), Zero]),
                Region(6, 0x10),
                Region(0, 0x15),
                Region(1, 0x20),
                Set32(Member(6, 0xc), Bits(2)),
                Set8(Global(0x0126_77a1), Bits(1)),
                Set32(Global(0x011a_feb0), Zero),
                Set32(Global(0x011a_fe88), Zero),
                Answer(0x00c4_3490, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Bits(0x80), Sample(4), Zero]),
                Region(6, 0x10),
                Region(0, 0x15),
                Region(1, 0x20),
                Set32(Member(6, 0xc), Bits(2)),
                Set8(Global(0x0126_77a1), Bits(1)),
                Set32(Global(0x011a_feb0), Zero),
                Set32(Global(0x011a_fe88), Bits(0x0800_0000)),
                Answer(0x00c4_3490, &[At(6)]),
                Answer(0x00c6_8900, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_world_set_debug_display_paths() {
    Diff::new(entry!(
        0x00c6_a810,
        entity_simulation::bhk_world_set_debug_display(Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x17),
                Set32(Global(0x011a_fea0), Zero),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x17)],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x17),
                Set32(Global(0x011a_fea0), Bits(1)),
                Answer(0x00c6_8900, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_call_paths() {
    Diff::new(entry!(
        0x00c6_b540,
        entity_simulation::update_call(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x30), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(0x0040_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x30), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x30), Bits(0x4000_0000)),
                Answer(0x00c6_8a40, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c6_8a40, &[Sample(5)]),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x30), Bits(0x4000_0000)),
                Set8(Global(0x0126_77a2), Bits(0x20)),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x30), Zero),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x30), Bits(8)),
                Set8(Global(0x0126_77a2), Zero),
                Set32(Global(0x011a_fe80), Bits(0x4000_0009)),
                Answer(0x00c6_74d0, &[Sample(9)]),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x30), Bits(0xbb8)),
                Set8(Global(0x0126_77a2), Zero),
                Set32(Global(0x011a_fe80), Bits(0x4000_0bb9)),
                Answer(0x00c6_74d0, &[Sample(9)]),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x34),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 0x30), Bits(0xbb8)),
                Set8(Global(0x0126_77a2), Zero),
                Set32(Global(0x011a_fe80), Bits(0xbb8)),
                Answer(0x00c6_74d0, &[Sample(9)]),
                Answer(0x00c6_76e0, &[Sample(10)]),
                Answer(0x00c6_aac0, &[Sample(11)]),
                Answer(0x00c6_7850, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_controller_reset_pose_paths() {
    Diff::new(entry!(
        0x00c7_5c00,
        entity_simulation::bhk_ragdoll_controller_reset_pose(u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Zero, Zero]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
                Answer(0x00a5_9c60, &[Sample(56)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, Zero]),
                Region(1, 0xc),
                Region(5, 0x6c),
                Region(6, 0x64),
                Region(31, 0x64),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x38), At(31)),
                Answer(0x00a5_9c60, &[Sample(56)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, Bits(4)]),
                Region(1, 0xc),
                Region(5, 0x6c),
                Region(6, 0x64),
                Region(31, 0x64),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x38), At(31)),
                Answer(0x00a5_9c60, &[Sample(56)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, Bits(0x0020_0000)]),
                Region(1, 0xc),
                Region(5, 0x6c),
                Region(6, 0x64),
                Region(31, 0x64),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x38), At(31)),
                Answer(0x00a5_9c60, &[Sample(56)]),
                Answer(0x00c6_a350, &[Sample(57)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(1), Bits(1)]),
                Region(1, 0xc),
                Region(5, 0x6c),
                Region(6, 0x64),
                Region(31, 0x64),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 0x38), At(31)),
                Answer(0x00a5_9c60, &[Sample(56)]),
                Answer(0x00c6_a350, &[Sample(57)]),
                Answer(0x00c8_0330, &[Sample(58)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_update_stride_paths() {
    Diff::new(entry!(
        0x00c7_60f0,
        entity_simulation::bhkragdollcontroller_update_stride(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero])],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0x3c),
                Answer(0x00a8_6bf0, &[Sample(3), Sample(5)]),
            ],
            &[Arguments(&[Zero, Bits(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_controller_update_constraints_world_paths() {
    Diff::new(entry!(
        0x00c7_a230,
        entity_simulation::bhk_ragdoll_controller_update_constraints_world(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x18),
                Region(3, 4),
                Region(4, 0xc),
                Region(6, 4),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x18),
                Region(3, 4),
                Region(6, 4),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x18),
                Region(3, 4),
                Region(6, 4),
                Region(7, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x18),
                Region(3, 4),
                Region(6, 4),
                Region(7, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x4c),
                Region(2, 0x1c),
                Region(3, 4),
                Region(6, 4),
                Region(7, 0xc),
                Region(8, 0x354),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), At(8)),
                Set32(Member(2, 0x18), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x4c),
                Region(2, 0x18),
                Region(3, 4),
                Region(4, 0xc),
                Region(6, 4),
                Region(7, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), Bits(0x3438_0000)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x1c),
                Region(3, 4),
                Region(4, 0xc),
                Region(6, 4),
                Region(7, 0xc),
                Region(8, 0x354),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), At(8)),
                Set32(Member(2, 0x18), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 0x1c),
                Region(3, 8),
                Region(4, 0xc),
                Region(6, 4),
                Region(7, 0xc),
                Region(8, 0x354),
                Region(13, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), At(8)),
                Set32(Member(2, 0x18), Bits(2)),
                Set32(Member(3, 4), At(13)),
                Set32(Member(13, 8), Bits(0x8000_0000)),
                Answer(0x00c6_8d50, &[Sample(12), Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x4c),
                Region(2, 0x1c),
                Region(3, 8),
                Region(4, 0xc),
                Region(6, 4),
                Region(7, 0xc),
                Region(8, 0x354),
                Region(13, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), At(8)),
                Set32(Member(2, 0x18), Bits(2)),
                Set32(Member(3, 4), At(13)),
                Set32(Member(13, 8), Zero),
                Answer(0x00c6_b320, &[Sample(11), Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x4c),
                Region(2, 0x1c),
                Region(3, 8),
                Region(4, 0xc),
                Region(6, 4),
                Region(7, 0xc),
                Region(8, 0x354),
                Region(13, 0xc),
                Set32(Member(0, 0x48), At(2)),
                Set32(Member(2, 0x14), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 8), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 8), At(8)),
                Set32(Member(2, 0x18), Bits(2)),
                Set32(Member(3, 4), At(13)),
                Set32(Member(13, 8), Bits(0x0004_0000)),
                Answer(0x00c6_b320, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_controller_enable_ragdoll_anim_paths() {
    Diff::new(entry!(
        0x00c7_a8d0,
        entity_simulation::bhk_ragdoll_controller_enable_ragdoll_anim(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Bits(1)),
                Set8(Member(0, 0x222), Bits(1)),
                Set8(Member(0, 0x42), Bits(1)),
                Set8(Member(0, 0x220), Bits(1)),
                Set8(Member(0, 0x28e), Bits(1)),
                Answer(0x00cd_b3e0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Bits(0x20)),
                Set8(Member(0, 0x222), Bits(1)),
                Set8(Member(0, 0x42), Bits(1)),
                Set8(Member(0, 0x220), Bits(1)),
                Set8(Member(0, 0x28e), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(1)),
                Set8(Member(0, 0x42), Bits(1)),
                Set8(Member(0, 0x220), Bits(1)),
                Set8(Member(0, 0x28e), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Zero),
                Set8(Member(0, 0x42), Bits(1)),
                Set8(Member(0, 0x220), Bits(1)),
                Set8(Member(0, 0x28e), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(1)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Zero),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x18),
                Region(13, 4),
                Region(14, 0xc),
                Region(16, 4),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), At(14)),
                Set32(Member(14, 8), Bits(0x1000)),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x18),
                Region(13, 4),
                Region(16, 4),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), Zero),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x18),
                Region(13, 4),
                Region(16, 4),
                Region(17, 0xc),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), Zero),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(17, 8), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x18),
                Region(13, 4),
                Region(16, 4),
                Region(17, 0xc),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), Zero),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(17, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x1c),
                Region(13, 8),
                Region(14, 0xc),
                Region(16, 4),
                Region(17, 0xc),
                Region(18, 0x354),
                Region(22, 0xc),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), At(14)),
                Set32(Member(14, 8), Bits(0x1000)),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(17, 8), At(18)),
                Set32(Member(12, 0x18), Bits(2)),
                Set32(Member(13, 4), At(22)),
                Set32(Member(22, 8), Bits(1)),
                Answer(0x00c6_8d50, &[Sample(21), Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x1c),
                Region(13, 4),
                Region(14, 0xc),
                Region(16, 4),
                Region(17, 0xc),
                Region(18, 0x354),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), At(14)),
                Set32(Member(14, 8), Bits(0x1000)),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(17, 8), At(18)),
                Set32(Member(12, 0x18), Bits(0x8000_0005)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28f),
                Region(12, 0x1c),
                Region(13, 8),
                Region(14, 0xc),
                Region(16, 4),
                Region(17, 0xc),
                Region(18, 0x354),
                Region(22, 0xc),
                Set8(Member(0, 0x41), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set8(Member(0, 0x222), Bits(0x20)),
                Set8(Member(0, 0x42), Bits(0x80)),
                Set8(Member(0, 0x220), Zero),
                Set8(Member(0, 0x28e), Zero),
                Set32(Member(0, 0x48), At(12)),
                Set32(Member(12, 0x14), At(13)),
                Set32(Member(13, 0), At(14)),
                Set32(Member(14, 8), Bits(0x1000)),
                Set32(Member(12, 8), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(17, 8), At(18)),
                Set32(Member(12, 0x18), Bits(2)),
                Set32(Member(13, 4), At(22)),
                Set32(Member(22, 8), Zero),
                Answer(0x00c6_8d50, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_ragdoll_controller_sync_ragdoll_to_3d_paths() {
    Diff::new(entry!(
        0x00c7_d810,
        entity_simulation::bhk_ragdoll_controller_sync_ragdoll_to_3d(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Region(1, 0x9c),
                Region(15, 0x24),
                Set32(Member(0, 0x58), At(1)),
                Set32(Member(0, 0x4c), Bits(1)),
                Answer(0x0043_f8d0, &[At(15)]),
                Answer(0x00c7_4dd0, &[Sample(25)]),
                Answer(0x00c7_9680, &[Sample(26)]),
                Answer(0x00c7_d030, &[Sample(28)]),
                Answer(0x00cd_b3e0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Region(1, 0x9c),
                Region(15, 0x24),
                Set32(Member(0, 0x58), At(1)),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0043_f8d0, &[At(15)]),
                Answer(0x00c7_4dd0, &[Sample(25)]),
                Answer(0x00c7_9680, &[Sample(26)]),
                Answer(0x00c7_d030, &[Sample(28)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_link_object_paths() {
    Diff::new(entry!(
        0x00c8_f3c0,
        entity_simulation::bhk_rigid_body_link_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c8_59e0, &[Sample(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00a6_3430, &[Bits(1), Bits(1)]),
                Answer(0x00c8_ef80, &[Sample(5), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c8_59e0, &[Sample(2)]),
                Answer(0x00a6_3460, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c8_59e0, &[Sample(2)]),
                Answer(0x00a6_3460, &[Bits(2)]),
                Answer(0x00a6_3430, &[Zero, Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn calc_content_statistics_paths() {
    Diff::new(entry!(
        0x00c9_0360,
        entity_simulation::calc_content_statistics(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]),
                Region(3, 1),
                Set8(Member(3, 0), Zero),
                Answer(0x00cf_6170, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]),
                Region(3, 1),
                Set8(Member(3, 0), Bits(1)),
                Answer(0x00cf_6170, &[At(3)]),
                Answer(0x00cf_6920, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_entity_update_cached_aabb_paths() {
    Diff::new(entry!(
        0x00c9_bfa0,
        entity_simulation::hkp_entity_update_cached_aabb(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0x7c),
                Set32(Member(0, 8), At(1)),
                Set32(Member(0, 0x10), Bits(0x4000_0000)),
                Answer(0x00d1_a330, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_large_array_hk_ni_tri_strips_data_set_at_paths() {
    Diff::new(entry!(
        0x00ca_49a0,
        entity_simulation::ni_t_large_array_hk_ni_tri_strips_data_set_at(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xc000_0000), At(2)]),
                Region(2, 8),
                Region(0, 0x10),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 4), Zero),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_0000), At(2)]),
                Region(2, 4),
                Region(0, 0x14),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 4), Zero),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0002), At(2)]),
                Region(2, 8),
                Region(0, 0x14),
                Region(7, 0x14),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0009)),
                Set32(Member(0, 4), At(7)),
                Set32(Member(7, 0x10), Bits(1)),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0002), At(2)]),
                Region(2, 8),
                Region(0, 0x10),
                Region(7, 0x18),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0009)),
                Set32(Member(0, 4), At(7)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(7, 0x14), Zero),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0002), At(2)]),
                Region(2, 4),
                Region(0, 0x14),
                Region(7, 0x18),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(0, 0xc), Bits(0x8000_0009)),
                Set32(Member(0, 4), At(7)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(7, 0x14), Zero),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0002), At(2)]),
                Region(2, 4),
                Region(0, 0x10),
                Region(7, 0x18),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(0, 0xc), Bits(0x8000_0009)),
                Set32(Member(0, 4), At(7)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(7, 0x14), Bits(1)),
                Answer(0x00ca_47a0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_large_array_update_array_remove_all_paths() {
    Diff::new(entry!(
        0x00ca_4d20,
        entity_simulation::ni_t_large_array_update_array_remove_all(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xa4),
                Region(1, 8),
                Set32(Member(0, 0xa0), Bits(0x8000_0001)),
                Answer(0x00ca_4b20, &[Sample(4)]),
                Answer(0x004b_4db0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xa4),
                Region(1, 0x18),
                Set32(Member(0, 0xa0), Bits(2)),
                Set32(Member(1, 0x14), Zero),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x00ca_4b20, &[Sample(4)]),
                Answer(0x004b_4db0, &[Sample(5)]),
                Answer(0x00ca_49a0, &[Sample(12), Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xa4),
                Region(1, 0x20),
                Set32(Member(0, 0xa0), Bits(2)),
                Set32(Member(1, 0x14), Bits(0x1000_0000)),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x00ca_4b20, &[Sample(4)]),
                Answer(0x004b_4db0, &[Sample(5)]),
                Answer(0x00ca_47f0, &[Sample(11), Sample(13)]),
                Answer(0x00ca_49a0, &[Sample(12), Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_all_cd_point_collector_sort_hits_paths() {
    Diff::new(entry!(
        0x00ca_bad0,
        entity_simulation::hkp_all_cd_point_collector_sort_hits(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x0001_0000)),
                Answer(0x009b_2ed0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(0x8001_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_string_str_cpy_paths() {
    Diff::new(entry!(
        0x00cb_1090,
        entity_simulation::hk_string_str_cpy(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 2),
            Region(0, 2),
            Set8(Member(1, 0), Bits(1)),
            Set8(Member(1, 1), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkmap_get_u32_paths() {
    Diff::new(entry!(0x00cb_1810, entity_simulation::hkmap_get_u32(i32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[Bits(9)])], &[Arguments(&[Bits(0x4000_0005)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkp_world_operation_util_remove_island_from_dirty_list_paths() {
    Diff::new(entry!(
        0x00cb_3fd0,
        entity_simulation::hkp_world_operation_util_remove_island_from_dirty_list(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x44),
                Region(3, 0x14),
                Set16(Member(1, 0x22), Bits(4)),
                Set32(Member(0, 0x40), At(3)),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 0x24),
                Set16(Member(1, 0x22), Bits(0xffff)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_world_operation_util_merge_islands_paths() {
    Diff::new(entry!(
        0x00cb_5570,
        entity_simulation::hkp_world_operation_util_merge_islands(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Bits(1)),
                Answer(0x00c9_1160, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0x98),
                Region(1, 0xd0),
                Region(2, 0xd0),
                Set32(Member(0, 0x94), Zero),
                Answer(0x00cb_4c60, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_limited_hinge_constraint_data_set_motor_active_paths() {
    Diff::new(entry!(
        0x00cb_8fe0,
        entity_simulation::hkp_limited_hinge_constraint_data_set_motor_active(Ptr, Ptr, u8)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0xb7)],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xb7),
                Region(1, 0x34),
                Set32(Member(1, 0x30), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xb7),
                Region(1, 0x34),
                Region(5, 0x20),
                Region(6, 0x10),
                Set32(Member(1, 0x30), At(5)),
                Set32(Member(5, 0x1c), At(6)),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xb7),
                Region(1, 0x34),
                Region(5, 0x20),
                Set32(Member(1, 0x30), At(5)),
                Set32(Member(5, 0x1c), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_multithreaded_system_acquire_mt_resources_paths() {
    Diff::new(entry!(
        0x00cb_f6b0,
        entity_simulation::bhk_multithreaded_system_acquire_mt_resources(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00fd_f1d0, &[Zero]),
                Answer(0x00cb_f540, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00fd_f1d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkphavoksnapshot_construct_paths() {
    Diff::new(entry!(0x00cc_0b50, entity_simulation::hkphavoksnapshot_construct(Ptr, u32, u32, u32, u8, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Zero]), Region(0,1), Answer(0x00d4_85a0, &[Sample(7)]), Answer(0x00cc_0ae0, &[Sample(9)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Bits(1)]), Region(0,1), Answer(0x00d4_85a0, &[Sample(7)]), Answer(0x00cc_0ae0, &[Sample(9)])]], false).run().assert_same();
}

#[test]
fn hkp_havok_snapshot_save_paths() {
    Diff::new(
        entry!(0x00cc_0d60, entity_simulation::hkp_havok_snapshot_save(Ptr, u32, u32, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1), Sample(3), Sample(4), Sample(5)]),
                Region(0, 1),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x8000_0000),
                    Bits(1),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Region(9, 1),
                Region(0, 1),
                Answer(0x00d4_c220, &[Sample(7)]),
                Answer(0x00d4_c2d0, &[Sample(8)]),
                Answer(0x00cc_0d30, &[At(9)]),
                Answer(0x00d4_c250, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkaragdollinstance_invoke_bone_pose_at_time_paths() {
    Diff::new(entry!(
        0x00ce_2430,
        entity_simulation::hkaragdollinstance_invoke_bone_pose_at_time(Ptr, f32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x30),
                Region(3, 0x20),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0x1c), Bits(2)),
                Answer(0x00ce_2150, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x30),
                Region(3, 0x20),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0x1c), Bits(0x8000_0002)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkqstransform_initialize_count_paths() {
    Diff::new(
        entry!(0x00ce_50e0, entity_simulation::hkqstransform_initialize_count(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2c),
                Region(1, 1),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2c),
                Region(1, 1),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Bits(0x7f80_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_aabb_phantom_ensure_deterministic_order_paths() {
    Diff::new(entry!(
        0x00cf_2bb0,
        entity_simulation::hkp_aabb_phantom_ensure_deterministic_order(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdd),
                Set8(Member(0, 0xdc), Bits(1)),
                Set32(Member(0, 0xd4), Bits(0xc000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdd),
                Set8(Member(0, 0xdc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdd),
                Set8(Member(0, 0xdc), Bits(0x80)),
                Set32(Member(0, 0xd4), Bits(0x100)),
                Answer(0x00cf_2ed0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn is_constrained_to_world_paths() {
    Diff::new(entry!(0x00cf_2fb0, entity_simulation::is_constrained_to_world(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 1),
                    Set32(Member(0, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0xc),
                    Region(1, 1),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x14), At(3)),
                    Set32(Member(3, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(3, 0xc),
                    Region(4, 0x28),
                    Region(1, 1),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x14), At(3)),
                    Set32(Member(3, 8), At(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpconstraintinstance_update_remove_reference_paths() {
    Diff::new(entry!(
        0x00cf_3040,
        entity_simulation::hkpconstraintinstance_update_remove_reference(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x1c),
            Region(1, 0x28),
            Set32(Member(0, 0x14), Zero),
            Set32(Member(1, 0x24), Bits(1)),
            Set32(Member(0, 0x18), Bits(1)),
            Answer(0x00c9_05b0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_statistics_collector_util_has_contents_paths() {
    Diff::new(
        entry!(0x00cf_6170, entity_simulation::hk_statistics_collector_util_has_contents(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x200)]),
                Region(0, 1),
                Answer(0x00d4_6f70, &[Bits(1)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 1)],
            &[
                Arguments(&[At(0), Bits(0x100)]),
                Region(0, 1),
                Answer(0x00d4_6f70, &[Zero, Bits(0x8000_0004)]),
                Answer(0x00d4_6d50, &[Bits(0x100), Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x100)]),
                Region(0, 1),
                Answer(0x00d4_6f70, &[Zero]),
                Answer(0x00d4_6d50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x100)]),
                Region(0, 1),
                Answer(0x00d4_6f70, &[Zero, Bits(0x8000_0004)]),
                Answer(0x00d4_6d50, &[Bits(0x8000_0000), Bits(0x0126_8748)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_statistics_collector_util_add_class_contents_all_paths() {
    Diff::new(entry!(
        0x00cf_6920,
        entity_simulation::hk_statistics_collector_util_add_class_contents_all(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1), Sample(2)])],
            &[
                Arguments(&[Bits(8), Bits(1), Sample(2)]),
                Answer(0x00cf_6580, &[Sample(3)]),
                Answer(0x00d4_6d50, &[Zero]),
            ],
            &[
                Arguments(&[Bits(8), Bits(1), Sample(2)]),
                Answer(0x00cf_6580, &[Sample(3), Sample(5)]),
                Answer(0x00d4_6d50, &[Bits(4), Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_constraint_contact_mgr_remove_toi_impl_paths() {
    Diff::new(entry!(
        0x00cf_ccf0,
        entity_simulation::hkp_simple_constraint_contact_mgr_remove_toi_impl(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x60),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(0, 0x58), At(3)),
                Set32(Member(0, 0x5c), At(4)),
                Set16(Member(3, 0x204), Bits(1)),
                Set16(Member(4, 0x204), Zero),
                Answer(0x00d0_1900, &[Sample(6)]),
                Answer(0x00d0_01c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x60),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(0, 0x58), At(3)),
                Set32(Member(0, 0x5c), At(4)),
                Set16(Member(3, 0x204), Zero),
                Set16(Member(4, 0x204), Zero),
                Answer(0x00d0_1900, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x60),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(0, 0x58), At(3)),
                Set32(Member(0, 0x5c), At(4)),
                Set16(Member(3, 0x204), Zero),
                Set16(Member(4, 0x204), Bits(1)),
                Answer(0x00d0_1900, &[Sample(6)]),
                Answer(0x00d0_01c0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi_paths() {
    Diff::new(entry!(
        0x00cf_cd70,
        entity_simulation::hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi(
            Ptr, Ptr, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x14),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(1, 0xc), At(3)),
                Set32(Member(1, 0x10), At(4)),
                Set16(Member(3, 0x204), Bits(1)),
                Set16(Member(4, 0x204), Zero),
                Answer(0x00d0_0ca0, &[Sample(6)]),
                Answer(0x00cf_ff00, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x14),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(1, 0xc), At(3)),
                Set32(Member(1, 0x10), At(4)),
                Set16(Member(3, 0x204), Zero),
                Set16(Member(4, 0x204), Zero),
                Answer(0x00d0_0ca0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x14),
                Region(3, 0x206),
                Region(4, 0x206),
                Set32(Member(1, 0xc), At(3)),
                Set32(Member(1, 0x10), At(4)),
                Set16(Member(3, 0x204), Zero),
                Set16(Member(4, 0x204), Bits(1)),
                Answer(0x00d0_0ca0, &[Sample(6)]),
                Answer(0x00cf_ff00, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpaabbtreeworldmanager_destruct_paths() {
    Diff::new(entry!(
        0x00d0_8740,
        entity_simulation::hkpaabbtreeworldmanager_destruct(Ptr, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                ]),
                Region(0, 0x25),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Global(0x0104_da4c), Sample(9)),
                Set8(Member(0, 0x24), Zero),
                Answer(0x00d9_84b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                ]),
                Region(0, 0x25),
                Set32(Member(0, 0x10), Zero),
                Set8(Member(0, 0x24), Zero),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                ]),
                Region(0, 0x25),
                Set32(Member(0, 0x10), Zero),
                Set32(Global(0x0104_da4c), Sample(9)),
                Set8(Member(0, 0x24), Bits(1)),
                Answer(0x00d9_a2a0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_paths() {
    Diff::new(entry!(
        0x00d0_a390,
        entity_simulation::install_table_and_call(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x14),
                Answer(0x00d9_8ca0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x14),
                Answer(0x00d9_8ca0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_2_paths() {
    Diff::new(entry!(
        0x00d0_a400,
        entity_simulation::install_table_and_call_2(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x14),
                Answer(0x00d9_8ca0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x14),
                Answer(0x00d9_8ca0, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp3axissweep_update_in_order_paths() {
    Diff::new(entry!(
        0x00d1_1bc0,
        entity_simulation::hkp3axissweep_update_in_order(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0xc),
                Region(3, 0x14),
                Region(0, 0x10),
                Region(8, 0x18),
                Region(1, 0x10),
                Set32(Member(2, 8), Bits(2)),
                Set32(Member(2, 4), Bits(2)),
                Set32(Member(2, 0), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0xc),
                Region(0, 0x10),
                Region(8, 0x18),
                Region(1, 0x10),
                Set32(Member(2, 8), Bits(0x2000_0002)),
                Set32(Member(2, 4), Bits(2)),
                Set32(Member(2, 0), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp3axissweep_update_in_order_2_paths() {
    Diff::new(entry!(
        0x00d1_1c10,
        entity_simulation::hkp3axissweep_update_in_order_2(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0xc),
                Region(3, 0x14),
                Region(0, 0x10),
                Region(8, 0x18),
                Region(1, 0x10),
                Set32(Member(2, 8), Bits(2)),
                Set32(Member(2, 4), Bits(2)),
                Set32(Member(2, 0), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0xc),
                Region(0, 0x10),
                Region(8, 0x18),
                Region(1, 0x10),
                Set32(Member(2, 8), Bits(0x2000_0002)),
                Set32(Member(2, 4), Bits(2)),
                Set32(Member(2, 0), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp3axissweep_update_offset_paths() {
    Diff::new(entry!(
        0x00d1_1c60,
        entity_simulation::hkp3axissweep_update_offset(u32, u32, u16, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x1e1c_15d0), At(1), Sample(2), At(3), At(4)]),
                Region(3, 0x10),
                Region(4, 0xc),
                Region(1, 0x10),
                Region(11, 0x18),
                Set32(Member(3, 0xc), Bits(0xe9e3_ea06)),
                Set32(Member(4, 8), Zero),
                Set32(Member(4, 4), Bits(2)),
                Set32(Member(4, 0), At(11)),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x3431_0000),
                    Sample(2),
                    At(3),
                    Bits(0x3434_0000),
                ]),
                Region(3, 0x10),
                Region(0, 0x30),
                Region(20, 0x32),
                Set32(Member(3, 0xc), Bits(0x21)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x28), Bits(0x18)),
                Set32(Member(0, 0x24), At(20)),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), At(4)]),
                Region(3, 0x10),
                Region(4, 0xc),
                Region(6, 0x14),
                Region(1, 0x10),
                Region(11, 0x18),
                Set32(Member(3, 0xc), Bits(0x20)),
                Set32(Member(4, 8), Bits(2)),
                Set32(Member(4, 4), Bits(2)),
                Set32(Member(4, 0), At(11)),
                Answer(0x00c8_5750, &[At(6)]),
                Answer(0x00c9_0940, &[Sample(10)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x3431_0000),
                    Sample(2),
                    At(3),
                    Bits(0x3434_0000),
                ]),
                Region(3, 0x10),
                Region(0, 0x30),
                Region(15, 0x14),
                Region(20, 0x32),
                Set32(Member(3, 0xc), Bits(0x21)),
                Set32(Member(0, 0x2c), Bits(0x18)),
                Set32(Member(0, 0x28), Bits(0x18)),
                Set32(Member(0, 0x24), At(20)),
                Answer(0x00c8_5750, &[At(15)]),
                Answer(0x00c9_0940, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_all_aabbs_paths() {
    Diff::new(entry!(
        0x00d1_1fa0,
        entity_simulation::get_all_aabbs(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd4),
                Region(1, 0xc),
                Region(4, 0x14),
                Set32(Member(0, 0xa4), Bits(0x8110_0002)),
                Set32(Member(0, 0xd0), Bits(0x7fff_7fff)),
                Set32(Member(1, 8), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_08c0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd4),
                Region(1, 0xc),
                Set32(Member(0, 0xa4), Bits(0x8110_0002)),
                Set32(Member(0, 0xd0), Bits(0xffff_7fff)),
                Set32(Member(1, 8), Zero),
                Answer(0x00c8_5750, &[Bits(0x3434_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xd4),
                Region(1, 0xc),
                Region(9, 0x1d),
                Set32(Member(0, 0xa4), Bits(2)),
                Set32(Member(0, 0xd0), Bits(0x7fff_7fff)),
                Set32(Member(1, 8), Zero),
                Set32(Member(0, 0xa0), At(9)),
                Set8(Member(9, 0xc), Zero),
                Set8(Member(9, 0x1c), Bits(1)),
                Answer(0x00c8_5750, &[Bits(0x3434_0000)]),
                Answer(0x00d1_1650, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_initialize_paths() {
    Diff::new(
        entry!(0x00c7_4d50, entity_simulation::bhkragdollcontroller_initialize(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(0, 0x34),
            Answer(0x00a3_8560, &[Sample(6)]),
            Answer(0x004f_0180, &[Sample(7)]),
            Answer(0x0045_8620, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkragdollcontroller_initialize_offset_paths() {
    Diff::new(
        entry!(0x00c7_bfd0, entity_simulation::bhkragdollcontroller_initialize_offset(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x54),
            Set32(Global(0x0107_8a5c), Sample(5)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkutilfunctions_update_frame_bytes_paths() {
    Diff::new(
        entry!(0x00c8_06b0, entity_simulation::bhkutilfunctions_update_frame_bytes(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00c7_fcc0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_memory_router_hk_memory_router_paths() {
    Diff::new(
        entry!(0x00c8_5770, entity_simulation::hk_memory_router_hk_memory_router(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], false)
    .run()
    .assert_same();
}

#[test]
fn hkp_phantom_callback_shape_get_aabb_impl_paths() {
    Diff::new(entry!(
        0x00c9_e3b0,
        entity_simulation::hkp_phantom_callback_shape_get_aabb_impl(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
            Region(3, 0x20),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkpshapephantom_construct_paths() {
    Diff::new(
        entry!(0x00c9_ea40, entity_simulation::hkpshapephantom_construct(Ptr, u32, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x1c),
            Answer(0x00c9_ea90, &[Sample(3)]),
            Answer(0x00cb_26e0, &[Sample(5)]),
            Answer(0x00cf_2410, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhknitristripsshape_initialize_offset_paths() {
    Diff::new(entry!(
        0x00ca_7310,
        entity_simulation::bhknitristripsshape_initialize_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xb4)]], true)
    .run()
    .assert_same();
}

#[test]
fn hkpphysicscontext_construct_paths() {
    Diff::new(entry!(0x00cd_25d0, entity_simulation::hkpphysicscontext_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x90)]], false)
        .run()
        .assert_same();
}

#[test]
fn hk_array_construct_paths() {
    Diff::new(
        entry!(0x00cd_b2f0, entity_simulation::hk_array_construct(Ptr, u32, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x38),
            Answer(0x00cd_b150, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x00ce_14b0, entity_simulation::construct(Ptr, u16, u16, u16, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), At(4)]),
                Region(0, 0x26),
                Region(4, 0x10),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_frame_bytes_paths() {
    Diff::new(entry!(
        0x00ce_52e0,
        entity_simulation::update_frame_bytes(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00ce_5290, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_2_paths() {
    Diff::new(entry!(0x00cf_75c0, entity_simulation::construct_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x28)]], false)
        .run()
        .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(
        0x00cf_8690,
        entity_simulation::initialize_count(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x20), Region(0, 0x20)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkjobqueue_construct_paths() {
    Diff::new(entry!(0x00d0_5450, entity_simulation::hkjobqueue_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Answer(0x00cb_b960, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hkpsimulationisland_update_memory_router_paths() {
    Diff::new(
        entry!(0x00d0_77d0, entity_simulation::hkpsimulationisland_update_memory_router(Ptr) -> u8),
    )
    .inputs(&[Input::Of(SEEDS)])
    .goes_by_address(&[0x00c8_5750, 0x00d0_74c0])
    .setup(|e, c| {
        let island = e.mem.alloc(0x50);
        let router = e.mem.alloc(4);
        let top = e.mem.alloc(0x100);
        e.mem.set_u32(router, top);
        e.register_double(0x00c8_5750, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seed = c.word(0);
        e.register_double(0x00d2_7f70, move |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[2]);
            e.mem.set_u32(e.mem.u32(a[1]), seed);
            Ret::default()
        });
        vec![island]
    })
    .goes_by_address(&[0x00d2_7f70])
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_3_paths() {
    Diff::new(entry!(
        0x00d0_a490,
        entity_simulation::install_table_and_call_3(Ptr, u32, u32, u32, u32, u32, u32, u32)
    ))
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
                Sample(7),
            ]),
            Region(0, 0x14),
            Set32(Global(0x0104_da4c), Sample(8)),
            Answer(0x00d9_84b0, &[Sample(10)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_qs_transform_from_transform_paths() {
    Diff::new(entry!(
        0x00c9_87e0,
        entity_simulation::hkdebugdisplay_invoke_qs_transform_from_transform(
            Ptr, u32, u32, u32, u32, u32, u32
        )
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
            Answer(0x00ce_52e0, &[Sample(7)]),
            Answer(0x00c9_8780, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_transform_point_paths() {
    Diff::new(entry!(
        0x00c9_8be0,
        entity_simulation::hkdebugdisplay_invoke_transform_point(Ptr, u32, u32, f32, u32, u32, u32)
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
            Answer(0x00c7_f7a0, &[Sample(7)]),
            Answer(0x00c9_8b60, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_transform_point_by_rows_paths() {
    Diff::new(entry!(
        0x00c9_8c30,
        entity_simulation::hkdebugdisplay_invoke_transform_point_by_rows(
            Ptr, u32, u32, f32, u32, u32, u32
        )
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
            Answer(0x00c7_f640, &[Sample(7)]),
            Answer(0x00c9_8b60, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_qs_transform_from_transform_2_paths() {
    Diff::new(entry!(
        0x00c9_96e0,
        entity_simulation::hkdebugdisplay_invoke_qs_transform_from_transform_2(
            Ptr, u32, u32, u32, u32, u32, u32
        )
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
            Answer(0x00ce_52e0, &[Sample(7)]),
            Answer(0x00c9_9610, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkdebugdisplay_invoke_qs_transform_from_transform_3_paths() {
    Diff::new(entry!(
        0x00c9_9870,
        entity_simulation::hkdebugdisplay_invoke_qs_transform_from_transform_3(
            Ptr, u32, f32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00ce_52e0, &[Sample(5)]),
            Answer(0x00c9_9720, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_shape_phantom_get_transform_paths() {
    Diff::new(entry!(
        0x00c9_ec60,
        entity_simulation::bhk_shape_phantom_get_transform(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c9_ec00, &[Sample(2)]),
            Answer(0x0062_4b10, &[Sample(3)]),
            Answer(0x0045_8620, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhkshapephantom_invoke_world_object_copy_cinfo_paths() {
    Diff::new(entry!(
        0x00c9_ecb0,
        entity_simulation::bhkshapephantom_invoke_world_object_copy_cinfo(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c8_5880, &[Sample(2)]),
            Answer(0x00c9_ec00, &[Sample(3)]),
            Answer(0x004b_4db0, &[Sample(4), Sample(5), Sample(6), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkstring_query_memory_router_constructor_paths() {
    Diff::new(
        entry!(0x00cb_13e0, entity_simulation::hkstring_query_memory_router_constructor(Ptr, i32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(3, 0x14),
            Answer(0x00c8_5770, &[Sample(2)]),
            Answer(0x00c8_5750, &[At(3)]),
            Answer(0x00cb_11b0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_string_str_dup_paths() {
    Diff::new(entry!(0x00cb_1410, entity_simulation::hk_string_str_dup(u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(2, 0x14),
                Answer(0x00c8_5770, &[Sample(1)]),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00cb_1160, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hktransform_invoke_convert_to_transform_paths() {
    Diff::new(entry!(
        0x00cb_22c0,
        entity_simulation::hktransform_invoke_convert_to_transform(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00ce_5300, &[Sample(3)]),
            Answer(0x00cb_2240, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_transform_set_mul_mul_inverse_paths() {
    Diff::new(entry!(
        0x00cb_2420,
        entity_simulation::hk_transform_set_mul_mul_inverse(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cb_21e0, &[Sample(3)]),
            Answer(0x00cb_2240, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_rotation_set_axis_angle_paths() {
    Diff::new(entry!(
        0x00cb_2e30,
        entity_simulation::hk_rotation_set_axis_angle(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cb_2450, &[Sample(3)]),
            Answer(0x00cb_2d90, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_rotation_renormalize_paths() {
    Diff::new(entry!(
        0x00cb_2fc0,
        entity_simulation::hk_rotation_renormalize(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00cb_2830, &[Sample(1)]),
            Answer(0x00cb_2d90, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_t_set_rotation_paths() {
    Diff::new(entry!(
        0x00cb_3250,
        entity_simulation::bhk_rigid_body_t_set_rotation(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c6_6320, &[Sample(2)]),
            Answer(0x00c8_d1a0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_set_mul_inverse_paths() {
    Diff::new(entry!(
        0x00cd_5610,
        entity_simulation::hk_matrix3_set_mul_inverse(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cd_4ba0, &[Sample(3)]),
            Answer(0x00cd_55b0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_matrix3_change_basis_paths() {
    Diff::new(entry!(
        0x00cd_5880,
        entity_simulation::hk_matrix3_change_basis(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00cd_5610, &[Sample(2)]),
            Answer(0x00cd_55b0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_list_shape_recalc_aabb_extents_paths() {
    Diff::new(entry!(
        0x00cf_5420,
        entity_simulation::hkp_list_shape_recalc_aabb_extents(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00cf_4fb0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_default_convex_list_filter_get_convex_list_collision_type_paths() {
    Diff::new(entry!(0x00cf_6dc0, entity_simulation::hkp_default_convex_list_filter_get_convex_list_collision_type(Ptr, u32, Ptr, Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2), At(3)]), Region(2,4), Region(4,0x10), Region(3,4), Region(6,0x124), Set32(Member(2,0),At(4)), Set32(Member(4,0xc),Bits(4)), Set32(Member(3,0),At(6))]], false).run().assert_same();
}

#[test]
fn hk_job_queue_add_job_ov2_paths() {
    Diff::new(entry!(
        0x00d0_4b90,
        entity_simulation::hk_job_queue_add_job_ov2(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 6),
            Answer(0x00cb_1260, &[Sample(4)]),
            Answer(0x00d0_4b50, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
