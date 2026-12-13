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
    Set16(Location, Value),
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
    let regions = regions(e, steps, seed);
    let mut args = Vec::new();
    for &step in steps {
        match step {
            Arguments(values) => args.extend(values.iter().map(|v| v.resolve(seed))),
            Region(..) | Prefix(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(), v.resolve(seed).to_le_bytes()[0]),
            Set16(at, v) => {
                let [a, b, _, _] = v.resolve(seed).to_le_bytes();
                e.mem.set_u16(at.addr(), u16::from_le_bytes([a, b]));
            }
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

use engine_typed::havok::{simulation_operations, HAVOK};

#[test]
fn hkpentity_get_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Bits(0x8aaa_aaab)]),
            Region(0, 0xb2),
            Region(3, 0x14),
            Set16(Member(0, 0xb0), Bits(0xfff6)),
            Set32(Member(0, 0xac), At(3)),
        ],
        &[
            Arguments(&[At(0), Bits(0x555e)]),
            Region(0, 0xb8),
            Region(5, 0x24),
            Set16(Member(0, 0xb0), Bits(0x5556)),
            Set32(Member(0, 0xb4), At(5)),
        ],
    ];
    Diff::new(entry!(0x00c9_c390, simulation_operations::hkpentity_get(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hkpentity_get_2_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Bits(0x8aaa_aaab)]),
            Region(0, 0xb2),
            Region(3, 0x14),
            Set16(Member(0, 0xb0), Bits(0xfff2)),
            Set32(Member(0, 0xac), At(3)),
        ],
        &[
            Arguments(&[At(0), Bits(0x555e)]),
            Region(0, 0xb8),
            Region(5, 0x24),
            Set16(Member(0, 0xb0), Bits(0x5556)),
            Set32(Member(0, 0xb4), At(5)),
        ],
    ];
    Diff::new(entry!(0x00c9_c3c0, simulation_operations::hkpentity_get_2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hkpworldoperationutil_release_paths() {
    const CASES: &[&[Setup]] = &[
        &[Arguments(&[At(0), Bits(1), Zero]), Region(0, 4)],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x4c),
            Region(3, 4),
            Region(2, 0x4c),
            Region(5, 4),
            Region(4, 0xd8),
            Region(6, 0xd8),
            Region(0, 4),
            Set32(Member(1, 0x48), At(3)),
            Set32(Member(3, 0), At(4)),
            Set32(Member(2, 0x48), At(5)),
            Set32(Member(5, 0), At(6)),
        ],
        &[Arguments(&[At(0), Zero, Bits(0x3432_0000)]), Region(0, 4)],
    ];
    Diff::new(entry!(0x00cb_3f90, simulation_operations::hkpworldoperationutil_release(Ptr, Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn get_u32_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 8),
            Region(3, 0xd0),
            Region(4, 0x22),
            Region(2, 8),
            Region(6, 0xd0),
            Region(7, 0x22),
            Region(0, 4),
            Set32(Member(1, 4), At(3)),
            Set32(Member(3, 0xcc), At(4)),
            Set16(Member(4, 0x20), Zero),
            Set32(Member(2, 4), At(6)),
            Set32(Member(6, 0xcc), At(7)),
            Set16(Member(7, 0x20), Bits(1)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 8),
            Region(3, 0xd0),
            Region(4, 0x22),
            Region(2, 8),
            Region(6, 0xd0),
            Region(7, 0x22),
            Region(0, 4),
            Set32(Member(1, 4), At(3)),
            Set32(Member(3, 0xcc), At(4)),
            Set16(Member(4, 0x20), Bits(0xc000)),
            Set32(Member(2, 4), At(6)),
            Set32(Member(6, 0xcc), At(7)),
            Set16(Member(7, 0x20), Bits(0x8001)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0xc),
            Region(3, 0xd0),
            Region(4, 0x22),
            Region(2, 0xc),
            Region(6, 0xd0),
            Region(7, 0x22),
            Region(9, 0xd0),
            Region(10, 0x22),
            Region(12, 0xd0),
            Region(13, 0x22),
            Region(0, 4),
            Set32(Member(1, 4), At(3)),
            Set32(Member(3, 0xcc), At(4)),
            Set16(Member(4, 0x20), Bits(0xa211)),
            Set32(Member(2, 4), At(6)),
            Set32(Member(6, 0xcc), At(7)),
            Set16(Member(7, 0x20), Bits(0xa211)),
            Set32(Member(1, 8), At(9)),
            Set32(Member(9, 0xcc), At(10)),
            Set32(Member(2, 8), At(12)),
            Set32(Member(12, 0xcc), At(13)),
        ],
    ];
    Diff::new(entry!(0x00cf_74e0, simulation_operations::get_u32(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hkp_default_world_maintenance_mgr_perform_maintenance_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(4, 0x10),
            Region(0, 0x10),
            Region(2, 4),
            Region(10, 0x10),
            Region(14, 0x10),
            Set32(Global(0x0126_835c), Sample(3)),
            Set32(Member(4, 4), Bits(0x8000_0000)),
            Set32(Member(4, 0xc), Bits(1)),
            Set32(Member(0, 0xc), Bits(0x4014_0810)),
            Set32(Member(2, 0), Bits(0x4014_0810)),
            Set32(Member(10, 4), Bits(0x8000_0000)),
            Set32(Member(10, 0xc), Bits(1)),
            Set32(Member(14, 4), Bits(0x8000_0000)),
            Set32(Member(14, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(4), At(10), At(14)]),
            Answer(0x00cb_6f30, &[Sample(7)]),
            Answer(0x00d0_b3e0, &[Sample(13)]),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(4, 0x10),
            Region(0, 0x10),
            Region(2, 4),
            Region(14, 0x10),
            Set32(Global(0x0126_835c), Sample(3)),
            Set32(Member(4, 4), Bits(0x8000_0000)),
            Set32(Member(4, 0xc), Bits(1)),
            Set32(Member(0, 0xc), Bits(0x4014_0810)),
            Set32(Member(2, 0), Bits(0xc014_0810)),
            Set32(Member(14, 4), Bits(0x8000_0000)),
            Set32(Member(14, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(4), At(14)]),
            Answer(0x00cb_6f30, &[Sample(7)]),
        ],
    ];
    Diff::new(entry!(
        0x00d0_b280,
        simulation_operations::hkp_default_world_maintenance_mgr_perform_maintenance(Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00fd_f044, 0x00cb_6f30, 0x00d0_b3e0])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_default_world_maintenance_mgr_perform_maintenance_no_split_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(4, 0x10),
            Region(0, 0x10),
            Region(2, 4),
            Region(10, 0x10),
            Set32(Global(0x0126_835c), Sample(3)),
            Set32(Member(4, 4), Bits(0xc000_0000)),
            Set32(Member(4, 0xc), Bits(0x8000_0002)),
            Set32(Member(0, 0xc), Bits(0x9808_0000)),
            Set32(Member(2, 0), Bits(0x3080_0001)),
            Set32(Member(10, 4), Bits(0xf800_0000)),
            Set32(Member(10, 0xc), Bits(0xf000_0001)),
            Answer(0x00fd_f044, &[At(4), At(10)]),
            Answer(0x00d0_b3e0, &[Sample(9)]),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(4, 0x10),
            Region(0, 0x10),
            Region(2, 4),
            Region(10, 0x10),
            Set32(Global(0x0126_835c), Sample(3)),
            Set32(Member(4, 4), Bits(0xc000_0000)),
            Set32(Member(4, 0xc), Bits(0x8000_0002)),
            Set32(Member(0, 0xc), Bits(0x4031_0000)),
            Set32(Member(2, 0), Bits(0x80d2_0001)),
            Set32(Member(10, 4), Bits(0xf800_0000)),
            Set32(Member(10, 0xc), Bits(0xf000_0001)),
            Answer(0x00fd_f044, &[At(4), At(10)]),
        ],
    ];
    Diff::new(entry!(
        0x00d0_b350,
        simulation_operations::hkp_default_world_maintenance_mgr_perform_maintenance_no_split(
            Ptr, Ptr, Ptr
        )
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00fd_f044, 0x00d0_b3e0])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkpcontinuoussimulation_get_step_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x34),
            Region(2, 0x34),
            Region(3, 0x1b),
            Region(6, 0xd8),
            Region(4, 0x28),
            Region(9, 0xd8),
            Region(0, 4),
            Set32(Member(1, 0x30), At(3)),
            Set32(Member(2, 0x30), At(4)),
            Set8(Member(3, 0x1a), Bits(4)),
            Set32(Member(3, 0x14), At(6)),
            Set32(Member(6, 0xd4), Zero),
            Set8(Member(4, 0x1a), Bits(8)),
            Set32(Member(4, 0x24), At(9)),
            Set32(Member(9, 0xd4), Bits(1)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x34),
            Region(2, 0x34),
            Region(3, 0x1b),
            Region(6, 0xd8),
            Region(4, 0x28),
            Region(9, 0xd8),
            Region(0, 4),
            Set32(Member(1, 0x30), At(3)),
            Set32(Member(2, 0x30), At(4)),
            Set8(Member(3, 0x1a), Bits(4)),
            Set32(Member(3, 0x14), At(6)),
            Set32(Member(6, 0xd4), Bits(0x8000_0000)),
            Set8(Member(4, 0x1a), Bits(8)),
            Set32(Member(4, 0x24), At(9)),
            Set32(Member(9, 0xd4), Bits(1)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x34),
            Region(2, 0x34),
            Region(3, 0x1b),
            Region(6, 0xd8),
            Region(4, 0x28),
            Region(9, 0xd8),
            Region(0, 4),
            Set32(Member(1, 0x30), At(3)),
            Set32(Member(2, 0x30), At(4)),
            Set8(Member(3, 0x1a), Bits(4)),
            Set32(Member(3, 0x14), At(6)),
            Set32(Member(6, 0xd4), Bits(0x5181_0200)),
            Set8(Member(4, 0x1a), Bits(8)),
            Set32(Member(4, 0x24), At(9)),
            Set32(Member(9, 0xd4), Bits(0x5181_0200)),
        ],
    ];
    Diff::new(entry!(0x00d0_bc80, simulation_operations::hkpcontinuoussimulation_get_step(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkp_continuous_simulation_advance_time_internal_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0)]),
            Region(2, 0x10),
            Region(0, 0x2c),
            Region(6, 0x10),
            Region(10, 0x10),
            Region(13, 0x10),
            Set32(Global(0x0126_835c), Sample(1)),
            Set32(Member(2, 4), Bits(0x8000_0000)),
            Set32(Member(2, 0xc), Bits(1)),
            Set32(Member(0, 0x28), Bits(1)),
            Set32(Member(6, 4), Bits(0xc000_0000)),
            Set32(Member(6, 0xc), Bits(0x8000_0001)),
            Set32(Member(10, 4), Bits(0x8000_0000)),
            Set32(Member(10, 0xc), Bits(1)),
            Set32(Member(13, 4), Bits(0xc000_0000)),
            Set32(Member(13, 0xc), Bits(0x8000_0001)),
            Answer(0x00fd_f044, &[At(2), At(6), At(10), At(13)]),
            Answer(0x00cf_8820, &[Bits(1)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(2, 0x10),
            Region(0, 0x38),
            Region(21, 0x10),
            Region(25, 0x10),
            Region(28, 0x10),
            Set32(Global(0x0126_835c), Sample(1)),
            Set32(Member(2, 4), Bits(0x8000_0000)),
            Set32(Member(2, 0xc), Bits(1)),
            Set32(Member(0, 0x28), Zero),
            Set32(Member(0, 0x34), Bits(1)),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Set32(Member(25, 4), Bits(0x8000_0000)),
            Set32(Member(25, 0xc), Bits(1)),
            Set32(Member(28, 4), Bits(0x8000_0000)),
            Set32(Member(28, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(2), At(21), At(25), At(28)]),
            Answer(0x00cf_89c0, &[Sample(19)]),
            Answer(0x00d0_e9c0, &[Bits(1)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(2, 0x10),
            Region(0, 0x38),
            Region(6, 0x10),
            Region(16, 0x10),
            Region(21, 0x10),
            Region(25, 0x10),
            Region(28, 0x10),
            Set32(Global(0x0126_835c), Sample(1)),
            Set32(Member(2, 4), Bits(0x8000_0000)),
            Set32(Member(2, 0xc), Bits(1)),
            Set32(Member(0, 0x28), Bits(8)),
            Set32(Member(6, 4), Bits(0xc000_0000)),
            Set32(Member(6, 0xc), Bits(0x8000_0001)),
            Set32(Member(16, 4), Bits(0x9800_0000)),
            Set32(Member(16, 0xc), Bits(0x9000_0001)),
            Set32(Member(0, 0x34), Bits(1)),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Set32(Member(25, 4), Bits(0x8000_0000)),
            Set32(Member(25, 0xc), Bits(1)),
            Set32(Member(28, 4), Bits(0x8000_0000)),
            Set32(Member(28, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(2), At(6), At(16), At(21), At(25), At(28)]),
            Answer(0x00cf_8820, &[Zero]),
            Answer(0x00cf_89c0, &[Sample(19)]),
            Answer(0x00d0_e9c0, &[Bits(1)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(2, 0x10),
            Region(0, 0x38),
            Region(6, 0x10),
            Region(16, 0x10),
            Region(35, 0x10),
            Set32(Global(0x0126_835c), Sample(1)),
            Set32(Member(2, 4), Bits(0x8000_0000)),
            Set32(Member(2, 0xc), Bits(1)),
            Set32(Member(0, 0x28), Bits(8)),
            Set32(Member(6, 4), Bits(0xc000_0000)),
            Set32(Member(6, 0xc), Bits(0x8000_0001)),
            Set32(Member(16, 4), Bits(0x9800_0000)),
            Set32(Member(16, 0xc), Bits(0x9000_0001)),
            Set32(Member(0, 0x34), Zero),
            Set32(Member(35, 4), Bits(0x6000_0000)),
            Set32(Member(35, 0xc), Bits(0x4000_0001)),
            Answer(0x00fd_f044, &[At(2), At(6), At(16), At(35)]),
            Answer(0x00cf_8820, &[Zero]),
            Answer(0x00cf_89c0, &[Sample(19)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(2, 0x10),
            Region(0, 0x38),
            Region(6, 0x10),
            Region(16, 0x10),
            Region(21, 0x10),
            Region(31, 0x10),
            Region(35, 0x10),
            Set32(Global(0x0126_835c), Sample(1)),
            Set32(Member(2, 4), Bits(0x8000_0000)),
            Set32(Member(2, 0xc), Bits(1)),
            Set32(Member(0, 0x28), Bits(8)),
            Set32(Member(6, 4), Bits(0xc000_0000)),
            Set32(Member(6, 0xc), Bits(0x8000_0001)),
            Set32(Member(16, 4), Bits(0x9800_0000)),
            Set32(Member(16, 0xc), Bits(0x9000_0001)),
            Set32(Member(0, 0x34), Bits(0x8000_0000)),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Set32(Member(31, 4), Bits(0xd000_0000)),
            Set32(Member(31, 0xc), Bits(0xc000_0001)),
            Set32(Member(35, 4), Bits(0x6000_0000)),
            Set32(Member(35, 0xc), Bits(0x4000_0001)),
            Answer(0x00fd_f044, &[At(2), At(6), At(16), At(21), At(31), At(35)]),
            Answer(0x00cf_8820, &[Zero]),
            Answer(0x00cf_89c0, &[Sample(19)]),
            Answer(0x00d0_e9c0, &[Zero]),
        ],
    ];
    Diff::new(
        entry!(0x00d0_ed10, simulation_operations::hkp_continuous_simulation_advance_time_internal(Ptr) -> u32),
    )
    .control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00fd_f044, 0x00cf_8820, 0x00cf_89c0, 0x00d0_e9c0])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkserializeutil_get_limit_paths() {
    const CASES: &[&[Setup]] = &[
        &[Arguments(&[At(0)]), Region(0, 4), Set8(Member(0, 0), Zero)],
        &[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set8(Member(0, 0), Bits(0x20)),
            Set8(Member(0, 1), Bits(0x20)),
            Set8(Member(0, 2), Zero),
        ],
    ];
    Diff::new(entry!(0x00d4_8420, simulation_operations::hkserializeutil_get_limit(u32) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn find_text_value_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cb_1130, &[Zero]),
        ],
        &[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(5, 4),
            Set8(Member(5, 0), Zero),
            Answer(0x00cb_1130, &[Bits(2)]),
            Answer(0x00cb_10d0, &[Sample(4)]),
            Answer(0x00d4_8420, &[At(5)]),
        ],
        &[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(5, 4),
            Region(7, 4),
            Set8(Member(5, 0), Bits(0x3d)),
            Set8(Member(7, 0), Zero),
            Answer(0x00cb_1130, &[Bits(2)]),
            Answer(0x00cb_10d0, &[Sample(4)]),
            Answer(0x00d4_8420, &[At(5), At(7)]),
        ],
        &[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(5, 4),
            Region(7, 4),
            Set8(Member(5, 0), Bits(0x3d)),
            Set8(Member(7, 0), Bits(0x22)),
            Answer(0x00cb_1130, &[Bits(2)]),
            Answer(0x00cb_10d0, &[Sample(4)]),
            Answer(0x00d4_8420, &[At(5), At(7)]),
            Answer(0x00cb_1140, &[Zero]),
        ],
        &[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(5, 4),
            Region(7, 4),
            Set8(Member(5, 0), Bits(0x3d)),
            Set8(Member(7, 0), Bits(0x22)),
            Answer(0x00cb_1130, &[Bits(2)]),
            Answer(0x00cb_10d0, &[Sample(4)]),
            Answer(0x00d4_8420, &[At(5), At(7)]),
            Answer(0x00cb_1140, &[Bits(1)]),
            Answer(0x00cb_0c50, &[Sample(10)]),
        ],
    ];
    Diff::new(entry!(0x00d4_8440, simulation_operations::find_text_value(u32, u32, u32) -> u32))
        .goes_by_address(&[
            0x00cb_1130,
            0x00cb_10d0,
            0x00d4_8420,
            0x00cb_1140,
            0x00cb_0c50,
        ])
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hk_server_debug_display_handler_add_geometry_instance_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0xc),
            Region(9, 4),
            Set32(Member(0, 4), Bits(1)),
            Answer(0x00fd_f05c, &[Sample(7)]),
            Answer(0x00d6_07e0, &[At(9)]),
            Answer(0x00fd_f100, &[Sample(11)]),
        ],
        &[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0xc),
            Set32(Member(0, 4), Zero),
            Answer(0x00fd_f05c, &[Sample(7)]),
            Answer(0x00fd_f100, &[Sample(11)]),
        ],
    ];
    Diff::new(entry!(0x00dd_97e0, simulation_operations::hk_server_debug_display_handler_add_geometry_instance(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00fd_f05c, 0x00d6_07e0, 0x00fd_f100])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hk_bool_get_offset_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0xc),
            Region(2, 0xc),
            Region(0, 4),
            Set32(Member(1, 8), Bits(0xbf80_2000)),
            Set32(Member(2, 8), Bits(0xff80_2127)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0xc),
            Region(2, 0xc),
            Region(0, 4),
            Set32(Member(1, 8), Bits(0xbf80_2000)),
            Set32(Member(2, 8), Bits(0x8000_2127)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0xc),
            Region(2, 0xc),
            Region(0, 4),
            Set32(Member(1, 8), Bits(0x3f80_2000)),
            Set32(Member(2, 8), Bits(0x8000_2127)),
        ],
        &[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0xc),
            Region(2, 0xc),
            Region(0, 4),
            Set32(Member(1, 8), Bits(0xc000_0409)),
            Set32(Member(2, 8), Bits(0xc000_0409)),
        ],
    ];
    Diff::new(entry!(0x00dd_cda0, simulation_operations::hk_bool_get_offset(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hk_calculate_penetration_depth_paths() {
    const CASES: &[&[Setup]] = &[
        &[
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
            Region(10, 0x10),
            Region(16, 0x10),
            Set32(Global(0x0126_835c), Sample(9)),
            Set32(Member(10, 4), Bits(0xa000_0000)),
            Set32(Member(10, 0xc), Bits(0x8000_0001)),
            Set32(Member(16, 4), Bits(0x8000_0000)),
            Set32(Member(16, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(10), At(16)]),
            Answer(0x00df_b1e0, &[Sample(13)]),
            Answer(0x00df_a940, &[Bits(3)]),
            Answer(0x00e2_db70, &[Sample(15)]),
        ],
        &[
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
            Region(10, 0x10),
            Region(16, 0x10),
            Set32(Global(0x0126_835c), Sample(9)),
            Set32(Member(10, 4), Bits(0xa000_0000)),
            Set32(Member(10, 0xc), Bits(0x8000_0001)),
            Set32(Member(16, 4), Bits(0x8000_0000)),
            Set32(Member(16, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(10), At(16)]),
            Answer(0x00df_b1e0, &[Sample(13)]),
            Answer(0x00df_a940, &[Zero]),
        ],
    ];
    Diff::new(entry!(0x00df_aac0, simulation_operations::hk_calculate_penetration_depth(u32, u32, Ptr, f32, u32, u32, u32, u32, u32) -> i32)).control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00fd_f044, 0x00df_b1e0, 0x00df_a940, 0x00e2_db70])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkgp_mesh_nearest_feature_policy_add_leaf_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(2, 0x14),
            Region(0, 0x24),
            Set32(Member(1, 0x20), At(2)),
            Set32(Member(0, 0x20), Bits(0xffa8_709e)),
            Answer(0x00de_9f10, &[Zero]),
        ],
        &[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(2, 0x14),
            Region(0, 0x54),
            Set32(Member(1, 0x20), At(2)),
            Set32(Member(0, 0x20), Bits(0xba80)),
            Answer(0x00de_9f10, &[Zero]),
        ],
        &[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(2, 0x14),
            Region(0, 0x24),
            Set32(Member(1, 0x20), At(2)),
            Set32(Member(0, 0x20), Bits(0xc044_1409)),
            Answer(0x00de_9f10, &[Bits(0x20a)]),
        ],
        &[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x24),
            Region(2, 0x14),
            Region(0, 0x24),
            Set32(Member(1, 0x20), At(2)),
            Set32(Member(0, 0x20), Bits(0x0040_4855)),
            Answer(0x00de_9f10, &[Bits(0x0040_4855)]),
        ],
    ];
    Diff::new(
        entry!(0x00e2_21e0, simulation_operations::hkgp_mesh_nearest_feature_policy_add_leaf(Ptr, Ptr) -> f32),
    )
    .control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00de_9f10])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn calc_brake_input_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), Sample(4)]),
            Region(2, 0xcd),
            Region(0, 0x15),
            Region(3, 0x10),
            Set8(Member(2, 0xcc), Bits(1)),
            Set8(Member(0, 0x14), Zero),
            Set32(Member(3, 0xc), Zero),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), Sample(4)]),
            Region(2, 0xcd),
            Region(0, 0x15),
            Region(3, 0x10),
            Set8(Member(2, 0xcc), Zero),
            Set32(Member(3, 0xc), Zero),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), Sample(4)]),
            Region(2, 0xcd),
            Region(0, 0x15),
            Region(3, 0x10),
            Set8(Member(2, 0xcc), Bits(1)),
            Set8(Member(0, 0x14), Bits(1)),
            Set32(Member(3, 0xc), Zero),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), Sample(4)]),
            Region(2, 0xcd),
            Region(0, 0x15),
            Region(3, 0x10),
            Set8(Member(2, 0xcc), Bits(1)),
            Set8(Member(0, 0x14), Bits(2)),
            Set32(Member(3, 0xc), Bits(0x0080_0001)),
        ],
    ];
    Diff::new(entry!(0x00e4_35a0, simulation_operations::calc_brake_input(Ptr, u32, Ptr, Ptr, u32) -> f32))
        .family(&HAVOK)
        .control_words(ROUNDING_BY_THREAD)
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn calc_main_steering_angle_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), At(4)]),
            Region(2, 0x20),
            Region(3, 0xc),
            Region(0, 0x10),
            Region(4, 4),
            Region(5, 0x1c0),
            Set32(Member(2, 0x18), At(5)),
            Set32(Member(5, 0x1b0), Bits(0x8000_0020)),
            Set32(Member(5, 0x1b4), Bits(0x0040_0000)),
            Set32(Member(5, 0x1b8), Bits(0x1000)),
            Set32(Member(0, 0xc), Bits(0x9000_0000)),
            Answer(0x00c7_f700, &[Sample(10)]),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2), At(3), At(4)]),
            Region(2, 0x20),
            Region(3, 0xc),
            Region(0, 0x10),
            Region(4, 4),
            Region(5, 0x1c0),
            Set32(Member(2, 0x18), At(5)),
            Set32(Member(5, 0x1b0), Bits(0x7f80_0004)),
            Set32(Member(5, 0x1b4), Bits(0x8000_0000)),
            Set32(Member(5, 0x1b8), Bits(0x8800_0001)),
            Set32(Member(0, 0xc), Bits(0x2204_0001)),
            Answer(0x00c7_f700, &[Sample(10)]),
        ],
    ];
    Diff::new(entry!(
        0x00e4_3f70,
        simulation_operations::calc_main_steering_angle(Ptr, u32, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00c7_f700])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkpprojectilegun_invoke_offset_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Bits(0x80d2_0004)]),
            Region(0, 0x34),
            Set32(Member(0, 0x30), Bits(0x8000_0003)),
        ],
        &[
            Arguments(&[At(0), Bits(0x80d2_0004)]),
            Region(0, 0x34),
            Region(3, 8),
            Region(4, 0x18),
            Region(7, 0x18),
            Set32(Member(0, 0x30), Bits(2)),
            Set32(Member(0, 0x2c), At(3)),
            Set32(Member(3, 0), At(4)),
            Set32(Member(4, 0x14), Bits(0xbf80_0001)),
            Set32(Member(3, 4), At(7)),
            Set32(Member(7, 0x14), Bits(0x7f93_bd00)),
        ],
        &[
            Arguments(&[At(0), Bits(0x80d2_0004)]),
            Region(0, 0x34),
            Region(3, 8),
            Region(4, 0x18),
            Region(7, 0x18),
            Set32(Member(0, 0x30), Bits(2)),
            Set32(Member(0, 0x2c), At(3)),
            Set32(Member(3, 0), At(4)),
            Set32(Member(4, 0x14), Bits(0x3f80_0001)),
            Set32(Member(3, 4), At(7)),
            Set32(Member(7, 0x14), Bits(0x7f93_bd00)),
            Answer(0x00e4_4c70, &[Sample(6)]),
        ],
    ];
    Diff::new(entry!(
        0x00e4_4da0,
        simulation_operations::hkpprojectilegun_invoke_offset(Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00e4_4c70])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_shape_cast_ray_impl_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
        Region(5, 0x10),
        Region(0, 0x14),
        Region(10, 0x10),
        Set32(Global(0x0126_835c), Sample(4)),
        Set32(Member(5, 4), Bits(0x8000_0000)),
        Set32(Member(5, 0xc), Bits(1)),
        Set32(Member(10, 4), Bits(0xf920_0000)),
        Set32(Member(10, 0xc), Bits(0xf900_0001)),
        Answer(0x00fd_f044, &[At(5), At(10)]),
        Answer(0x00cd_85c0, &[Sample(9)]),
    ]];
    Diff::new(
        entry!(0x00cd_8190, simulation_operations::hkp_sphere_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
    )
    .control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00fd_f044, 0x00cd_85c0])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hk_cpu_split_simulation_island_job_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[Sample(0), Sample(1), At(2)]),
        Region(4, 0x10),
        Region(2, 0x1c),
        Region(10, 0x10),
        Set32(Global(0x0126_835c), Sample(3)),
        Set32(Member(4, 4), Bits(0xe000_0000)),
        Set32(Member(4, 0xc), Bits(0xc000_0001)),
        Set32(Member(10, 4), Bits(0xc000_0000)),
        Set32(Member(10, 0xc), Bits(0x8000_0001)),
        Answer(0x00fd_f044, &[At(4), At(10)]),
        Answer(0x00d9_42f0, &[Sample(9)]),
        Answer(0x00d0_4e80, &[Sample(13)]),
    ]];
    Diff::new(
        entry!(0x00d9_4340, simulation_operations::hk_cpu_split_simulation_island_job(Ptr, u32, Ptr) -> u32),
    )
    .goes_by_address(&[0x00fd_f044, 0x00d9_42f0, 0x00d0_4e80])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hk_cpu_solve_apply_gravity_job_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), Sample(1), At(2)]),
        Region(4, 0x10),
        Region(0, 4),
        Region(2, 0x28),
        Region(11, 0x10),
        Set32(Global(0x0126_835c), Sample(3)),
        Set32(Member(4, 4), Bits(0x8000_0000)),
        Set32(Member(4, 0xc), Bits(1)),
        Set32(Member(11, 4), Bits(0xe000_0000)),
        Set32(Member(11, 0xc), Bits(0xc000_0001)),
        Answer(0x00fd_f044, &[At(4), At(11)]),
        Answer(0x00d8_9ed0, &[Sample(10)]),
        Answer(0x00d0_4e80, &[Sample(14)]),
    ]];
    Diff::new(entry!(0x00d9_44d0, simulation_operations::hk_cpu_solve_apply_gravity_job(Ptr, u32, Ptr) -> u32))
        .goes_by_address(&[0x00fd_f044, 0x00d8_9ed0, 0x00d0_4e80])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkpcpusolveconstraintsjobs_query_export_impulses_and_rhs_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), Sample(1), At(2)]),
        Region(4, 0x10),
        Region(2, 0x24),
        Region(0, 4),
        Region(7, 0x14),
        Region(13, 0x10),
        Set32(Global(0x0126_835c), Sample(3)),
        Set32(Member(4, 4), Bits(0x8000_0000)),
        Set32(Member(4, 0xc), Bits(1)),
        Set32(Member(2, 0x20), At(7)),
        Set32(Member(13, 4), Bits(0x8000_0000)),
        Set32(Member(13, 0xc), Bits(1)),
        Answer(0x00fd_f044, &[At(4), At(13)]),
        Answer(0x00df_0680, &[Sample(12)]),
        Answer(0x00d0_4e80, &[Sample(16)]),
    ]];
    Diff::new(entry!(0x00d9_4730, simulation_operations::hkpcpusolveconstraintsjobs_query_export_impulses_and_rhs(Ptr, u32, Ptr) -> u32)).goes_by_address(&[0x00fd_f044, 0x00df_0680, 0x00d0_4e80])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hk_cpu_build_accumulators_job_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[Sample(0), Sample(1), At(2)]),
        Region(4, 0x10),
        Region(2, 0x28),
        Region(8, 0x34),
        Region(13, 0x10),
        Set32(Global(0x0126_835c), Sample(3)),
        Set32(Member(4, 4), Bits(0xd800_0000)),
        Set32(Member(4, 0xc), Bits(0xd000_0001)),
        Set32(Member(2, 0x18), At(8)),
        Set32(Member(13, 4), Bits(0x4000_0000)),
        Set32(Member(13, 0xc), Bits(1)),
        Answer(0x00fd_f044, &[At(4), At(13)]),
        Answer(0x00d2_9830, &[Sample(12)]),
        Answer(0x00d0_4e80, &[Sample(16)]),
    ]];
    Diff::new(entry!(0x00d9_4df0, simulation_operations::hk_cpu_build_accumulators_job(Ptr, u32, Ptr) -> u32))
        .goes_by_address(&[0x00fd_f044, 0x00d2_9830, 0x00d0_4e80])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn initialize_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), At(1)]),
        Region(0, 0x10),
        Region(1, 4),
        Set32(Global(0x0104_da4c), Sample(6)),
    ]];
    Diff::new(entry!(0x00ce_1500, simulation_operations::initialize(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hk_cpu_solve_integrate_velocities_job_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), Sample(1), At(2)]),
        Region(4, 0x10),
        Region(0, 4),
        Region(2, 0x2d),
        Region(13, 0x10),
        Set32(Global(0x0126_835c), Sample(3)),
        Set32(Member(4, 4), Bits(0x8000_0000)),
        Set32(Member(4, 0xc), Bits(1)),
        Set32(Member(13, 4), Bits(0x8000_0000)),
        Set32(Member(13, 0xc), Bits(1)),
        Answer(0x00fd_f044, &[At(4), At(13)]),
        Answer(0x00d8_9f80, &[Sample(11)]),
        Answer(0x00d0_4e80, &[Sample(16)]),
    ]];
    Diff::new(
        entry!(0x00d9_4670, simulation_operations::hk_cpu_solve_integrate_velocities_job(Ptr, u32, Ptr) -> u32),
    )
    .goes_by_address(&[0x00fd_f044, 0x00d8_9f80, 0x00d0_4e80])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkkdtreebuilder_initialize_scale_float_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), At(1)]),
        Region(0, 0x10),
        Region(1, 0x10),
        Set32(Global(0x010c_d644), Sample(2)),
    ]];
    Diff::new(entry!(
        0x00df_3170,
        simulation_operations::hkkdtreebuilder_initialize_scale_float(u32, u32)
    ))
    .family(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    const CASES: &[&[Setup]] = &[&[Arguments(&[At(0), At(1)]), Region(1, 0xd8), Region(0, 0xd8)]];
    Diff::new(entry!(0x00e3_9300, simulation_operations::initialize_offset(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
        .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn hkp_world_memory_util_watch_heap_memory_paths() {
    const CASES: &[&[Setup]] = &[
        &[Arguments(&[Sample(0)]), Answer(0x00c9_3570, &[Zero])],
        &[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(4, 0x14),
            Region(5, 4),
            Set32(Member(4, 0x10), At(5)),
            Set32(Global(0x0126_9200), Zero),
            Answer(0x00c9_3570, &[Bits(4), At(2)]),
            Slot(2, 0xc, &[Sample(3)]),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 0x24, &[Bits(1)]),
        ],
        &[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(4, 0x14),
            Region(5, 4),
            Region(8, 0x10),
            Region(11, 4),
            Region(13, 0x10),
            Set32(Member(4, 0x10), At(5)),
            Set32(Global(0x0126_835c), Sample(7)),
            Set32(Member(8, 4), Bits(0x0a00_0000)),
            Set32(Member(8, 0xc), Bits(0x0800_0001)),
            Set32(Member(13, 4), Bits(0x8000_0000)),
            Set32(Member(13, 0xc), Bits(1)),
            Set32(Global(0x0126_9200), Zero),
            Answer(0x00c9_3570, &[Bits(4), At(2), At(11)]),
            Slot(2, 0xc, &[Sample(3)]),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 0x24, &[Zero]),
            Answer(0x00fd_f044, &[At(8), At(13)]),
            Slot(11, 0x10, &[Sample(12)]),
        ],
        &[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(4, 0x14),
            Region(5, 4),
            Region(8, 0x10),
            Region(11, 4),
            Region(13, 0x10),
            Set32(Member(4, 0x10), At(5)),
            Set32(Global(0x0126_835c), Sample(7)),
            Set32(Member(8, 4), Bits(0x0a00_0000)),
            Set32(Member(8, 0xc), Bits(0x0800_0001)),
            Set32(Member(13, 4), Bits(0x8000_0000)),
            Set32(Member(13, 0xc), Bits(1)),
            Set32(Global(0x0126_9200), Bits(1)),
            Answer(0x00c9_3570, &[Bits(4), At(2), At(11)]),
            Slot(2, 0xc, &[Sample(3)]),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 0x24, &[Zero]),
            Answer(0x00fd_f044, &[At(8), At(13)]),
            Slot(11, 0x10, &[Sample(12)]),
            Answer(0x00d8_8040, &[Sample(17)]),
        ],
    ];
    Diff::new(entry!(
        0x00d0_1d20,
        simulation_operations::hkp_world_memory_util_watch_heap_memory(Ptr)
    ))
    .goes_by_address(&[0x00c9_3570, 0x00c8_5750, 0x00fd_f044, 0x00d8_8040])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn build_tree_single_threaded_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x20),
            Region(1, 4),
            Region(7, 0x14),
            Region(8, 4),
            Region(3, 0x5c),
            Region(12, 4),
            Region(14, 0x14),
            Region(15, 4),
            Region(19, 0x10),
            Region(26, 0x10),
            Set32(Member(0, 0x1c), At(3)),
            Set32(Member(1, 0), Bits(1)),
            Set32(Member(7, 0x10), At(8)),
            Set32(Member(3, 0x58), At(12)),
            Set32(Member(14, 0x10), At(15)),
            Set32(Global(0x0126_835c), Sample(18)),
            Set32(Member(19, 4), Bits(0x8000_0000)),
            Set32(Member(19, 0xc), Bits(1)),
            Set32(Member(26, 4), Bits(0x8000_0000)),
            Set32(Member(26, 0xc), Bits(1)),
            Answer(0x00d9_df50, &[Sample(4)]),
            Answer(0x00d9_7850, &[Sample(6)]),
            Answer(0x00c8_5750, &[At(7), At(14)]),
            Slot(8, 8, &[Sample(9)]),
            Answer(0x00d9_e000, &[Sample(10)]),
            Answer(0x00d9_76d0, &[Sample(11)]),
            Slot(12, 0x40, &[Sample(13)]),
            Slot(15, 4, &[Zero]),
            Answer(0x00fd_f044, &[At(19), At(26)]),
            Answer(0x00d9_d800, &[Sample(22)]),
            Answer(0x00d9_dab0, &[Sample(23)]),
            Answer(0x00d9_db30, &[Sample(24)]),
            Answer(0x00d9_d840, &[Sample(25)]),
        ],
        &[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x20),
            Region(1, 4),
            Region(3, 0x5c),
            Region(12, 4),
            Region(14, 0x14),
            Region(15, 4),
            Region(19, 0x10),
            Region(26, 0x10),
            Set32(Member(0, 0x1c), At(3)),
            Set32(Member(1, 0), Zero),
            Set32(Member(3, 0x58), At(12)),
            Set32(Member(14, 0x10), At(15)),
            Set32(Global(0x0126_835c), Sample(18)),
            Set32(Member(19, 4), Bits(0x8000_0000)),
            Set32(Member(19, 0xc), Bits(1)),
            Set32(Member(26, 4), Bits(0x8000_0000)),
            Set32(Member(26, 0xc), Bits(1)),
            Answer(0x00d9_df50, &[Sample(4)]),
            Answer(0x00d9_e000, &[Sample(10)]),
            Answer(0x00d9_76d0, &[Sample(11)]),
            Slot(12, 0x40, &[Sample(13)]),
            Answer(0x00c8_5750, &[At(14)]),
            Slot(15, 4, &[Zero]),
            Answer(0x00fd_f044, &[At(19), At(26)]),
            Answer(0x00d9_d800, &[Sample(22)]),
            Answer(0x00d9_dab0, &[Sample(23)]),
            Answer(0x00d9_db30, &[Sample(24)]),
            Answer(0x00d9_d840, &[Sample(25)]),
        ],
        &[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x20),
            Region(1, 4),
            Region(3, 0x5c),
            Region(12, 4),
            Region(14, 0x14),
            Region(15, 4),
            Region(19, 0x10),
            Region(26, 0x10),
            Set32(Member(0, 0x1c), At(3)),
            Set32(Member(1, 0), Zero),
            Set32(Member(3, 0x58), At(12)),
            Set32(Member(14, 0x10), At(15)),
            Set32(Global(0x0126_835c), Sample(18)),
            Set32(Member(19, 4), Bits(0x8000_0000)),
            Set32(Member(19, 0xc), Bits(1)),
            Set32(Member(26, 4), Bits(0x8000_0000)),
            Set32(Member(26, 0xc), Bits(1)),
            Answer(0x00d9_df50, &[Sample(4)]),
            Answer(0x00d9_e000, &[Sample(10)]),
            Answer(0x00d9_76d0, &[Sample(11)]),
            Slot(12, 0x40, &[Sample(13)]),
            Answer(0x00c8_5750, &[At(14)]),
            Slot(15, 4, &[Bits(1)]),
            Answer(0x00d9_7970, &[Sample(17)]),
            Answer(0x00fd_f044, &[At(19), At(26)]),
            Answer(0x00d9_d800, &[Sample(22)]),
            Answer(0x00d9_dab0, &[Sample(23)]),
            Answer(0x00d9_db30, &[Sample(24)]),
            Answer(0x00d9_d840, &[Sample(25)]),
        ],
    ];
    Diff::new(entry!(
        0x00d0_a560,
        simulation_operations::build_tree_single_threaded(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[
        0x00d9_df50,
        0x00d9_7850,
        0x00c8_5750,
        0x00d9_e000,
        0x00d9_76d0,
        0x00fd_f044,
        0x00d9_d800,
        0x00d9_dab0,
        0x00d9_db30,
        0x00d9_d840,
        0x00d9_7970,
    ])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_continuous_simulation_advance_time_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0)]),
            Region(0, 0x44),
            Set32(Member(0, 0x20), Bits(0x8154_0690)),
            Set32(Member(0, 0x14), Bits(0x8154_0690)),
            Set32(Member(0, 0x40), Zero),
            Set32(Global(0x0126_9200), Bits(1)),
            Answer(0x00d0_ed10, &[Sample(1)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(0, 0x24),
            Set32(Member(0, 0x20), Bits(0x0154_0690)),
            Set32(Member(0, 0x14), Bits(0x8154_0690)),
            Answer(0x00d0_ed10, &[Sample(1)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(0, 0x44),
            Region(5, 0x7c),
            Set32(Member(0, 0x20), Bits(0x8154_0690)),
            Set32(Member(0, 0x14), Bits(0x8154_0690)),
            Set32(Member(0, 0x40), Bits(0x400)),
            Set32(Member(0, 0xc), At(5)),
            Set32(Global(0x0126_9200), Bits(1)),
            Answer(0x00d0_ed10, &[Sample(1)]),
            Slot(0, 0x40, &[Sample(7)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(0, 0x44),
            Region(5, 0x16c),
            Set32(Member(0, 0x20), Bits(0x8154_0690)),
            Set32(Member(0, 0x14), Bits(0x8154_0690)),
            Set32(Member(0, 0x40), Bits(0x400)),
            Set32(Member(0, 0xc), At(5)),
            Set32(Global(0x0126_9200), Bits(5)),
            Set32(Member(5, 0x168), Zero),
            Answer(0x00d0_ed10, &[Sample(1)]),
            Slot(0, 0x40, &[Sample(7)]),
        ],
        &[
            Arguments(&[At(0)]),
            Region(0, 0x44),
            Region(5, 0x16c),
            Region(11, 0x10),
            Region(15, 0x10),
            Set32(Member(0, 0x20), Bits(0x8154_0690)),
            Set32(Member(0, 0x14), Bits(0x8154_0690)),
            Set32(Member(0, 0x40), Bits(0x400)),
            Set32(Member(0, 0xc), At(5)),
            Set32(Global(0x0126_9200), Bits(5)),
            Set32(Member(5, 0x168), Bits(0x8000_0000)),
            Set32(Global(0x0126_835c), Sample(10)),
            Set32(Member(11, 4), Bits(0x4000_0000)),
            Set32(Member(11, 0xc), Bits(1)),
            Set32(Member(15, 4), Bits(0x3000_0000)),
            Set32(Member(15, 0xc), Bits(0x2000_0001)),
            Answer(0x00d0_ed10, &[Sample(1)]),
            Slot(0, 0x40, &[Sample(7)]),
            Answer(0x00fd_f044, &[At(11), At(15)]),
            Answer(0x00d0_1380, &[Sample(14)]),
        ],
    ];
    Diff::new(entry!(0x00d0_fe00, simulation_operations::hkp_continuous_simulation_advance_time(Ptr) -> u32))
        .control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00d0_ed10, 0x00fd_f044, 0x00d0_1380])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn hkp_shape_collection_get_maximum_projection_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1)]),
            Region(3, 0x10),
            Region(0, 0x14),
            Region(14, 0x10),
            Set32(Global(0x0126_835c), Sample(2)),
            Set32(Member(3, 4), Bits(0x4000_0000)),
            Set32(Member(3, 0xc), Bits(8)),
            Set32(Global(0x0104_e148), Bits(0xffb1_81c1)),
            Set32(Member(14, 4), Bits(0x4000_0000)),
            Set32(Member(14, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(3), At(14)]),
            SlotAt(Member(0, 0x10), 128, 8, &[Bits(u32::MAX)]),
        ],
        &[
            Arguments(&[At(0), Sample(1)]),
            Region(3, 0x10),
            Region(0, 0x14),
            Region(8, 4),
            Region(11, 4),
            Region(14, 0x10),
            Set32(Global(0x0126_835c), Sample(2)),
            Set32(Member(3, 4), Bits(0x4000_0000)),
            Set32(Member(3, 0xc), Bits(8)),
            Set32(Global(0x0104_e148), Bits(0xffb0_8000)),
            Set32(Member(14, 4), Bits(0x4000_0000)),
            Set32(Member(14, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(3), At(14)]),
            SlotAt(Member(0, 0x10), 128, 8, &[Bits(0xc20e_7503)]),
            SlotAt(Member(0, 0x10), 128, 0x14, &[At(8), At(11)]),
            Slot(8, 0xc, &[Bits(0x0391_0000)]),
            SlotAt(
                Member(0, 0x10),
                128,
                0xc,
                &[Bits(0xc20e_7503), Bits(u32::MAX)],
            ),
            Slot(11, 0xc, &[Bits(0x0001_8040)]),
        ],
    ];
    Diff::new(
        entry!(0x00d2_16e0, simulation_operations::hkp_shape_collection_get_maximum_projection(Ptr, Ptr) -> f32),
    )
    .family(&HAVOK)
    .control_words(ROUNDING_BY_THREAD)
.goes_by_address(&[0x00fd_f044])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn update_in_order_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), Zero, Sample(3)]),
            Region(5, 0x10),
            Region(1, 0x28),
            Region(0, 0x14),
            Region(21, 0x10),
            Set32(Global(0x0126_835c), Sample(4)),
            Set32(Member(5, 4), Bits(0xa000_0000)),
            Set32(Member(5, 0xc), Bits(0x8000_0001)),
            Set32(Member(1, 0x24), Bits(1)),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(5), At(21)]),
            SlotAt(Member(0, 0x10), 128, 8, &[Bits(u32::MAX)]),
        ],
        &[
            Arguments(&[At(0), At(1), At(2), Sample(3)]),
            Region(5, 0x10),
            Region(1, 0x28),
            Region(0, 0x14),
            Region(8, 4),
            Region(10, 4),
            Region(2, 0xc),
            Region(12, 4),
            Region(16, 4),
            Region(21, 0x10),
            Set32(Global(0x0126_835c), Sample(4)),
            Set32(Member(5, 4), Bits(0xa000_0000)),
            Set32(Member(5, 0xc), Bits(0x8000_0001)),
            Set32(Member(1, 0x24), At(8)),
            Set8(Member(10, 0), Bits(0x80)),
            Set8(Member(16, 0), Zero),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(5), At(21)]),
            SlotAt(Member(0, 0x10), 128, 8, &[Bits(0xfee7_ffff)]),
            Slot(8, 0, &[At(10), At(16)]),
            SlotAt(Member(0, 0x10), 128, 0x14, &[At(12)]),
            Slot(12, 0x24, &[Sample(14)]),
            SlotAt(
                Member(0, 0x10),
                128,
                0xc,
                &[Bits(0xfee7_ffff), Bits(u32::MAX)],
            ),
        ],
        &[
            Arguments(&[At(0), At(1), At(2), Sample(3)]),
            Region(5, 0x10),
            Region(1, 0x28),
            Region(0, 0x14),
            Region(2, 0xc),
            Region(12, 4),
            Region(18, 4),
            Region(21, 0x10),
            Set32(Global(0x0126_835c), Sample(4)),
            Set32(Member(5, 4), Bits(0xa000_0000)),
            Set32(Member(5, 0xc), Bits(0x8000_0001)),
            Set32(Member(1, 0x24), Zero),
            Set32(Member(21, 4), Bits(0x8000_0000)),
            Set32(Member(21, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(5), At(21)]),
            SlotAt(Member(0, 0x10), 128, 8, &[Bits(0xfee7_ffff)]),
            SlotAt(Member(0, 0x10), 128, 0x14, &[At(12), At(18)]),
            Slot(12, 0x24, &[Sample(14)]),
            SlotAt(
                Member(0, 0x10),
                128,
                0xc,
                &[Bits(0xfee7_ffff), Bits(u32::MAX)],
            ),
            Slot(18, 0x24, &[Sample(19)]),
        ],
    ];
    Diff::new(entry!(
        0x00d2_17d0,
        simulation_operations::update_in_order(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .goes_by_address(&[0x00fd_f044])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_collection_agent_linear_cast_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(7, 0x10),
            Region(1, 0xc),
            Region(10, 4),
            Region(0, 0x14),
            Region(23, 0x10),
            Set32(Global(0x0126_835c), Sample(6)),
            Set32(Member(7, 4), Bits(0x8000_0000)),
            Set32(Member(7, 0xc), Bits(1)),
            Set32(Member(1, 0), At(10)),
            Set32(Member(0, 0x10), Bits(0x8000_0001)),
            Set32(Member(0, 0xc), Bits(0x8000_0000)),
            Set32(Member(23, 4), Bits(0x8000_0000)),
            Set32(Member(23, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(7), At(23)]),
            Slot(10, 0x10, &[Zero]),
        ],
        &[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(7, 0x10),
            Region(1, 0xc),
            Region(10, 4),
            Region(0, 0x14),
            Region(14, 0x10),
            Region(11, 4),
            Region(17, 4),
            Region(21, 4),
            Region(23, 0x10),
            Set32(Global(0x0126_835c), Sample(6)),
            Set32(Member(7, 4), Bits(0x8000_0000)),
            Set32(Member(7, 0xc), Bits(1)),
            Set32(Member(1, 0), At(10)),
            Set32(Member(0, 0x10), Bits(2)),
            Set32(Member(0, 0xc), At(14)),
            Set32(Member(14, 4), At(17)),
            Set32(Member(14, 0xc), At(21)),
            Set32(Member(23, 4), Bits(0x8000_0000)),
            Set32(Member(23, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(7), At(23)]),
            Slot(10, 0x10, &[At(11)]),
            Slot(11, 0x14, &[Sample(16), Sample(20)]),
            Slot(17, 0x14, &[Sample(18)]),
            Slot(21, 0x14, &[Sample(22)]),
        ],
    ];
    Diff::new(entry!(
        0x00d4_3aa0,
        simulation_operations::hkp_shape_collection_agent_linear_cast(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .goes_by_address(&[0x00fd_f044])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_collection_agent_get_penetrations_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Zero]),
            Region(6, 0x10),
            Region(1, 0xc),
            Region(9, 4),
            Region(0, 0x14),
            Region(23, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0x4000_0000)),
            Set32(Member(6, 0xc), Bits(1)),
            Set32(Member(1, 0), At(9)),
            Set32(Member(0, 0x10), Bits(0x8000_0001)),
            Set32(Member(0, 0xc), Bits(0x8000_0000)),
            Set32(Member(23, 4), Bits(0xe000_0000)),
            Set32(Member(23, 0xc), Bits(0xc000_0001)),
            Answer(0x00fd_f044, &[At(6), At(23)]),
            Slot(9, 0x10, &[Zero]),
        ],
        &[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), At(4)]),
            Region(6, 0x10),
            Region(1, 0xc),
            Region(9, 4),
            Region(0, 0x14),
            Region(13, 0x10),
            Region(10, 4),
            Region(16, 4),
            Region(4, 5),
            Region(21, 4),
            Region(23, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0x4000_0000)),
            Set32(Member(6, 0xc), Bits(1)),
            Set32(Member(1, 0), At(9)),
            Set32(Member(0, 0x10), Bits(2)),
            Set32(Member(0, 0xc), At(13)),
            Set32(Member(13, 4), At(16)),
            Set8(Member(4, 4), Zero),
            Set32(Member(13, 0xc), At(21)),
            Set32(Member(23, 4), Bits(0xe000_0000)),
            Set32(Member(23, 0xc), Bits(0xc000_0001)),
            Answer(0x00fd_f044, &[At(6), At(23)]),
            Slot(9, 0x10, &[At(10)]),
            Slot(10, 0x14, &[Sample(15), Sample(20)]),
            Slot(16, 0xc, &[Sample(17)]),
            Slot(21, 0xc, &[Sample(22)]),
        ],
        &[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), At(4)]),
            Region(6, 0x10),
            Region(1, 0xc),
            Region(9, 4),
            Region(0, 0x14),
            Region(13, 8),
            Region(10, 4),
            Region(16, 4),
            Region(4, 5),
            Region(23, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0x4000_0000)),
            Set32(Member(6, 0xc), Bits(1)),
            Set32(Member(1, 0), At(9)),
            Set32(Member(0, 0x10), Bits(1)),
            Set32(Member(0, 0xc), At(13)),
            Set32(Member(13, 4), At(16)),
            Set8(Member(4, 4), Bits(0x80)),
            Set32(Member(23, 4), Bits(0xe000_0000)),
            Set32(Member(23, 0xc), Bits(0xc000_0001)),
            Answer(0x00fd_f044, &[At(6), At(23)]),
            Slot(9, 0x10, &[At(10)]),
            Slot(10, 0x14, &[Sample(15)]),
            Slot(16, 0xc, &[Sample(17)]),
        ],
    ];
    Diff::new(entry!(
        0x00d4_3cd0,
        simulation_operations::hkp_shape_collection_agent_get_penetrations(Ptr, Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .goes_by_address(&[0x00fd_f044])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_dashpot_action_apply_action_paths() {
    const CASES: &[&[Setup]] = &[&[
        Arguments(&[At(0), At(1)]),
        Region(3, 0x10),
        Region(1, 0xc),
        Region(0, 0x60),
        Region(7, 0x1c0),
        Region(8, 0x1c0),
        Region(32, 0x10),
        Set32(Global(0x0126_835c), Sample(2)),
        Set32(Member(3, 4), Bits(0xf000_0000)),
        Set32(Member(3, 0xc), Bits(0xe000_0001)),
        Set32(Member(0, 0x18), At(7)),
        Set32(Member(0, 0x1c), At(8)),
        Set32(Global(0x010d_09b8), Sample(9)),
        Set32(Global(0x010d_09bc), Sample(10)),
        Set32(Global(0x0101_2054), Sample(27)),
        Set32(Member(32, 4), Bits(0x5200_0000)),
        Set32(Member(32, 0xc), Bits(0x5000_0001)),
        Answer(0x00fd_f044, &[At(3), At(32)]),
        Answer(0x00c7_f640, &[Sample(11), Sample(12)]),
        Answer(0x00c9_c1d0, &[Sample(28), Sample(30)]),
        SlotAt(Member(7, 0xe0), 128, 0x50, &[Sample(29)]),
        SlotAt(Member(8, 0xe0), 129, 0x50, &[Sample(31)]),
    ]];
    Diff::new(entry!(
        0x00d4_da60,
        simulation_operations::hkp_dashpot_action_apply_action(Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00fd_f044, 0x00c7_f640, 0x00c9_c1d0])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_shape_display_viewer_post_simulation_callback_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1)]),
            Region(3, 0x10),
            Region(0, 0x35),
            Region(9, 0x10),
            Prefix(0, 0x2c),
            Set32(Global(0x0126_835c), Sample(2)),
            Set32(Member(3, 4), Bits(0xe000_0000)),
            Set32(Member(3, 0xc), Bits(0xc000_0001)),
            Set8(Member(0, 0x34), Bits(1)),
            Set32(Member(9, 4), Bits(0xd000_0000)),
            Set32(Member(9, 0xc), Bits(0xc000_0001)),
            Answer(0x00fd_f044, &[At(3), At(9)]),
            SlotAt(Before(0, 0x2c), 128, 0x10, &[Sample(8)]),
        ],
        &[
            Arguments(&[At(0), Sample(1)]),
            Region(3, 0x10),
            Region(0, 0x35),
            Region(9, 0x10),
            Prefix(0, 0x2c),
            Set32(Global(0x0126_835c), Sample(2)),
            Set32(Member(3, 4), Bits(0xe000_0000)),
            Set32(Member(3, 0xc), Bits(0xc000_0001)),
            Set8(Member(0, 0x34), Zero),
            Set32(Member(9, 4), Bits(0xd000_0000)),
            Set32(Member(9, 0xc), Bits(0xc000_0001)),
            Answer(0x00fd_f044, &[At(3), At(9)]),
        ],
    ];
    Diff::new(entry!(
        0x00d6_5520,
        simulation_operations::hkp_shape_display_viewer_post_simulation_callback(Ptr, u32)
    ))
    .family(&HAVOK)
    .goes_by_address(&[0x00fd_f044])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_gsk_base_agent_get_closest_points_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[Sample(0), At(1), At(2), At(3), At(4)]),
            Region(6, 0x10),
            Region(2, 0xc),
            Region(1, 0xc),
            Region(3, 0xc),
            Region(4, 4),
            Region(17, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0xb000_0000)),
            Set32(Member(6, 0xc), Bits(0xa000_0001)),
            Set32(Member(17, 4), Bits(0xb000_0000)),
            Set32(Member(17, 0xc), Bits(0xa000_0001)),
            Answer(0x00fd_f044, &[At(6), At(17)]),
            Answer(0x00cb_22f0, &[Sample(11)]),
            Answer(0x00da_bca0, &[Zero]),
            Slot(4, 4, &[Sample(16)]),
        ],
        &[
            Arguments(&[Sample(0), At(1), At(2), At(3), Bits(0x3434_0000)]),
            Region(6, 0x10),
            Region(2, 0xc),
            Region(1, 0xc),
            Region(3, 0xc),
            Region(17, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0xb000_0000)),
            Set32(Member(6, 0xc), Bits(0xa000_0001)),
            Set32(Member(17, 4), Bits(0xb000_0000)),
            Set32(Member(17, 0xc), Bits(0xa000_0001)),
            Answer(0x00fd_f044, &[At(6), At(17)]),
            Answer(0x00cb_22f0, &[Sample(11)]),
            Answer(0x00da_bca0, &[Bits(0x8000_0000)]),
        ],
    ];
    Diff::new(entry!(
        0x00da_c9e0,
        simulation_operations::hkp_gsk_base_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x00fd_f044, 0x00cb_22f0, 0x00da_bca0])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

#[test]
fn hkp_pair_collision_filter_is_collision_enabled_ov2_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), At(1), Zero, Zero]),
            Region(0, 0x38),
            Region(4, 0xc),
            Region(5, 4),
            Region(1, 4),
            Set32(Member(0, 0x34), At(4)),
            Set8(Member(5, 0), Zero),
            SlotAt(Member(4, 8), 128, 4, &[At(5)]),
        ],
        &[
            Arguments(&[At(0), Bits(0x3431_0000), At(2), At(3)]),
            Region(0, 0x38),
            Region(2, 0x19),
            Region(3, 0x19),
            Set32(Member(0, 0x34), Zero),
            Set8(Member(2, 0x18), Zero),
            Set8(Member(3, 0x18), Zero),
            Answer(0x00de_f3d0, &[Sample(12)]),
        ],
        &[
            Arguments(&[At(0), Bits(0x3431_0000), At(2), At(3)]),
            Region(0, 0x38),
            Region(4, 0xc),
            Region(5, 4),
            Region(2, 0x19),
            Region(3, 0x19),
            Set32(Member(0, 0x34), At(4)),
            Set8(Member(5, 0), Bits(0x40)),
            Set8(Member(2, 0x18), Zero),
            Set8(Member(3, 0x18), Zero),
            SlotAt(Member(4, 8), 128, 4, &[At(5)]),
            Answer(0x00de_f3d0, &[Sample(12)]),
        ],
        &[
            Arguments(&[At(0), Bits(0x3431_0000), At(2), At(3)]),
            Region(0, 0x38),
            Region(4, 0xc),
            Region(5, 4),
            Region(2, 0x19),
            Region(3, 0x19),
            Set32(Member(0, 0x34), At(4)),
            Set8(Member(5, 0), Bits(0x40)),
            Set8(Member(2, 0x18), Bits(1)),
            Set8(Member(3, 0x18), Zero),
            SlotAt(Member(4, 8), 128, 4, &[At(5)]),
            Answer(0x00de_f3d0, &[Sample(12)]),
        ],
        &[
            Arguments(&[At(0), Bits(0x3431_0000), At(2), At(3)]),
            Region(0, 0x38),
            Region(4, 0xc),
            Region(5, 4),
            Region(2, 0x19),
            Region(3, 0x19),
            Set32(Member(0, 0x34), At(4)),
            Set8(Member(5, 0), Bits(0x40)),
            Set8(Member(2, 0x18), Bits(1)),
            Set8(Member(3, 0x18), Bits(1)),
            SlotAt(Member(4, 8), 128, 4, &[At(5)]),
            Answer(0x00de_f3d0, &[Sample(12)]),
        ],
    ];
    Diff::new(entry!(0x00de_f450, simulation_operations::hkp_pair_collision_filter_is_collision_enabled_ov2(Ptr, u32, u32, u32) -> u32)).goes_by_address(&[0x00de_f3d0])
.inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
.setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
.run().assert_same();
}

#[test]
fn step_vehicles_synchronously_paths() {
    const CASES: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Sample(1), At(2), Sample(3), Sample(4)]),
            Region(6, 0x10),
            Region(0, 4),
            Region(11, 4),
            Region(13, 0x14),
            Region(2, 4),
            Region(26, 0x14),
            Region(30, 4),
            Region(32, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0x8000_0000)),
            Set32(Member(6, 0xc), Bits(1)),
            Set32(Member(32, 4), Bits(0x8000_0000)),
            Set32(Member(32, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(6), At(32)]),
            Slot(0, 0x1c, &[Sample(9)]),
            Slot(0, 0x20, &[Sample(10)]),
            Answer(0x00c8_5750, &[At(11), At(13), At(26), At(30)]),
            Answer(0x00c8_5620, &[Bits(1)]),
            Answer(0x00d0_4350, &[Sample(16)]),
            Answer(0x00e4_2940, &[Sample(17)]),
            Slot(0, 0x24, &[Sample(18)]),
            Answer(0x00c9_11a0, &[Sample(19)]),
            Slot(2, 0xc, &[Sample(20)]),
            Answer(0x00d0_51b0, &[Sample(21)]),
            Slot(2, 0x10, &[Sample(22)]),
            Answer(0x00d0_4380, &[Sample(23)]),
            Answer(0x00c9_11b0, &[Sample(24)]),
            Answer(0x00d0_4370, &[Sample(25)]),
            Answer(0x00c8_5660, &[Sample(28)]),
            Slot(0, 0x28, &[Sample(29)]),
        ],
        &[
            Arguments(&[At(0), Sample(1), At(2), Sample(3), Sample(4)]),
            Region(6, 0x10),
            Region(0, 4),
            Region(11, 4),
            Region(13, 0x14),
            Region(2, 4),
            Region(26, 0x14),
            Region(30, 4),
            Region(32, 0x10),
            Set32(Global(0x0126_835c), Sample(5)),
            Set32(Member(6, 4), Bits(0x8000_0000)),
            Set32(Member(6, 0xc), Bits(1)),
            Set32(Member(32, 4), Bits(0x8000_0000)),
            Set32(Member(32, 0xc), Bits(1)),
            Answer(0x00fd_f044, &[At(6), At(32)]),
            Slot(0, 0x1c, &[Sample(9)]),
            Slot(0, 0x20, &[Sample(10)]),
            Answer(0x00c8_5750, &[At(11), At(13), At(26), At(30)]),
            Answer(0x00c8_5620, &[Zero]),
            Answer(0x00e4_2940, &[Sample(17)]),
            Slot(0, 0x24, &[Sample(18)]),
            Answer(0x00c9_11a0, &[Sample(19)]),
            Slot(2, 0xc, &[Sample(20)]),
            Answer(0x00d0_51b0, &[Sample(21)]),
            Slot(2, 0x10, &[Sample(22)]),
            Answer(0x00d0_4380, &[Sample(23)]),
            Answer(0x00c9_11b0, &[Sample(24)]),
            Answer(0x00d0_4370, &[Sample(25)]),
            Answer(0x00c8_5660, &[Sample(28)]),
            Slot(0, 0x28, &[Sample(29)]),
        ],
    ];
    Diff::new(entry!(
        0x00e4_2960,
        simulation_operations::step_vehicles_synchronously(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[
        0x00fd_f044,
        0x00c8_5750,
        0x00c8_5620,
        0x00d0_4350,
        0x00e4_2940,
        0x00c9_11a0,
        0x00d0_51b0,
        0x00d0_4380,
        0x00c9_11b0,
        0x00d0_4370,
        0x00c8_5660,
    ])
    .inputs(&[Input::Of(&PATHS[..CASES.len()]), Input::Of(SEEDS)])
    .setup(|e, c| world(e, CASES[c.word(0) as usize], c.word(1)))
    .run()
    .assert_same();
}

const MEMORY_ROUTER: u32 = 0x00c8_5750;
const COPY_BYTES: u32 = 0x00cb_1260;
fn atom_source(e: &mut Engine, size: u32, constructor: Option<u32>, seed: u32) -> Vec<u32> {
    super::havok_allocator(e);
    let source = e.mem.alloc(size);
    for index in 0..size {
        e.mem.set_u8(
            source + index,
            index.wrapping_mul(STRIDE).wrapping_add(seed) as u8,
        );
    }
    if let Some(address) = constructor {
        let alternate = e.mem.alloc(size);
        e.register_double(address, move |_, a| {
            super::ret(if seed & 1 == 0 { a[0] } else { alternate })
        });
    }
    vec![source]
}

#[test]
fn copy_constraint_atoms_ball_and_socket() {
    const SIZE: u32 = 0x50;
    const CONSTRUCTOR: u32 = 0x00d5_4290;
    Diff::new(entry!(0x00d8_5360, simulation_operations::copy_constraint_atoms_ball_and_socket(Ptr) -> Ptr))
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run().assert_same();
}

#[test]
fn copy_constraint_atoms_hinge() {
    const SIZE: u32 = 0xb0;
    const CONSTRUCTOR: u32 = 0x00cb_e7b0;
    Diff::new(entry!(0x00d8_53a0, simulation_operations::copy_constraint_atoms_hinge(Ptr) -> Ptr))
        .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn copy_constraint_atoms_limited_hinge() {
    const SIZE: u32 = 0xe0;
    const CONSTRUCTOR: u32 = 0x00cb_9090;
    Diff::new(
        entry!(0x00d8_53f0, simulation_operations::copy_constraint_atoms_limited_hinge(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_point_to_path() {
    const SIZE: u32 = 0xb0;
    const CONSTRUCTOR: u32 = 0x00de_e750;
    Diff::new(
        entry!(0x00d8_5440, simulation_operations::copy_constraint_atoms_point_to_path(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_prismatic() {
    const SIZE: u32 = 0xd0;
    const CONSTRUCTOR: u32 = 0x00d4_fe80;
    Diff::new(
        entry!(0x00d8_5490, simulation_operations::copy_constraint_atoms_prismatic(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_ragdoll() {
    const SIZE: u32 = 0x140;
    const CONSTRUCTOR: u32 = 0x00cd_f2f0;
    Diff::new(
        entry!(0x00d8_54e0, simulation_operations::copy_constraint_atoms_ragdoll(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_stiff_spring() {
    const SIZE: u32 = 0x50;
    const CONSTRUCTOR: u32 = 0x00d4_f0f0;
    Diff::new(
        entry!(0x00d8_5530, simulation_operations::copy_constraint_atoms_stiff_spring(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_wheel() {
    const SIZE: u32 = 0x160;
    const CONSTRUCTOR: u32 = 0x00d4_edc0;
    Diff::new(entry!(0x00d8_5570, simulation_operations::copy_constraint_atoms_wheel(Ptr) -> Ptr))
        .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn copy_constraint_atoms_dual_transform() {
    const SIZE: u32 = 0xb0;
    const CONSTRUCTOR: u32 = 0x00d8_4bd0;
    Diff::new(entry!(0x00d8_55c0, simulation_operations::copy_constraint_atoms_dual_transform(Ptr) -> Ptr))
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES])
.translation_calls_plainly(&[CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, None, c.word(0)))
    .run().assert_same();
}

#[test]
fn copy_constraint_atoms_short_block() {
    const SIZE: u32 = 0x80;
    const CONSTRUCTOR: u32 = 0x00de_efd0;
    Diff::new(
        entry!(0x00d8_5610, simulation_operations::copy_constraint_atoms_short_block(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_hinge_limits() {
    const SIZE: u32 = 0xa0;
    const CONSTRUCTOR: u32 = 0x00d5_2fc0;
    Diff::new(
        entry!(0x00d8_5660, simulation_operations::copy_constraint_atoms_hinge_limits(Ptr) -> Ptr),
    )
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn copy_constraint_atoms_ragdoll_limits() {
    const SIZE: u32 = 0xc0;
    const CONSTRUCTOR: u32 = 0x00d4_f2a0;
    Diff::new(entry!(0x00d8_56b0, simulation_operations::copy_constraint_atoms_ragdoll_limits(Ptr) -> Ptr))
    .goes_by_address(&[MEMORY_ROUTER, COPY_BYTES, CONSTRUCTOR])
    .inputs(&[Input::Of(SEEDS)])
    .setup(|e, c| atom_source(e, SIZE, Some(CONSTRUCTOR), c.word(0)))
    .run().assert_same();
}
