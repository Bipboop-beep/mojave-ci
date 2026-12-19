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

use engine_typed::dispatch::{object_callbacks, DISPATCH};

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(
        0x0080_0740,
        object_callbacks::initialize_offset(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2ac),
                Set32(Member(0, 0x29c), Zero),
                Set32(Member(0, 0x2a0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x2a4),
                Set32(Member(0, 0x29c), Bits(0xbf80_0000)),
                Set32(Member(0, 0x2a0), Bits(0xbf80_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(
        0x0080_0900,
        object_callbacks::update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2c0),
                Region(5, 4),
                Region(9, 4),
                Set32(Member(0, 0x2b8), Zero),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Zero),
                Set32(Member(5, 0), Zero),
                Set8(Member(0, 0x2b5), Bits(2)),
                Set32(Member(9, 0), Zero),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Zero),
                Answer(0x0040_3e20, &[At(5), At(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3f80_0000)]),
                Region(0, 0x2c0),
                Region(5, 4),
                Set32(Member(0, 0x2b8), Bits(0x3f80_0000)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x3ff0_0000)),
                Set32(Member(5, 0), Bits(0x3f80_0000)),
                Set8(Member(0, 0x2b5), Zero),
                Answer(0x0040_3e20, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0000)]),
                Region(0, 0x2c0),
                Region(5, 4),
                Region(9, 4),
                Region(14, 4),
                Region(16, 4),
                Set32(Member(0, 0x2b8), Bits(0xbf80_0000)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xbff0_0000)),
                Set32(Member(5, 0), Bits(0xbf80_0000)),
                Set8(Member(0, 0x2b5), Bits(1)),
                Set32(Member(9, 0), Bits(0xbf80_0000)),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0xbff0_0000)),
                Answer(0x0040_3e20, &[At(5), At(9), At(14), At(16)]),
                Answer(0x0080_0650, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2c0),
                Region(5, 4),
                Set32(Member(0, 0x2b8), Bits(0x3f80_0000)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Zero),
                Set32(Member(5, 0), Zero),
                Set8(Member(0, 0x2b5), Zero),
                Answer(0x0040_3e20, &[At(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_set_pointer_paths() {
    Diff::new(entry!(
        0x0080_0ed0,
        object_callbacks::update_set_pointer(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0xc), Bits(0x8000_0002)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Bits(2)),
                Answer(0x0066_b0d0, &[Sample(3), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_test_get_sound_paths() {
    Diff::new(entry!(0x0082_d150, object_callbacks::tes_data_handler_test_get_sound(u32, Ptr, Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Bits(1), Zero, Zero]), Set32(Global(0x011c_3f2c),Sample(4)), Answer(0x0046_15d0, &[Zero])], &[Arguments(&[Sample(0), Zero, Zero, Zero]), Set32(Global(0x011c_3f2c),Sample(4)), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1)])], &[Arguments(&[Sample(0), Bits(0x4000_0000), At(2), At(3)]), Region(9,8), Region(2,4), Region(12,8), Region(14,8), Region(16,8), Region(3,4), Set32(Global(0x011c_3f2c),Sample(4)), Set32(Member(9,4),Zero), Set32(Member(2,0),Bits(3)), Set32(Member(12,4),Bits(1)), Set32(Member(14,4),Bits(0x800)), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1), Sample(7)]), Answer(0x0040_6d30, &[Sample(8)]), Answer(0x004e_75d0, &[At(9), At(12), At(14), At(16)]), Answer(0x005e_39b0, &[Sample(18)])], &[Arguments(&[Sample(0), Bits(0x4000_0000), At(2), At(3)]), Region(9,8), Region(2,4), Region(12,8), Region(14,8), Region(16,8), Region(3,4), Set32(Global(0x011c_3f2c),Sample(4)), Set32(Member(9,4),Bits(0x40)), Set32(Member(2,0),Bits(3)), Set32(Member(12,4),Bits(1)), Set32(Member(14,4),Bits(0x800)), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1), Sample(7)]), Answer(0x0040_6d30, &[Sample(8)]), Answer(0x004e_75d0, &[At(9), At(12), At(14), At(16)]), Answer(0x005e_39b0, &[Sample(18)])], &[Arguments(&[Sample(0), Bits(0x4000_0000), At(2), At(3)]), Region(9,8), Region(2,4), Region(12,8), Region(14,8), Region(16,8), Region(3,4), Set32(Global(0x011c_3f2c),Sample(4)), Set32(Member(9,4),Zero), Set32(Member(2,0),Zero), Set32(Member(12,4),Bits(1)), Set32(Member(14,4),Bits(0x800)), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1), Sample(7)]), Answer(0x0040_6d30, &[Sample(8)]), Answer(0x004e_75d0, &[At(9), At(12), At(14), At(16)]), Answer(0x005e_39b0, &[Sample(18)])], &[Arguments(&[Sample(0), Bits(0x4000_0000), At(2), At(3)]), Region(9,8), Region(2,4), Region(12,8), Region(14,8), Region(16,8), Region(3,4), Set32(Global(0x011c_3f2c),Sample(4)), Set32(Member(9,4),Zero), Set32(Member(2,0),Zero), Set32(Member(12,4),Zero), Set32(Member(14,4),Bits(0x800)), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1), Sample(7)]), Answer(0x0040_6d30, &[Sample(8)]), Answer(0x004e_75d0, &[At(9), At(12), At(14), At(16)]), Answer(0x005e_39b0, &[Sample(18)])], &[Arguments(&[Sample(0), Bits(0x4000_0000), At(2), At(3)]), Region(9,8), Region(2,4), Region(12,8), Region(14,8), Region(16,8), Region(3,4), Set32(Global(0x011c_3f2c),Sample(4)), Set32(Member(9,4),Zero), Set32(Member(2,0),Zero), Set32(Member(12,4),Zero), Set32(Member(14,4),Zero), Answer(0x0046_15d0, &[Bits(0x8000_0000)]), Answer(0x0051_1840, &[Bits(1), Sample(7)]), Answer(0x0040_6d30, &[Sample(8)]), Answer(0x004e_75d0, &[At(9), At(12), At(14), At(16)]), Answer(0x005e_39b0, &[Sample(18)])]], false).run().assert_same();
}

#[test]
fn initialize_paths() {
    Diff::new(entry!(0x0083_d8b0, object_callbacks::initialize(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .goes_by_address(&[0x0040_39c0])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_37b0, &[Sample(2)]),
                    Answer(0x0040_37f0, &[Sample(4)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0040_39c0, &[Sample(17)]),
                    Answer(0x0040_47f0, &[Sample(18)]),
                    Answer(0x0040_37d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), At(3)),
                    Set8(Member(3, 0), Zero),
                    Set8(Member(3, 1), Bits(0x7b)),
                    Answer(0x0040_37b0, &[Sample(2)]),
                    Answer(0x0040_37f0, &[Sample(4)]),
                    Answer(0x0040_48e0, &[Bits(0x8000_0000), Bits(3), Bits(1), Zero]),
                    Answer(0x0083_da30, &[At(7)]),
                    Answer(0x0040_39c0, &[Sample(17)]),
                    Answer(0x0040_47f0, &[Sample(18)]),
                    Answer(0x0040_37d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Set32(Member(0, 0), At(3)),
                    Set8(Member(3, 0), Bits(0x7d)),
                    Set8(Member(3, 1), Bits(0x7b)),
                    Answer(0x0040_37b0, &[Sample(2)]),
                    Answer(0x0040_37f0, &[Sample(4)]),
                    Answer(0x0040_48e0, &[Bits(0x8000_0000), Bits(3), Bits(1), Zero]),
                    Answer(0x0040_39c0, &[Sample(17)]),
                    Answer(0x0040_47f0, &[Sample(18)]),
                    Answer(0x0040_37d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Set32(Member(0, 0), At(3)),
                    Set8(Member(3, 0), Bits(0x7b)),
                    Set8(Member(3, 1), Bits(0x7d)),
                    Answer(0x0040_37b0, &[Sample(2)]),
                    Answer(0x0040_37f0, &[Sample(4)]),
                    Answer(0x0040_48e0, &[Bits(0x8000_0000), Bits(3), Bits(1), Zero]),
                    Answer(0x0040_39c0, &[Sample(17)]),
                    Answer(0x0040_47f0, &[Sample(18)]),
                    Answer(0x0040_37d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(15, 4),
                    Set32(Member(0, 0), At(3)),
                    Set8(Member(3, 0), Bits(0x7b)),
                    Set8(Member(3, 1), Bits(0x7d)),
                    Answer(0x0040_37b0, &[Sample(2)]),
                    Answer(0x0040_37f0, &[Sample(4)]),
                    Answer(0x0040_48e0, &[Bits(0x8000_0000), Bits(3), Bits(1), Bits(1)]),
                    Answer(0x0083_da30, &[At(15)]),
                    Answer(0x0040_39c0, &[Sample(17)]),
                    Answer(0x0040_47f0, &[Sample(18)]),
                    Answer(0x0040_37d0, &[Sample(19)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_enum_pins_update_interface_id_paths() {
    Diff::new(entry!(0x009f_9fe0, object_callbacks::c_enum_pins_update_interface_id(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]), Answer(0x009f_9980, &[Zero, Bits(1)]), Answer(0x009f_ceb0, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]), Answer(0x009f_9980, &[Bits(0x8000_0000)]), Answer(0x009f_ceb0, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,4), Answer(0x009f_9980, &[Zero, Zero])]], false).run().assert_same();
}

#[test]
fn c_enum_media_types_update_interface_id_paths() {
    Diff::new(entry!(0x009f_a120, object_callbacks::c_enum_media_types_update_interface_id(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]), Answer(0x009f_9980, &[Zero, Bits(1)]), Answer(0x009f_ceb0, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]), Answer(0x009f_9980, &[Bits(0x8000_0000)]), Answer(0x009f_ceb0, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,4), Answer(0x009f_9980, &[Zero, Zero])]], false).run().assert_same();
}

#[test]
fn initialize_2_paths() {
    Diff::new(entry!(0x009f_d270, object_callbacks::initialize_2(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(5, 0xc),
                    Region(8, 8),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 4), At(8)),
                    Answer(0x0040_1000, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(5, 0xc),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 4), Zero),
                    Answer(0x0040_1000, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Region(2, 0xc),
                    Region(7, 8),
                    Set32(Member(0, 0x14), At(2)),
                    Set32(Member(0, 4), At(7)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_globals_paths() {
    Diff::new(entry!(0x009f_ea2a, object_callbacks::initialize_globals() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011a_621c), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Answer(0x00fd_f0b0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Set32(Global(0x011a_6224), Sample(6)),
                    Set32(Global(0x011a_622c), Zero),
                    Answer(0x00fd_f0b0, &[Bits(0x2000_0000)]),
                    Answer(0x00fd_f0ac, &[Bits(0x00ff_3d00)]),
                    Answer(0x00ff_3d00, &[Bits(0x00ff_3d04)]),
                    Answer(0x00ff_3d04, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Answer(0x00fd_f0b0, &[Bits(0x2000_0000)]),
                    Answer(0x00fd_f0ac, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Answer(0x00fd_f0b0, &[Bits(0x2000_0000)]),
                    Answer(0x00fd_f0ac, &[Bits(0x00ff_3d00)]),
                    Answer(0x00ff_3d00, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Set32(Global(0x011a_6224), Sample(6)),
                    Set32(Global(0x011a_622c), Bits(0x8000_0000)),
                    Set32(Global(0x011a_6234), Zero),
                    Answer(0x00fd_f0b0, &[Bits(0x2000_0000)]),
                    Answer(0x00fd_f0ac, &[Bits(0x00ff_3d00)]),
                    Answer(0x00ff_3d00, &[Bits(0x00ff_3d04), Zero]),
                    Answer(0x00ff_3d04, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011a_621c), Zero),
                    Set32(Global(0x011a_6220), Sample(2)),
                    Set32(Global(0x011a_6224), Sample(6)),
                    Set32(Global(0x011a_622c), Bits(0x8000_0000)),
                    Set32(Global(0x011a_6228), Sample(9)),
                    Set32(Global(0x011a_6234), Zero),
                    Answer(0x00fd_f0b0, &[Bits(0x2000_0000)]),
                    Answer(0x00fd_f0ac, &[Bits(0x00ff_3d00)]),
                    Answer(0x00ff_3d00, &[Bits(0x00ff_3d04), Bits(0x40)]),
                    Answer(0x00ff_3d04, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn memory_manager_deallocate_paths() {
    Diff::new(entry!(
        0x00a8_4ca0,
        object_callbacks::memory_manager_deallocate(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Bits(0x8000_0000)),
                Set32(Member(0, 0x44), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Region(1, 0x94),
                Set32(Member(0, 0x40), At(1)),
                Set32(Member(0, 0x44), Bits(2)),
                Answer(0x00aa_4060, &[Sample(4), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_in_order_paths() {
    Diff::new(entry!(0x00b4_3e70, object_callbacks::update_in_order(u32, i32, u32, u32) -> i32))
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Bits(8), Zero, Zero])],
                &[
                    Arguments(&[Bits(1), Bits(8), At(2), Zero]),
                    Region(2, 4),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Zero),
                ],
                &[
                    Arguments(&[Bits(1), Bits(8), At(2), Zero]),
                    Region(2, 4),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                ],
                &[
                    Arguments(&[Zero, Bits(8), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(8), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x2c),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Answer(0x00ff_3d00, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x28), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0x30),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x1c), Bits(0x343b_0000)),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x00b4_3db0, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x28), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0x30),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x24), Bits(0x4000_0000)),
                    Set32(Member(0, 0x1c), Bits(0x343b_0000)),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x00b4_3db0, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x28), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0x30),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x00ff_3d00, &[At(11)]),
                    Answer(0x00b4_3db0, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0xc),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x1c), Bits(0x343b_0000)),
                    Set32(Member(0, 0x34), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0800_0000), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0xc),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0x1c), Bits(0x343b_0000)),
                    Set32(Member(0, 0x34), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000), At(2), Bits(0x38)]),
                    Region(2, 4),
                    Region(0, 0x38),
                    Region(11, 0xc),
                    Set8(Member(2, 0), Bits(1)),
                    Set8(Global(0x011a_d4ac), Bits(1)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d04)),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x34), Bits(0x8000_0000)),
                    Answer(0x00ff_3d00, &[At(11)]),
                    Answer(0x00ff_3d04, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_memcpy_paths() {
    Diff::new(entry!(0x00b4_5c00, object_callbacks::update_memcpy(u32, u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Answer(0x00ff_3d00, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x20),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Bits(2)),
                    Set32(Member(2, 0x1c), Zero),
                    Set32(Member(2, 0x20), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(2, 0x1c), Zero),
                    Set32(Member(2, 0x20), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00ff_3d00, &[Bits(1)]),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(2, 0x20), Bits(1)),
                    Set32(Member(2, 0x28), Zero),
                    Set32(Member(2, 0x24), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00ff_3d00, &[Bits(1)]),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(2, 0x1c), Bits(0x10)),
                    Set32(Member(2, 0x20), Bits(1)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00ff_3d00, &[Bits(0x0004_0000)]),
                    Answer(0x00ec_44d0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8400_1400)]),
                    Region(0, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(2, 0x1c), Bits(0x19)),
                    Set32(Member(2, 0x20), Bits(0x9248_8003)),
                    Set32(Member(2, 0x28), Bits(0x7fff_eedc)),
                    Set32(Member(0, 0x10), Bits(0xf3ff_93fe)),
                    Answer(0x00ff_3d00, &[Bits(0x8000_0000)]),
                    Answer(0x00ec_44d0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xf6d2_2698)]),
                    Region(0, 0x20),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Bits(0x10)),
                    Set32(Member(2, 0x20), Bits(0xd4d2_2698)),
                    Set32(Member(2, 0x28), Bits(0x3000_0000)),
                    Set32(Member(2, 0x24), Zero),
                    Set32(Member(0, 0x10), Bits(0x5200_0000)),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xf6d2_2698)]),
                    Region(0, 0x20),
                    Region(2, 0x30),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x2c), Bits(0x10)),
                    Set32(Member(2, 0x20), Bits(0xa4da_2698)),
                    Set32(Member(2, 0x28), Bits(0x0008_0000)),
                    Set32(Member(2, 0x24), Bits(0xc000_0000)),
                    Set32(Member(0, 0x10), Bits(0x5200_0000)),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_in_order_2_paths() {
    Diff::new(entry!(0x00b4_5db0, object_callbacks::update_in_order_2(u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x30),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set32(Member(1, 0x2c), Zero),
                    Set32(Member(0, 0x34), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x30),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x00ff_3d00, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(1, 0x30),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(0, 0x34), Bits(0x8000_0000)),
                    Answer(0x00ff_3d00, &[Sample(5), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_limit_paths() {
    Diff::new(entry!(0x00b4_60e0, object_callbacks::get_limit(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(3)),
                    Set8(Member(1, 0), Zero),
                    Set8(Member(1, 1), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(2)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(3)),
                    Set8(Member(1, 0), Zero),
                    Set8(Member(1, 1), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_memcpy_2_paths() {
    Diff::new(entry!(0x00b4_61c0, object_callbacks::update_memcpy_2(u32, u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Bits(0x80), Zero])],
                &[
                    Arguments(&[Bits(0x80), At(1)]),
                    Region(1, 0x24),
                    Set32(Member(1, 0x1c), Bits(1)),
                    Set32(Member(1, 0x20), Zero),
                ],
                &[
                    Arguments(&[Bits(0x80), At(1)]),
                    Region(1, 0x28),
                    Set32(Member(1, 0x1c), Bits(1)),
                    Set32(Member(1, 0x20), Bits(0x8000_0000)),
                    Set32(Member(1, 0x24), Zero),
                ],
                &[
                    Arguments(&[Bits(0x80), At(1)]),
                    Region(1, 0x2c),
                    Set32(Member(1, 0x1c), Bits(1)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x24), Bits(0x8000_0000)),
                    Answer(0x00ff_3d00, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x80), At(1)]),
                    Region(1, 0x2c),
                    Region(2, 0x30),
                    Set32(Member(1, 0x1c), At(2)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x24), Bits(0x00ff_3d04)),
                    Set32(Member(2, 0x2c), Bits(1)),
                    Answer(0x00ff_3d00, &[Bits(0x8000_0000), Zero]),
                    Answer(0x00ff_3d04, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(2, 0x68),
                    Region(0, 0x38),
                    Region(6, 0x68),
                    Set32(Member(1, 0x1c), At(2)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x24), Bits(0x00ff_3d04)),
                    Set32(Member(2, 0x2c), Zero),
                    Answer(0x00ff_3d00, &[At(6)]),
                    Answer(0x00ec_44d0, &[Sample(35)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(2, 0x68),
                    Region(0, 0x38),
                    Region(6, 0x68),
                    Set32(Member(1, 0x1c), At(2)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x24), Bits(0x00ff_3d04)),
                    Set32(Member(2, 0x2c), Bits(0x8000_0000)),
                    Answer(0x00ff_3d00, &[At(6), Bits(0x1000_0000)]),
                    Answer(0x00ec_44d0, &[Sample(35), Sample(42)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_in_order_3_paths() {
    Diff::new(entry!(0x00b4_7370, object_callbacks::update_in_order_3(u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 0x40),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 4), Bits(0x71)),
                    Set32(Member(1, 8), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x3c), Bits(1)),
                    Set32(Member(1, 0x38), Bits(1)),
                    Set32(Member(1, 0x30), Bits(1)),
                    Answer(
                        0x00ff_3d00,
                        &[Sample(6), Sample(8), Sample(10), Sample(12), Sample(13)],
                    ),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 0x40),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 4), Bits(0x2a)),
                    Set32(Member(1, 8), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x3c), Bits(1)),
                    Set32(Member(1, 0x38), Bits(1)),
                    Set32(Member(1, 0x30), Bits(1)),
                    Answer(
                        0x00ff_3d00,
                        &[Sample(6), Sample(8), Sample(10), Sample(12), Sample(13)],
                    ),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 0x40),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 4), Bits(0x29a)),
                    Set32(Member(1, 8), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x3c), Bits(1)),
                    Set32(Member(1, 0x38), Bits(1)),
                    Set32(Member(1, 0x30), Bits(1)),
                    Answer(
                        0x00ff_3d00,
                        &[Sample(6), Sample(8), Sample(10), Sample(12), Sample(13)],
                    ),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 8),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 4), Bits(0x0100_029a)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 0x40),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 4), Bits(0x29a)),
                    Set32(Member(1, 8), Zero),
                    Set32(Member(0, 0x24), Bits(0x00ff_3d00)),
                    Set32(Member(1, 0x3c), Zero),
                    Set32(Member(1, 0x38), Bits(1)),
                    Set32(Member(1, 0x30), Zero),
                    Answer(0x00ff_3d00, &[Sample(10), Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_memcpy_3_paths() {
    Diff::new(entry!(0x00b4_7490, object_callbacks::update_memcpy_3(u32, u32) -> i32))
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[
                    Arguments(&[Bits(1), At(1)]),
                    Region(1, 0x20),
                    Set32(Member(1, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(0, 0x38),
                    Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Answer(0x00ff_3d00, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(0, 0x38),
                    Region(30, 0x1698),
                    Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(30, 0x30), Bits(1)),
                    Set32(Member(30, 0x38), Bits(0x8000)),
                    Set32(Member(30, 0x3c), Bits(0x80)),
                    Set32(Member(30, 8), Zero),
                    Answer(
                        0x00ff_3d00,
                        &[At(30), Bits(1), Bits(0x8000), Bits(0x80), Zero],
                    ),
                    Answer(0x00ec_44d0, &[Sample(31)]),
                    Answer(0x00b4_7370, &[Sample(44)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(0, 0x38),
                    Region(30, 0x1698),
                    Set32(Member(1, 0x1c), Bits(0x8000_0000)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(30, 0x30), Zero),
                    Set32(Member(30, 0x38), Bits(0x8000)),
                    Set32(Member(30, 0x3c), Bits(0x80)),
                    Set32(Member(30, 8), Zero),
                    Answer(0x00ff_3d00, &[At(30), Zero, Bits(0x8000), Bits(0x80), Zero]),
                    Answer(0x00ec_44d0, &[Sample(31)]),
                    Answer(0x00b4_7370, &[Sample(44)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x38),
                    Region(0, 0x38),
                    Region(30, 0x16a0),
                    Region(2, 0x40),
                    Set32(Member(1, 0x1c), At(2)),
                    Set32(Member(1, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(0, 0x20), Bits(0x00ff_3d00)),
                    Set32(Member(30, 0x30), Bits(0x40)),
                    Set32(Member(30, 0x38), Bits(0x8000)),
                    Set32(Member(30, 0x3c), Bits(0x80)),
                    Set32(Member(30, 8), Bits(0x8000_0000)),
                    Answer(
                        0x00ff_3d00,
                        &[
                            At(30),
                            Bits(0x40),
                            Bits(0x8000),
                            Bits(0x80),
                            Bits(0x8000_0000),
                        ],
                    ),
                    Answer(
                        0x00ec_44d0,
                        &[Sample(31), Sample(46), Sample(48), Sample(50), Sample(53)],
                    ),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_2_paths() {
    Diff::new(entry!(
        0x00b4_dca0,
        object_callbacks::update_2(u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero, Bits(1)]),
                Region(0, 0x16b0),
                Region(6, 0x14),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x10)),
                Answer(0x00b4_dbe0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, Zero]),
                Region(0, 0x16b0),
                Answer(0x00b4_dbe0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2), Zero]),
                Region(0, 0x16b0),
                Region(1, 4),
                Region(6, 0x12),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x10)),
                Answer(0x00b4_dbe0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_material_emittance_mult_controller_create_object_paths() {
    Diff::new(entry!(0x00bc_3190, object_callbacks::bs_material_emittance_mult_controller_create_object() -> u32)).with_paths(&[&[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[]), Region(0,4), Answer(0x00aa_13e0, &[At(0)]), Answer(0x00a5_7640, &[Sample(1)])]], false).run().assert_same();
}

#[test]
fn bs_material_emittance_mult_controller_get_viewer_strings_paths() {
    Diff::new(entry!(0x00bc_31f0, object_callbacks::bs_material_emittance_mult_controller_get_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,0x10), Set32(Global(0x0120_1f90),Sample(3)), Set16(Member(1,0xa),Bits(8)), Set16(Member(1,8),Bits(1)), Set16(Member(1,0xe),Bits(1)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ad30, &[Sample(8)]), Answer(0x0096_ae90, &[Sample(9)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0xc), Set32(Global(0x0120_1f90),Sample(3)), Set16(Member(1,0xa),Bits(8)), Set16(Member(1,8),Bits(0x4001)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ae90, &[Sample(9)])]], false).goes_by_address(&[0x00a7_d330]).run().assert_same();
}

#[test]
fn bs_refraction_fire_period_controller_create_object_paths() {
    Diff::new(entry!(0x00bc_33f0, object_callbacks::bs_refraction_fire_period_controller_create_object() -> u32)).with_paths(&[&[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[]), Region(0,4), Answer(0x00aa_13e0, &[At(0)]), Answer(0x00a5_7640, &[Sample(1)])]], false).run().assert_same();
}

#[test]
fn bs_refraction_fire_period_controller_get_viewer_strings_paths() {
    Diff::new(entry!(0x00bc_3450, object_callbacks::bs_refraction_fire_period_controller_get_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,0x10), Set32(Global(0x0120_1f9c),Sample(3)), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(1)), Set16(Member(1,0xe),Bits(0x10)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ad30, &[Sample(8)]), Answer(0x0096_ae90, &[Sample(9)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0xc), Set32(Global(0x0120_1f9c),Sample(3)), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(0x4001)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ae90, &[Sample(9)])]], false).goes_by_address(&[0x00a7_d330]).run().assert_same();
}

#[test]
fn bs_refraction_strength_controller_create_object_paths() {
    Diff::new(entry!(0x00bc_36a0, object_callbacks::bs_refraction_strength_controller_create_object() -> u32)).with_paths(&[&[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[]), Region(0,4), Answer(0x00aa_13e0, &[At(0)]), Answer(0x00a5_7640, &[Sample(1)])]], false).run().assert_same();
}

#[test]
fn bs_refraction_strength_controller_get_viewer_strings_paths() {
    Diff::new(entry!(0x00bc_3700, object_callbacks::bs_refraction_strength_controller_get_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,0x10), Set32(Global(0x0120_1fa8),Sample(3)), Set16(Member(1,0xa),Bits(0x44)), Set16(Member(1,8),Bits(5)), Set16(Member(1,0xe),Bits(0x1000)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ad30, &[Sample(8)]), Answer(0x0096_ae90, &[Sample(9)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0xc), Set32(Global(0x0120_1fa8),Sample(3)), Set16(Member(1,0xa),Bits(0x44)), Set16(Member(1,8),Bits(0x8005)), Answer(0x00a5_76c0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ae90, &[Sample(9)])]], false).goes_by_address(&[0x00a7_d330]).run().assert_same();
}

#[test]
fn volumetric_fog_shader_property_update_shader_property_viewer_strings_paths() {
    Diff::new(entry!(0x00bc_3960, object_callbacks::volumetric_fog_shader_property_update_shader_property_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,0x10), Set32(Global(0x0120_1fb0),Sample(3)), Set16(Member(1,0xa),Bits(0x1120)), Set16(Member(1,8),Bits(0x1021)), Set16(Member(1,0xe),Bits(4)), Answer(0x00ba_9890, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ad30, &[Sample(8), Sample(11)]), Answer(0x0096_ae90, &[Sample(9), Sample(12)]), Answer(0x00a6_9720, &[Sample(10)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0xc), Set32(Global(0x0120_1fb0),Sample(3)), Set16(Member(1,0xa),Bits(0x1120)), Set16(Member(1,8),Bits(0x9021)), Answer(0x00ba_9890, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ae90, &[Sample(9), Sample(12)]), Answer(0x00a6_9720, &[Sample(10)])]], false).goes_by_address(&[0x00a7_d330]).run().assert_same();
}

#[test]
fn update_effect_step_paths() {
    Diff::new(entry!(
        0x00c0_5180,
        object_callbacks::update_effect_step(Ptr, Ptr, u32)
    ))
    .family(&DISPATCH)
    .goes_by_address(&[0x00a9_0180])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(10, 0xcc),
                Set32(Member(1, 8), At(10)),
                Answer(0x00ba_3f90, &[Sample(3)]),
                Answer(0x00a9_0180, &[Sample(4)]),
                Answer(0x00aa_3e40, &[Bits(1)]),
                Answer(0x00b8_a9e0, &[Sample(6)]),
                Answer(0x00b8_ab10, &[Sample(7)]),
                Answer(0x00ba_3aa0, &[Sample(8)]),
                Answer(0x00ba_3b10, &[Sample(9)]),
                Answer(0x00ba_3c70, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(10, 0xcc),
                Set32(Member(1, 8), At(10)),
                Answer(0x00ba_3f90, &[Sample(3)]),
                Answer(0x00a9_0180, &[Sample(4)]),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00b8_ab10, &[Sample(7)]),
                Answer(0x00ba_3aa0, &[Sample(8)]),
                Answer(0x00ba_3b10, &[Sample(9)]),
                Answer(0x00ba_3c70, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tall_grass_tri_strips_update_strips_get_viewer_strings_paths() {
    Diff::new(entry!(0x00c1_a5a0, object_callbacks::tall_grass_tri_strips_update_strips_get_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0xc6), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(0x200)), Set16(Member(1,0xe),Bits(0x2000)), Answer(0x00a7_1e70, &[Sample(2)]), Answer(0x00a7_fb20, &[Sample(3)]), Answer(0x0096_ad30, &[Sample(7), Sample(11)]), Answer(0x0096_ae90, &[Sample(8), Sample(12)]), Answer(0x00a7_d490, &[Sample(10)])], &[Arguments(&[At(0), At(1)]), Region(1,0xc), Region(0,0xc6), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(0x8200)), Answer(0x00a7_1e70, &[Sample(2)]), Answer(0x00a7_fb20, &[Sample(3)]), Answer(0x0096_ae90, &[Sample(8), Sample(12)]), Answer(0x00a7_d490, &[Sample(10)])]], false).goes_by_address(&[0x00a7_1e70, 0x00a7_d490]).run().assert_same();
}

#[test]
fn tall_grass_tri_shape_update_shape_get_viewer_strings_paths() {
    Diff::new(entry!(0x00c1_a740, object_callbacks::tall_grass_tri_shape_update_shape_get_viewer_strings(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0xc6), Set16(Member(1,0xa),Bits(4)), Set16(Member(1,8),Bits(4)), Set16(Member(1,0xe),Zero), Answer(0x00a7_4690, &[Sample(2)]), Answer(0x00a7_fb20, &[Sample(3)]), Answer(0x0096_ad30, &[Sample(7), Sample(11)]), Answer(0x0096_ae90, &[Sample(8), Sample(12)]), Answer(0x00a7_d490, &[Sample(10)])], &[Arguments(&[At(0), At(1)]), Region(1,0xc), Region(0,0xc6), Set16(Member(1,0xa),Bits(4)), Set16(Member(1,8),Bits(0x8004)), Answer(0x00a7_4690, &[Sample(2)]), Answer(0x00a7_fb20, &[Sample(3)]), Answer(0x0096_ae90, &[Sample(8), Sample(12)]), Answer(0x00a7_d490, &[Sample(10)])]], false).goes_by_address(&[0x00a7_4690, 0x00a7_d490]).run().assert_same();
}

#[test]
fn bs_attach_points_save_binary_paths() {
    Diff::new(entry!(
        0x00c6_5210,
        object_callbacks::bs_attach_points_save_binary(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a),
                Set16(Member(0, 0x18), Zero),
                Answer(0x00a7_b2c0, &[Sample(2)]),
                Answer(0x0044_adf0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a),
                Region(5, 8),
                Set16(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x10), At(5)),
                Answer(0x00a7_b2c0, &[Sample(2)]),
                Answer(0x0044_adf0, &[Sample(4)]),
                Answer(0x00a6_41f0, &[Sample(7), Sample(8), Sample(10), Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_pose_array_dtor_paths() {
    Diff::new(entry!(
        0x00cc_1520,
        object_callbacks::bhk_pose_array_dtor(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 4),
                Prefix(3, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), At(3)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00ec_5fce, &[Sample(5)]),
                Answer(0x00aa_4060, &[Sample(6)]),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 4),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), At(7)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(7, 0), Bits(1)),
                Answer(0x00aa_4060, &[Sample(10), Sample(13)]),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), Bits(0x3437_0000)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_4060, &[Sample(13)]),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 8),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), At(7)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), Bits(1)),
                Answer(0x00aa_4060, &[Sample(10), Sample(12), Sample(13)]),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 8),
                Set32(ThreadLocal(0x2b4), Sample(2)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x14), At(7)),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), Zero),
                Answer(0x00aa_4060, &[Sample(10), Sample(13)]),
                Answer(0x00a5_d3d0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ios_base_callfns_paths() {
    Diff::new(entry!(
        0x00ec_3120,
        object_callbacks::ios_base_callfns(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(2, 0xc),
                Region(6, 0xc),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 8), Bits(0x00ff_3d00)),
                Set32(Member(2, 0), At(6)),
                Set32(Member(6, 8), Bits(0x00ff_3d04)),
                Set32(Member(6, 0), Zero),
                Answer(0x00ff_3d00, &[Sample(5)]),
                Answer(0x00ff_3d04, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x00ec_3a75, object_callbacks::construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                    Region(0, 0x14),
                    Region(4, 8),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 4), Bits(0x10)),
                    Answer(0x00ad_0470, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x010a_3194), Bits(0x10)),
                    Answer(0x00ad_0470, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn call_se_translator_paths() {
    Diff::new(entry!(0x00ec_3d9c, object_callbacks::call_se_translator(Ptr, Ptr, Ptr, u32, u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Bits(0x123), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(1,4)], &[Arguments(&[At(0), Bits(0x3431_0000), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(9,0x84), Region(0,4), Set32(Global(0x011c_16bc),Sample(8)), Set32(Member(9,0x80),Bits(0x00ff_3d00)), Answer(0x00ed_11de, &[At(9)]), Answer(0x00ff_3d00, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn ni_fixed_string_update_argument_paths() {
    Diff::new(entry!(
        0x00ee_a650,
        object_callbacks::ni_fixed_string_update_argument(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x10),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x10),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x10),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_fixed_string_update_argument_2_paths() {
    Diff::new(entry!(
        0x00ee_a690,
        object_callbacks::ni_fixed_string_update_argument_2(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x14),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x14),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x14),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_fixed_string_update_argument_3_paths() {
    Diff::new(entry!(
        0x00ee_a6d0,
        object_callbacks::ni_fixed_string_update_argument_3(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x18),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x18),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x18),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_fixed_string_update_argument_4_paths() {
    Diff::new(entry!(
        0x00ee_a710,
        object_callbacks::ni_fixed_string_update_argument_4(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x1c),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_pointer_cell_paths() {
    Diff::new(entry!(0x009f_ead0, object_callbacks::query_pointer_cell(u32, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011a_6238), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_pointer_cell_2_paths() {
    Diff::new(entry!(0x009f_ead6, object_callbacks::query_pointer_cell_2(u32, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011a_6240), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_pointer_cell_3_paths() {
    Diff::new(entry!(0x009f_eae2, object_callbacks::query_pointer_cell_3(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011a_6250), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_pointer_cell_4_paths() {
    Diff::new(entry!(0x009f_eae8, object_callbacks::query_pointer_cell_4(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011a_6258), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_library_cell_paths() {
    Diff::new(entry!(0x009f_ebd8, object_callbacks::query_library_cell(u32, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011a_6398), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn jump_to_continuation_paths() {
    Diff::new(entry!(
        0x00ec_3ca6,
        object_callbacks::jump_to_continuation(u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Bits(0x00ff_3d00), Sample(1)]),
            Answer(0x00ff_3d00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_paths() {
    Diff::new(entry!(
        0x00a2_5e20,
        object_callbacks::update_argument(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
            Region(1, 4),
            Region(2, 4),
            Answer(0x00ec_44d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_paths() {
    Diff::new(entry!(
        0x00a2_5e70,
        object_callbacks::update(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
            Region(1, 4),
            Region(2, 4),
            Answer(0x00ec_44d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_2_paths() {
    Diff::new(entry!(
        0x00a2_5ec0,
        object_callbacks::update_argument_2(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
            Region(1, 4),
            Region(2, 4),
            Answer(0x00ec_44d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_argument_3_paths() {
    Diff::new(entry!(
        0x00a2_5f10,
        object_callbacks::update_argument_3(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3)]),
            Region(1, 4),
            Region(2, 4),
            Answer(0x00ec_44d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_stream_update_paths() {
    Diff::new(entry!(
        0x00a3_0370,
        object_callbacks::ni_stream_update(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x250),
            Region(2, 0xc),
            Set32(Member(0, 0x24c), At(2)),
            Set32(Member(2, 8), Bits(0x00ff_3d00)),
            Answer(0x00ff_3d00, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_stream_update_2_paths() {
    Diff::new(entry!(
        0x00a3_da20,
        object_callbacks::ni_stream_update_2(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x250),
            Region(2, 0xc),
            Set32(Member(1, 0x24c), At(2)),
            Set32(Member(2, 8), Bits(0x00ff_3d00)),
            Answer(0x00ff_3d00, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_stream_load_binary_u8_paths() {
    Diff::new(entry!(
        0x00a4_71d0,
        object_callbacks::ni_stream_load_binary_u8(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x250),
            Region(3, 0xc),
            Set32(Member(0, 0x24c), At(3)),
            Set32(Member(3, 8), Bits(0x00ff_3d00)),
            Answer(0x00ff_3d00, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_character_proxy_destroy_paths() {
    Diff::new(entry!(
        0x00ca_bf50,
        object_callbacks::bhk_character_proxy_destroy(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x010c_4660), Bits(0x00ff_3d00)),
            Set32(Global(0x0126_8340), Sample(5)),
            Answer(0x00ff_3d00, &[Sample(3)]),
            Answer(0x00c8_76a0, &[Sample(4)]),
            Answer(0x00cd_3490, &[Sample(6)]),
            Answer(0x00c8_77b0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_record_paths() {
    Diff::new(entry!(
        0x00fb_d560,
        object_callbacks::initialize_globals_record()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x010c_7160), Sample(0)),
            Set32(Global(0x0126_7e30), Sample(1)),
            Set32(Global(0x010c_7164), Sample(2)),
            Set32(Global(0x0126_7e34), Sample(3)),
            Set32(Global(0x010c_7168), Sample(4)),
            Set32(Global(0x0126_7e38), Sample(5)),
            Set32(Global(0x010c_716c), Sample(6)),
            Set32(Global(0x0126_7e3c), Sample(7)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_record_2_paths() {
    Diff::new(entry!(
        0x00fb_e6e0,
        object_callbacks::initialize_globals_record_2()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011b_2e60), Sample(0)),
            Set32(Global(0x0126_8700), Sample(1)),
            Set32(Global(0x011b_2e64), Sample(2)),
            Set32(Global(0x0126_8704), Sample(3)),
            Set32(Global(0x011b_2e68), Sample(4)),
            Set32(Global(0x0126_8708), Sample(5)),
            Set32(Global(0x011b_2e6c), Sample(6)),
            Set32(Global(0x0126_870c), Sample(7)),
            Set32(Global(0x011b_2e70), Sample(8)),
            Set32(Global(0x0126_8710), Sample(9)),
            Set32(Global(0x011b_2e74), Sample(10)),
            Set32(Global(0x0126_8714), Sample(11)),
            Set32(Global(0x011b_2e78), Sample(12)),
            Set32(Global(0x0126_8718), Sample(13)),
            Set32(Global(0x011b_2e7c), Sample(14)),
            Set32(Global(0x0126_871c), Sample(15)),
            Set32(Global(0x011b_2e80), Sample(16)),
            Set32(Global(0x0126_8720), Sample(17)),
            Set32(Global(0x011b_2e84), Sample(18)),
            Set32(Global(0x0126_8724), Sample(19)),
            Set32(Global(0x011b_2e88), Sample(20)),
            Set32(Global(0x0126_8728), Sample(21)),
            Set32(Global(0x011b_2e8c), Sample(22)),
            Set32(Global(0x0126_872c), Sample(23)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_record_3_paths() {
    Diff::new(entry!(
        0x00fc_09a0,
        object_callbacks::initialize_globals_record_3()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011b_9240), Sample(0)),
            Set32(Global(0x0126_a3e0), Sample(1)),
            Set32(Global(0x011b_9244), Sample(2)),
            Set32(Global(0x0126_a3e4), Sample(3)),
            Set32(Global(0x011b_9248), Sample(4)),
            Set32(Global(0x0126_a3e8), Sample(5)),
            Set32(Global(0x011b_924c), Sample(6)),
            Set32(Global(0x0126_a3ec), Sample(7)),
            Set32(Global(0x011b_9250), Sample(8)),
            Set32(Global(0x0126_a3f0), Sample(9)),
            Set32(Global(0x011b_9254), Sample(10)),
            Set32(Global(0x0126_a3f4), Sample(11)),
            Set32(Global(0x011b_9258), Sample(12)),
            Set32(Global(0x0126_a3f8), Sample(13)),
            Set32(Global(0x011b_925c), Sample(14)),
            Set32(Global(0x0126_a3fc), Sample(15)),
            Set32(Global(0x011b_9260), Sample(16)),
            Set32(Global(0x0126_a400), Sample(17)),
            Set32(Global(0x011b_9264), Sample(18)),
            Set32(Global(0x0126_a404), Sample(19)),
            Set32(Global(0x011b_9268), Sample(20)),
            Set32(Global(0x0126_a408), Sample(21)),
            Set32(Global(0x011b_926c), Sample(22)),
            Set32(Global(0x0126_a40c), Sample(23)),
            Set32(Global(0x011b_9270), Sample(24)),
            Set32(Global(0x0126_a410), Sample(25)),
            Set32(Global(0x011b_9274), Sample(26)),
            Set32(Global(0x0126_a414), Sample(27)),
            Set32(Global(0x011b_9278), Sample(28)),
            Set32(Global(0x0126_a418), Sample(29)),
            Set32(Global(0x011b_927c), Sample(30)),
            Set32(Global(0x0126_a41c), Sample(31)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_allocate_slot_paths() {
    Diff::new(entry!(0x00aa_10b0, object_callbacks::initialize_allocate_slot(u32, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(2, 4),
                    Region(3, 4),
                    Set32(Global(0x011f_6080), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Slot(3, 4, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Region(2, 4),
                    Region(3, 4),
                    Set32(Global(0x011f_6080), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Slot(3, 4, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn release_paths() {
    Diff::new(entry!(0x00aa_10f0, object_callbacks::release(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 8, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn release_2_paths() {
    Diff::new(entry!(0x00aa_1110, object_callbacks::release_2(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 8, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_allocate_second_slot_paths() {
    Diff::new(
        entry!(0x00aa_1130, object_callbacks::initialize_allocate_second_slot(u32, u32) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Set32(Global(0x011f_6080), At(2)),
                Set32(Member(2, 0), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Region(2, 4),
                Region(3, 4),
                Set32(Global(0x011f_6080), At(2)),
                Set32(Member(2, 0), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn release_3_paths() {
    Diff::new(entry!(0x00aa_1170, object_callbacks::release_3(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 0x14, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn release_4_paths() {
    Diff::new(entry!(0x00aa_1190, object_callbacks::release_4(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 0x14, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn abstract_heap_update_free_list_remove_paths() {
    Diff::new(entry!(
        0x00aa_9a70,
        object_callbacks::abstract_heap_update_free_list_remove(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 8),
                Region(8, 8),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 4), Bits(0x4bff_d429)),
                Set32(Member(0, 0x30), Bits(0xa010_7423)),
                Set32(Member(0, 0x24), Bits(0xa020_600e)),
                Set32(Member(0, 0x38), Bits(0x0004_0000)),
                Set32(Member(1, 0), At(8)),
                Set32(Member(8, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_a660, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 8),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 4), Bits(0x4bff_a429)),
                Set32(Member(0, 0x30), Bits(0xa010_a423)),
                Set32(Member(0, 0x24), Bits(0xa020_000e)),
                Set32(Member(0, 0x38), Bits(0x3431_0000)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_a660, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 8),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 4), Bits(0x4bff_a429)),
                Set32(Member(0, 0x30), Bits(0xa010_a423)),
                Set32(Member(0, 0x24), Bits(0xa020_000e)),
                Set32(Member(0, 0x38), Bits(0x3431_0000)),
                Set32(Member(0, 0x10), Bits(0x0001_0000)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00aa_a660, &[Sample(5)]),
                Slot(0, 0x3c, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 8),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 4), Bits(0x4bff_a429)),
                Set32(Member(0, 0x30), Bits(0xa010_a423)),
                Set32(Member(0, 0x24), Bits(0xa020_000e)),
                Set32(Member(0, 0x38), Bits(0x3431_0000)),
                Set32(Member(0, 0x10), Bits(0x2000_0000)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(0x9420_5bde)),
                Answer(0x00aa_a660, &[Sample(5)]),
                Slot(0, 0x3c, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 8),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 4), Bits(0x4bff_a429)),
                Set32(Member(0, 0x30), Bits(0x2010_a423)),
                Set32(Member(0, 0x24), Bits(0x2020_000e)),
                Set32(Member(0, 0x38), Bits(0x3431_0000)),
                Set32(Member(0, 0x10), Bits(0x1b9a)),
                Set32(Member(0, 0x1c), Bits(0x2000_0000)),
                Set32(Member(0, 0x18), Bits(0x1fff_ec47)),
                Answer(0x00aa_a660, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn remove_all_initialize_bucket_count_paths() {
    Diff::new(entry!(
        0x00b6_01a0,
        object_callbacks::remove_all_initialize_bucket_count(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 4),
                Region(4, 4),
                Region(10, 4),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(2, 4), At(10)),
                Set32(Member(10, 0), Zero),
                Slot(0, 0x10, &[Sample(5), Sample(8), Sample(12)]),
                Slot(0, 0x18, &[Sample(6), Sample(9), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_2_paths() {
    Diff::new(entry!(
        0x00c0_6ee0,
        object_callbacks::update_offset_2(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(1)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000)]),
                Region(0, 0x38),
                Region(2, 4),
                Set32(Member(0, 0x34), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_3_paths() {
    Diff::new(entry!(
        0x00c0_6f30,
        object_callbacks::update_offset_3(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(2)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0001)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x040a_0001)]),
                Region(0, 0x4c),
                Region(2, 4),
                Set32(Member(0, 0x48), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4c),
                Region(2, 4),
                Set32(Member(0, 0x48), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn test_record_paths() {
    Diff::new(entry!(0x00c1_2480, object_callbacks::test_record(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(
                    0x00e8_04d0,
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
                        Sample(20),
                        Sample(21),
                        Sample(22),
                        Sample(23),
                        Sample(24),
                        Sample(25),
                        Sample(26),
                    ],
                ),
                Slot(0, 0x158, &[Sample(27)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_record_2_paths() {
    Diff::new(entry!(0x00c1_6350, object_callbacks::test_record_2(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011f_91c0), Bits(0x4000_0000)),
                    Answer(
                        0x00e8_04d0,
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
                            Sample(20),
                            Sample(21),
                            Sample(22),
                            Sample(23),
                            Sample(24),
                            Sample(25),
                            Sample(26),
                            Sample(27),
                            Sample(28),
                            Sample(29),
                            Sample(30),
                        ],
                    ),
                    Slot(0, 0x15c, &[Sample(31)]),
                    Slot(0, 0x160, &[Sample(33)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011f_91c0), Zero),
                    Answer(
                        0x00e8_04d0,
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
                            Sample(20),
                            Sample(21),
                            Sample(22),
                            Sample(23),
                            Sample(24),
                            Sample(25),
                            Sample(26),
                            Sample(27),
                            Sample(28),
                            Sample(29),
                            Sample(30),
                        ],
                    ),
                    Slot(0, 0x15c, &[Sample(31)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn save_binary_update_constraint_manager_get_info_paths() {
    Diff::new(entry!(
        0x00cf_4bc0,
        object_callbacks::save_binary_update_constraint_manager_get_info(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 4),
            Region(0, 0x254),
            Region(6, 0x10),
            Region(4, 4),
            Set32(ThreadLocal(0x2b4), Sample(2)),
            Set32(Member(0, 0x250), At(6)),
            Set32(Member(6, 0xc), Bits(0x00ff_3d00)),
            Slot(1, 0x20, &[Sample(3)]),
            Answer(0x00cf_4840, &[At(4)]),
            Answer(0x00c8_9ac0, &[Sample(5)]),
            Answer(0x00ff_3d00, &[Sample(8)]),
            Slot(4, 0xc, &[Sample(10)]),
            Slot(4, 0, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn virtual_free_update_virtual_free_paths() {
    Diff::new(entry!(
        0x009f_b170,
        object_callbacks::virtual_free_update_virtual_free(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(1, 0x20),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(1, 0x1c), Zero),
                Set32(Member(0, 0x60), Zero),
                Slot(1, 0x54, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(1, 0x20),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(1, 0x1c), Zero),
                Set32(Member(0, 0x60), Bits(1)),
                Slot(1, 0x54, &[Sample(4)]),
                Answer(0x00fd_f10c, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn e_pointer_update_enum_pins_refresh_paths() {
    Diff::new(
        entry!(0x009f_bb50, object_callbacks::e_pointer_update_enum_pins_refresh(Ptr, u32, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x1001), Zero, Bits(1)])],
            &[Arguments(&[Zero, Bits(0x1001), Bits(2), Zero])],
            &[
                Arguments(&[At(0), Zero, Bits(2), At(3)]),
                Region(3, 4),
                Region(0, 0x14),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3014)),
                Set32(Member(0, 4), Bits(0x82c9_2ffe)),
                Slot(5, 0x14, &[Bits(0x80)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(2), Zero]),
                Region(0, 0x14),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3014)),
                Set32(Member(0, 4), Bits(0x82c9_2ffe)),
                Slot(5, 0x14, &[Bits(0x80)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(2), Zero]),
                Region(0, 0x14),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3014)),
                Set32(Member(0, 4), Bits(0x82c9_2ffe)),
                Slot(5, 0x14, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(7), Bits(2), At(3)]),
                Region(3, 4),
                Region(0, 0x14),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3004)),
                Set32(Member(0, 4), Bits(0x82c9_2ffe)),
                Slot(5, 0x14, &[Bits(0x8000)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
                Slot(5, 0x1c, &[Bits(1), Zero]),
                Answer(0x009f_d1c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0006), Bits(2), At(3)]),
                Region(3, 4),
                Region(0, 0x14),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3ffe)),
                Set32(Member(0, 4), Bits(0x82c9_3ffe)),
                Slot(5, 0x14, &[Bits(0x8000)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0006), At(2), At(3)]),
                Region(3, 4),
                Region(0, 0x14),
                Region(5, 4),
                Region(2, 4),
                Region(11, 0x10),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x82c9_3fff)),
                Set32(Member(0, 4), Bits(0x82c9_3ffe)),
                Slot(5, 0x14, &[Bits(0x8000)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
                Slot(5, 0x1c, &[At(11)]),
                Answer(0x009f_d1c0, &[Zero]),
                SlotAt(Member(11, 0xc), 128, 4, &[Sample(14)]),
                Answer(0x009f_d270, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), At(2), At(3)]),
                Region(3, 4),
                Region(0, 0x14),
                Region(5, 4),
                Region(2, 4),
                Region(11, 0x10),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8058_3c01)),
                Set32(Member(0, 4), Bits(0x8058_3c00)),
                Slot(5, 0x14, &[Bits(0x8000)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
                Slot(5, 0x1c, &[At(11)]),
                Answer(0x009f_d1c0, &[Zero]),
                SlotAt(Member(11, 0xc), 128, 4, &[Sample(14)]),
                Answer(0x009f_d270, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), At(2), Zero]),
                Region(0, 0x14),
                Region(5, 4),
                Region(2, 4),
                Region(11, 0x10),
                Set32(Member(0, 0xc), At(5)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8058_3c01)),
                Set32(Member(0, 4), Bits(0x8058_3c00)),
                Slot(5, 0x14, &[Bits(0x8000)]),
                Answer(0x009f_a0d0, &[Sample(8)]),
                Slot(5, 0x1c, &[At(11)]),
                Answer(0x009f_d1c0, &[Zero]),
                SlotAt(Member(11, 0xc), 128, 4, &[Sample(14)]),
                Answer(0x009f_d270, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn e_fail_get_slot_paths() {
    Diff::new(entry!(0x009f_bf00, object_callbacks::e_fail_get_slot(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Slot(0, 0x28, &[Bits(0x8000_0000)]),
                    Slot(0, 0x2c, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Zero),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Bits(0x8000_0000)]),
                    Slot(0, 0x2c, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), Zero),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Zero]),
                    Slot(1, 4, &[Sample(7)]),
                    Slot(0, 0x24, &[Bits(0x9000_0000)]),
                    Slot(0, 0x2c, &[Sample(12)]),
                    Slot(1, 8, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), Zero),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Zero]),
                    Slot(1, 4, &[Sample(7)]),
                    Slot(0, 0x24, &[Bits(0x1000_0000)]),
                    Slot(1, 0x10, &[Bits(0x9000_0000)]),
                    Slot(0, 0x2c, &[Sample(12)]),
                    Slot(1, 8, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), Zero),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Zero]),
                    Slot(1, 4, &[Sample(7)]),
                    Slot(0, 0x24, &[Bits(0x1000_0000)]),
                    Slot(1, 0x10, &[Zero]),
                    Slot(0, 0x30, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), Zero),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Zero]),
                    Slot(1, 4, &[Sample(7)]),
                    Slot(0, 0x24, &[Bits(0x1000_0000)]),
                    Slot(1, 0x10, &[Zero]),
                    Slot(0, 0x30, &[Bits(0x8000_4005)]),
                    Slot(1, 0x14, &[Sample(11)]),
                    Slot(0, 0x2c, &[Sample(12)]),
                    Slot(1, 8, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), Bits(0x3431_0000)),
                    Slot(0, 0x28, &[Zero]),
                    Slot(0, 0x20, &[Bits(5)]),
                    Slot(0, 0x2c, &[Sample(12)]),
                    Slot(1, 8, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_async_output_pin_update_e_pointer_paths() {
    Diff::new(
        entry!(0x009f_c190, object_callbacks::c_async_output_pin_update_e_pointer(Ptr, Ptr, Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(1)])],
            &[Arguments(&[Zero, Bits(0x4000_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x0400_0000)]),
                Region(0, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x6000_0000), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Zero),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Bits(0x8000_0000)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(12)]),
                Answer(0x00fd_f100, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x6000_0100), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Bits(0x8000_0000)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(12)]),
                Answer(0x00fd_f100, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x6000_0100), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Zero),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x6000_0100), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(0x40)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Bits(1)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(15)]),
                Answer(0x00fd_f100, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Region(1, 4),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(0x40)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Zero]),
                Slot(1, 4, &[Sample(17)]),
                SlotAt(Before(0, 0xc), 128, 0x24, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x30, &[Zero]),
                Answer(0x00fd_f100, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(0x40)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Bits(0x8000_0000)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(15)]),
                Answer(0x00fd_f100, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Region(1, 4),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(0x40)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Zero]),
                Slot(1, 4, &[Sample(17)]),
                SlotAt(Before(0, 0xc), 128, 0x24, &[Bits(0x8000_0000)]),
                Slot(1, 8, &[Sample(21)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(22)]),
                Answer(0x00fd_f100, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x0400_0000)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Region(1, 4),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x8000_0000)),
                Set8(Member(0, 0x19), Bits(0x40)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x28, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Zero]),
                Slot(1, 4, &[Sample(17)]),
                SlotAt(Before(0, 0xc), 128, 0x24, &[Zero]),
                SlotAt(Before(0, 0xc), 128, 0x30, &[Bits(0x8000_0000)]),
                Slot(1, 8, &[Sample(21)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(22)]),
                Answer(0x00fd_f100, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn e_pointer_update_allocator_make_paths() {
    Diff::new(
        entry!(0x009f_d6d0, object_callbacks::e_pointer_update_allocator_make(Ptr, Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(1), Bits(1)])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Bits(1), Zero])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Zero, Zero])],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x8000_0000)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(5, 0x1c),
                Region(6, 4),
                Region(1, 4),
                Set32(Member(2, 8), Bits(0x8000_0000)),
                Set32(Member(0, 0xa4), At(5)),
                Set32(Member(5, 0x18), At(6)),
                Slot(6, 0x10, &[Bits(0x8000_0000)]),
                Slot(1, 0xc, &[Bits(0x8000_0000)]),
                Answer(0x009f_d5a0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x8000_0000)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Bits(0x8000_0000)]),
                Answer(0x009f_d5a0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Zero]),
                Answer(0x009f_d3a0, &[Bits(1)]),
                Slot(1, 4, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x3433_0000)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Zero]),
                Answer(0x009f_d3a0, &[Zero]),
                Answer(0x009f_d5a0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x3433_0000)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Zero]),
                Answer(0x009f_d3a0, &[Zero]),
                Answer(0x009f_d5a0, &[Zero]),
                Slot(2, 0xc, &[Bits(0x8000_0000)]),
                Slot(2, 8, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Zero]),
                Answer(0x009f_d3a0, &[Zero, Bits(1)]),
                Answer(0x009f_d5a0, &[Zero]),
                Slot(2, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), Bits(0x3433_0000)]),
                Region(2, 0xc),
                Region(0, 0xa8),
                Region(1, 4),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xa4), Bits(0x3435_0000)),
                Answer(0x009f_e1a0, &[Sample(8)]),
                Slot(1, 0xc, &[Zero]),
                Answer(0x009f_d3a0, &[Zero, Zero]),
                Answer(0x009f_d5a0, &[Zero]),
                Slot(2, 0xc, &[Zero]),
                Slot(2, 8, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn set_at_update_allocate_node_paths() {
    Diff::new(entry!(
        0x00a6_42a0,
        object_callbacks::set_at_update_allocate_node(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(4, 0x14),
                Region(15, 4),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), Zero),
                Slot(0, 4, &[Bits(4)]),
                Answer(0x0043_a010, &[At(15)]),
                Slot(0, 0xc, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x11),
                Region(4, 0x14),
                Region(5, 8),
                Region(10, 0xc),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set8(Member(0, 0x10), Zero),
                Set32(Member(5, 0), At(10)),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 8, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x11),
                Region(4, 0x14),
                Region(5, 8),
                Region(10, 0xc),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set8(Member(0, 0x10), Bits(0x80)),
                Set32(Member(5, 0), At(10)),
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
fn abstract_heap_update_in_order_2_paths() {
    Diff::new(entry!(0x00aa_a430, object_callbacks::abstract_heap_update_in_order_2(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 4),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Set32(Member(0, 0x34), Bits(0x8000_0001)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(1, 8, &[Sample(4)]),
                    Answer(0x00fd_f100, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), At(1), Zero]),
                    Region(1, 4),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(1, 8, &[Sample(11)]),
                    Answer(0x00fd_f100, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(0x10)]),
                    Region(1, 4),
                    Region(0, 0x3c),
                    Region(5, 0x20),
                    Set32(Member(0, 0x38), At(5)),
                    Set32(Member(0, 0x34), Bits(2)),
                    Set32(Member(5, 4), Bits(0x10)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(1, 8, &[Sample(4), Sample(8), Sample(10)]),
                    Answer(0x00fd_f100, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn set_at_initialize_slot_paths() {
    Diff::new(entry!(
        0x00b5_7ea0,
        object_callbacks::set_at_initialize_slot(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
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
                Region(0, 0x10),
                Region(4, 0x14),
                Region(5, 8),
                Region(9, 8),
                Region(14, 4),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(5, 0), At(9)),
                Set32(Member(9, 0), Zero),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 8, &[Zero, Zero]),
                Slot(0, 0x14, &[At(14)]),
                Slot(0, 0xc, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 8),
                Region(9, 0xc),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(5, 0), At(9)),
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
fn interp_target_is_correct_type_get_slot_paths() {
    Diff::new(entry!(0x00bc_3260, object_callbacks::interp_target_is_correct_type_get_slot(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(2, 8),
                    Set32(Member(2, 4), Zero),
                    Slot(1, 8, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Slot(1, 8, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(3, 4), Zero),
                    Slot(1, 8, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(2, 8),
                    Set32(Member(2, 4), Bits(0x011f_a010)),
                    Slot(1, 8, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_device_check_paths() {
    Diff::new(entry!(0x00e7_4f40, object_callbacks::test_device_check(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x00e7_4c00, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8cc),
                    Region(5, 4),
                    Set32(Member(0, 0x288), At(5)),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90c),
                    Region(5, 4),
                    Set32(Member(0, 0x288), At(5)),
                    Set32(Member(0, 0x908), Zero),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90c),
                    Region(5, 4),
                    Region(8, 0xc),
                    Region(9, 0xc),
                    Region(17, 8),
                    Set32(Member(0, 0x288), At(5)),
                    Set32(Member(0, 0x908), Bits(2)),
                    Set32(Member(0, 0x900), At(8)),
                    Set32(Member(8, 0), At(9)),
                    Set32(Member(8, 8), Bits(1)),
                    Set32(Member(9, 0), At(17)),
                    Set32(Member(9, 8), Bits(0x0010_0000)),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Zero]),
                    Answer(0x00fd_f1c0, &[Sample(13), Sample(20)]),
                    Answer(0x00e6_e830, &[Sample(14), Sample(21)]),
                    Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90c),
                    Region(5, 4),
                    Region(8, 0xc),
                    Region(9, 0xc),
                    Set32(Member(0, 0x288), At(5)),
                    Set32(Member(0, 0x908), Bits(2)),
                    Set32(Member(0, 0x900), At(8)),
                    Set32(Member(8, 0), At(9)),
                    Set32(Member(8, 8), Bits(1)),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(9, 8), Bits(0x0010_0000)),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Zero]),
                    Answer(0x00fd_f1c0, &[Sample(13), Sample(20)]),
                    Answer(0x00e6_e830, &[Sample(14), Sample(21)]),
                    Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90c),
                    Region(5, 4),
                    Region(8, 0xc),
                    Region(9, 0xc),
                    Set32(Member(0, 0x288), At(5)),
                    Set32(Member(0, 0x908), Bits(2)),
                    Set32(Member(0, 0x900), At(8)),
                    Set32(Member(8, 0), At(9)),
                    Set32(Member(8, 8), Zero),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(9, 8), Bits(0x0010_0000)),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Zero]),
                    Answer(0x00e6_e830, &[Sample(14), Sample(21)]),
                    Answer(0x00fd_f1c0, &[Sample(20)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90c),
                    Region(5, 4),
                    Region(8, 0xc),
                    Region(9, 0xc),
                    Region(12, 4),
                    Set32(Member(0, 0x288), At(5)),
                    Set32(Member(0, 0x908), Bits(2)),
                    Set32(Member(0, 0x900), At(8)),
                    Set32(Member(8, 0), At(9)),
                    Set32(Member(8, 8), At(12)),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(9, 8), Bits(0x0010_0000)),
                    Answer(0x00e7_4c00, &[Bits(0x40)]),
                    Answer(0x00e7_4120, &[Sample(2)]),
                    Answer(0x00e8_b560, &[Sample(4)]),
                    Slot(5, 0xa4, &[Zero]),
                    Answer(0x00fd_f1c0, &[Sample(13), Sample(20)]),
                    Answer(0x00e6_e830, &[Sample(14), Sample(21)]),
                    Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                    Slot(12, 4, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn release_initialize_renderer_paths() {
    Diff::new(entry!(
        0x00e7_e8d0,
        object_callbacks::release_initialize_renderer(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8bc),
                Region(2, 4),
                Set32(Global(0x0126_f6c4), Sample(1)),
                Set32(Member(0, 0x288), At(2)),
                Set32(Global(0x0126_f6c0), Zero),
                Set32(Global(0x0126_f6c8), Sample(7)),
                Slot(2, 4, &[Sample(5)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(3, 4),
                Set32(Global(0x0126_f6c4), Sample(1)),
                Set32(Global(0x0126_f6c0), At(3)),
                Set32(Global(0x0126_f6c8), Sample(7)),
                Slot(3, 8, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8bc),
                Region(3, 4),
                Set32(Global(0x0126_f6c4), Sample(1)),
                Set32(Member(0, 0x288), Zero),
                Set32(Global(0x0126_f6c0), At(3)),
                Set32(Global(0x0126_f6c8), Sample(7)),
                Slot(3, 8, &[Sample(4)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0126_f6c4), Sample(1)),
                Set32(Global(0x0126_f6c0), Zero),
                Set32(Global(0x0126_f6c8), Sample(7)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn is_equal_test_base_is_equal_paths() {
    Diff::new(entry!(0x00e9_1790, object_callbacks::is_equal_test_base_is_equal(Ptr, Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(2, 8),
                    Set32(Member(2, 4), Zero),
                    Slot(1, 8, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(2, 8),
                    Set32(Member(2, 4), Bits(0x0126_f9f8)),
                    Slot(1, 8, &[At(2)]),
                    Answer(0x00a9_82f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn remove_at_get_slot_paths() {
    Diff::new(entry!(0x00e9_1fd0, object_callbacks::remove_at_get_slot(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(3, 0x14),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(3, 0x10), Zero),
                    Slot(0, 4, &[Bits(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(3, 0x14),
                    Region(4, 8),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(4, 0), Bits(1)),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Bits(1)]),
                    Slot(0, 0x10, &[Sample(8)]),
                    Slot(0, 0x18, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(3, 0x14),
                    Region(4, 8),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(4, 0), Zero),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(3, 0x14),
                    Region(4, 8),
                    Region(7, 8),
                    Region(13, 8),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(4, 0), At(7)),
                    Set32(Member(7, 0), At(13)),
                    Set32(Member(13, 0), Bits(0x40)),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Zero, Bits(1)]),
                    Slot(0, 0x10, &[Sample(19)]),
                    Slot(0, 0x18, &[Sample(20)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn clear_paths() {
    Diff::new(entry!(0x009f_d140, object_callbacks::clear(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0040_1030, &[Sample(3), Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x009f_d320, object_callbacks::destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x009f_d140, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(0, 0x14), At(2)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(3, 4), Zero),
                    Answer(0x009f_d140, &[Sample(1)]),
                    Answer(0x0040_1030, &[Sample(4), Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_step_paths() {
    Diff::new(entry!(0x00a2_5fd0, object_callbacks::get_step(u32) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b4),
                    Set32(Member(0, 0x3ac), Bits(1)),
                    Set32(Member(0, 0x3b0), Zero),
                ],
                &[Arguments(&[Bits(0xffff_fc54)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b4),
                    Region(2, 4),
                    Set32(Member(0, 0x3ac), Bits(1)),
                    Set32(Member(0, 0x3b0), At(2)),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b4),
                    Region(2, 8),
                    Region(4, 4),
                    Set32(Member(0, 0x3ac), Bits(1)),
                    Set32(Member(0, 0x3b0), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b4),
                    Region(2, 8),
                    Set32(Member(0, 0x3ac), Bits(1)),
                    Set32(Member(0, 0x3b0), At(2)),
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
fn get_step_2_paths() {
    Diff::new(entry!(0x00a3_0580, object_callbacks::get_step_2(Ptr, Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), At(1)]),
                    Region(1, 0x5c),
                    Set32(Member(1, 0x58), Zero),
                ],
                &[
                    Arguments(&[Bits(1), At(1)]),
                    Region(1, 0x5c),
                    Region(2, 0x5c),
                    Region(3, 0x5c),
                    Set32(Member(1, 0x58), At(2)),
                    Set32(Member(2, 0x58), At(3)),
                    Set32(Member(3, 0x58), Zero),
                ],
                &[
                    Arguments(&[Bits(0x3433_0000), At(1)]),
                    Region(1, 0x5c),
                    Region(2, 0x5c),
                    Set32(Member(1, 0x58), At(2)),
                    Set32(Member(2, 0x58), Bits(0x3433_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn abstract_heap_update_in_order_paths() {
    Diff::new(entry!(
        0x00aa_a0e0,
        object_callbacks::abstract_heap_update_in_order(u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Region(20, 0x20),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), At(20)),
                Set32(Member(20, 4), Bits(0x10)),
                Set32(Member(0, 0x3c), Bits(0x3444_0018)),
                Set32(Member(20, 0x1c), Bits(0x0da3_ffd1)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Region(20, 0x20),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), At(20)),
                Set32(Member(20, 4), Bits(0x4000_0010)),
                Set32(Member(0, 0x3c), Bits(0x3444_0018)),
                Set32(Member(20, 0x1c), Bits(0x0da3_ffd1)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Region(20, 0x20),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), At(20)),
                Set32(Member(20, 4), Bits(0x4000_0010)),
                Set32(Member(0, 0x3c), Bits(0x3444_0018)),
                Set32(Member(20, 0x1c), Bits(0x4da3_ffd1)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Region(20, 0x20),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x38), At(20)),
                Set32(Member(20, 4), Bits(0x4000_0010)),
                Set32(Member(0, 0x3c), Bits(0x3444_0018)),
                Set32(Member(20, 0x1c), Bits(0x4000_0010)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x44),
                Region(1, 0x3c),
                Region(20, 0x20),
                Set32(Member(0, 0x40), Bits(0x0008_0000)),
                Set32(Member(0, 0x38), At(20)),
                Set32(Member(20, 4), Bits(0x4000_0010)),
                Set32(Member(0, 0x3c), Bits(0x3444_0018)),
                Set32(Member(20, 0x1c), Bits(0x4000_0010)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x00aa_a560, object_callbacks::get_offset(u32, u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x50),
                    Region(2, 0x50),
                    Set32(Member(1, 0x4c), At(2)),
                    Set32(Member(2, 0x4c), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x50),
                    Set32(Member(1, 0x4c), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x50),
                    Region(2, 0x50),
                    Region(3, 0x50),
                    Set32(Member(1, 0x4c), At(2)),
                    Set32(Member(2, 0x4c), At(3)),
                    Set32(Member(3, 0x4c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_step_paths() {
    Diff::new(entry!(
        0x00b4_c170,
        object_callbacks::update_step(u32, i32, i32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x16b8),
                Region(6, 0x12),
                Set32(Member(0, 0x16b4), Bits(0x11)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x10)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x16b8),
                Region(6, 0x12),
                Set32(Member(0, 0x16b4), Bits(2)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x10)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x16b8),
                Set32(Member(0, 0x16b4), Bits(0x8000_0010)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x16b8),
                Region(6, 0x22),
                Set32(Member(0, 0x16b4), Bits(8)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x20)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x16b8),
                Region(6, 0x32),
                Set32(Member(0, 0x16b4), Bits(3)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x30)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(2)]),
                Region(0, 0x16b8),
                Region(6, 0x32),
                Set32(Member(0, 0x16b4), Bits(3)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x30)),
                Set8(Global(0x010a_85c4), Bits(0x10)),
                Set8(Global(0x010a_85c5), Bits(0x18)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(2)]),
                Region(0, 0x16b8),
                Region(6, 0x52),
                Set32(Member(0, 0x16b4), Zero),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x50)),
                Set8(Global(0x010a_85c4), Bits(0x10)),
                Set8(Global(0x010a_85c5), Bits(0x18)),
                Answer(0x00b4_c670, &[Sample(22), Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_offset_paths() {
    Diff::new(entry!(0x00e6_7fd0, object_callbacks::clear_offset(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1008),
                    Set32(Member(0, 0x10), Bits(2)),
                    Set32(Member(0, 8), Bits(0x8000_0008)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(0x8000_0001)),
                    Set32(Member(0, 8), Bits(0x8000_0008)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x10), Bits(0x8000_0001)),
                    Set32(Member(0, 8), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x94),
                    Set32(Member(0, 0x10), Bits(0x8000_0001)),
                    Set32(Member(0, 8), Bits(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ios_base_tidy_paths() {
    Diff::new(entry!(0x00ec_3147, object_callbacks::ios_base_tidy(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ec_3120, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Region(3, 4),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ec_3120, &[Sample(1)]),
                    Answer(0x0040_1030, &[Sample(4), Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(2, 4),
                    Region(3, 4),
                    Region(7, 4),
                    Region(8, 4),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x20), At(7)),
                    Set32(Member(7, 0), At(8)),
                    Set32(Member(8, 0), Zero),
                    Answer(0x00ec_3120, &[Sample(1)]),
                    Answer(0x0040_1030, &[Sample(4), Sample(6), Sample(9), Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn fac_tidy_paths() {
    Diff::new(entry!(0x00ec_3564, object_callbacks::fac_tidy()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(1, 4),
                Set32(Global(0x0126_fb94), At(1)),
                Set32(Member(1, 0), Zero),
                Answer(0x00ec_32e3, &[Sample(0)]),
                Answer(0x00ec_3466, &[Sample(3)]),
                Answer(0x00ec_330b, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn std_atexit_paths() {
    Diff::new(entry!(0x00ec_3b0f, object_callbacks::std_atexit(u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_165c), Zero),
                    Answer(0x00ec_f335, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_165c), Bits(1)),
                    Set32(Global(0x0126_fc6c), Sample(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn is_exception_object_to_be_destroyed_paths() {
    Diff::new(
        entry!(0x00ec_3fb3, object_callbacks::is_exception_object_to_be_destroyed(u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Region(1, 0x9c),
                Set32(Member(1, 0x98), Zero),
                Answer(0x00ed_11de, &[At(1)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(1, 0x9c),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(1, 0x98), At(2)),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x00ed_11de, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn find_and_unlink_frame_paths() {
    Diff::new(entry!(
        0x00ec_3fda,
        object_callbacks::find_and_unlink_frame(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x9c),
                Region(0, 8),
                Region(3, 0x9c),
                Set32(Member(1, 0x98), Bits(0x3430_0000)),
                Answer(0x00ed_11de, &[At(1), At(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x9c),
                Region(6, 0x9c),
                Region(7, 8),
                Region(0, 8),
                Set32(Member(1, 0x98), Bits(0x3434_0000)),
                Set32(Member(6, 0x98), At(7)),
                Set32(Member(7, 4), Bits(0x3430_0000)),
                Answer(0x00ed_11de, &[At(1), At(6)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(1, 0x9c),
                Region(6, 0x9c),
                Region(7, 8),
                Set32(Member(1, 0x98), Bits(0x3434_0000)),
                Set32(Member(6, 0x98), At(7)),
                Set32(Member(7, 4), Zero),
                Answer(0x00ed_11de, &[At(1), At(6)]),
                Answer(0x00ed_1500, &[Sample(11)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(1, 0x9c),
                Region(6, 0x9c),
                Region(7, 8),
                Region(8, 8),
                Region(9, 8),
                Set32(Member(1, 0x98), Bits(0x3534_0000)),
                Set32(Member(6, 0x98), At(7)),
                Set32(Member(7, 4), At(8)),
                Set32(Member(8, 4), At(9)),
                Set32(Member(9, 4), Zero),
                Answer(0x00ed_11de, &[At(1), At(6)]),
                Answer(0x00ed_1500, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn strncnt_paths() {
    Diff::new(entry!(0x00ee_645a, object_callbacks::strncnt(Ptr, i32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0001)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(0, 1), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_make_path_paths() {
    Diff::new(
        entry!(0x0085_0030, object_callbacks::query_make_path(Ptr, u32, u8, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Zero, Sample(4)]),
                Answer(0x0084_ff90, &[Sample(5)]),
                Answer(0x0084_6520, &[Sample(8)]),
                Answer(0x0084_64f0, &[Sample(9)]),
                Answer(0x0084_63c0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Bits(1), Sample(4)]),
                Answer(0x0084_ff90, &[Sample(5)]),
                Answer(0x0084_6520, &[Sample(8)]),
                Answer(0x0084_64f0, &[Sample(9)]),
                Answer(0x0084_63c0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero, Bits(2), Sample(4)]),
                Answer(0x0084_ff90, &[Sample(5)]),
                Answer(0x0084_6520, &[Sample(8)]),
                Answer(0x0084_64f0, &[Sample(9)]),
                Answer(0x0084_63c0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Bits(4), Sample(4)]),
                Answer(0x0084_ff90, &[Sample(5)]),
                Answer(0x00ec_bf05, &[Zero]),
                Answer(0x00fd_f0d4, &[Sample(7)]),
                Answer(0x0084_6520, &[Sample(8)]),
                Answer(0x0084_64f0, &[Sample(9)]),
                Answer(0x0084_63c0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn vfw_e_wrong_state_query_set_event_paths() {
    Diff::new(
        entry!(0x009f_e7e0, object_callbacks::vfw_e_wrong_state_query_set_event(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(2)]),
                Answer(0x00fd_f100, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
                Answer(0x00fd_f05c, &[Sample(2)]),
                Answer(0x009f_d270, &[Zero]),
                Answer(0x00fd_f100, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x34), Zero),
                Answer(0x00fd_f05c, &[Sample(2)]),
                Answer(0x009f_d270, &[Bits(1)]),
                Answer(0x00fd_f0d0, &[Sample(6)]),
                Answer(0x009f_e780, &[Sample(7)]),
                Answer(0x00fd_f100, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn joystick_state_transition_paths() {
    Diff::new(
        entry!(0x00a2_34c0, object_callbacks::joystick_state_transition(Ptr, i32, i32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Bits(1)]),
                Region(0, 0xc5),
                Set8(Member(0, 0x74), Bits(0x80)),
                Set8(Member(0, 0xc4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Bits(1)]),
                Region(0, 0xc5),
                Set8(Member(0, 0xc4), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Bits(2)]),
                Region(0, 0xc5),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0xc4), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Bits(2)]),
                Region(0, 0x75),
                Set8(Member(0, 0x74), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Zero]),
                Region(0, 0x75),
                Set8(Member(0, 0x74), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0333_3333), Bits(0x30), Bits(3)]),
                Region(0, 0xc5),
                Set8(Member(0, 0x74), Bits(0x80)),
                Set8(Member(0, 0xc4), Bits(0x80)),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x0333_3333),
                Bits(0x30),
                Bits(0x8000_0003),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_default_bool_paths() {
    Diff::new(
        entry!(0x00a2_9470, object_callbacks::update_default_bool(f32, u32, u32, u32, u32) -> u8),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xbff1_1100), Zero, Sample(2), Zero, Bits(0xc0)]),
                Set8(Global(0x011f_367d), Sample(5)),
            ],
            &[
                Arguments(&[
                    Bits(0xbff1_1100),
                    At(1),
                    Sample(2),
                    Bits(0x0400_0000),
                    Bits(0xc0),
                ]),
                Region(1, 5),
                Set32(Member(1, 0), Bits(0x8f1)),
            ],
            &[
                Arguments(&[Bits(0x3ff1_1100), At(1), Sample(2), Bits(9), Bits(2)]),
                Region(1, 0x15),
                Set32(Member(1, 0), Bits(0x8f1)),
                Set32(Member(1, 0x10), Bits(0x0040_0011)),
            ],
            &[
                Arguments(&[Bits(0x3ff1_1100), At(1), Sample(2), Bits(9), Bits(2)]),
                Region(1, 0x14),
                Set32(Member(1, 0), Bits(0x8f1)),
                Set32(Member(1, 0x10), Bits(0x7fc0_0011)),
                Answer(0x00a2_9250, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_strcpy_s_paths() {
    Diff::new(entry!(
        0x00af_4070,
        object_callbacks::update_strcpy_s(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00ec_825b])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(8)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(1)),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_2000)]),
                Set32(Global(0x011f_804c), Zero),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(8)),
                Set8(Member(1, 0), Zero),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(8)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Zero),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(8)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(0x20)),
                Set8(Member(1, 2), Bits(1)),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(8)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(0x20)),
                Set8(Member(1, 2), Zero),
                Answer(0x00ec_65a6, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(0xc)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(0x20)),
                Set8(Member(1, 2), Zero),
                Answer(0x00ec_7f1e, &[Sample(7)]),
                Answer(0x00ec_825b, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(0xe)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(0x20)),
                Set8(Member(1, 2), Zero),
                Answer(0x00ec_7f1e, &[Sample(7)]),
                Answer(0x00ec_825b, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011f_804c), Bits(0xa)),
                Set8(Member(1, 0), Bits(0x20)),
                Set8(Member(1, 1), Bits(0x20)),
                Set8(Member(1, 2), Zero),
                Answer(0x00ec_7f1e, &[Sample(7)]),
                Answer(0x00ec_825b, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_params_test_shader_param_set_pixel_constant_paths() {
    Diff::new(entry!(0x00c0_4e30, object_callbacks::update_params_test_shader_param_set_pixel_constant(Ptr, u32) -> bool)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x78), Region(2,4), Region(10,0x10), Region(8,0x30), Set32(Member(0,0x1c),At(2)), Set32(Member(0,0x60),At(8)), Set8(Member(0,0x58),Bits(0x80)), Set32(Member(0,0x5c),At(10)), Set32(Member(10,0xc),Bits(0x8024_9812)), Set32(Member(8,0xc),Bits(0x4010_0020)), Answer(0x00b8_a790, &[Sample(27)]), Answer(0x00b8_a860, &[Sample(28), Sample(29), Sample(30)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x78), Region(2,4), Region(8,0x30), Set32(Member(0,0x1c),At(2)), Set32(Member(0,0x60),At(8)), Set8(Member(0,0x58),Zero), Set32(Member(8,0xc),Bits(0x4010_0020)), Answer(0x00b8_a790, &[Sample(27)]), Answer(0x00b8_a860, &[Sample(28), Sample(29), Sample(30)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x78), Region(2,4), Region(10,0x10), Region(8,0x30), Set32(Member(0,0x1c),At(2)), Set32(Member(0,0x60),At(8)), Set8(Member(0,0x58),Bits(1)), Set32(Member(0,0x5c),At(10)), Set32(Member(10,0xc),Bits(0x8024_9812)), Set32(Member(8,0xc),Bits(0xc010_0020)), Answer(0x00b8_a790, &[Sample(27)]), Answer(0x00b8_a860, &[Sample(28), Sample(29), Sample(30)])]], true).run().assert_same();
}

#[test]
fn initialize_setting_key_paths() {
    Diff::new(entry!(0x00c3_3170, object_callbacks::initialize_setting_key(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00ec_6130, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00ec_6130, &[Sample(5)]),
                    Answer(0x00aa_3e40, &[Bits(1)]),
                    Answer(0x00ec_6370, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00ec_6130, &[Sample(5)]),
                    Answer(0x00aa_3e40, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Region(6, 4),
                    Region(2, 4),
                    Set32(Member(0, 8), At(2)),
                    Set8(Member(2, 0), Bits(0x53)),
                    Answer(0x00ec_6130, &[Zero, Sample(5)]),
                    Answer(0x00aa_3e40, &[At(6)]),
                    Answer(0x00ec_6370, &[Sample(7)]),
                    Answer(0x00ec_65a6, &[Sample(8)]),
                    Answer(0x00aa_4060, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Region(6, 4),
                    Region(2, 4),
                    Set32(Member(0, 8), At(2)),
                    Set8(Member(2, 0), Bits(0x13)),
                    Answer(0x00ec_6130, &[Zero, Sample(5)]),
                    Answer(0x00aa_3e40, &[At(6)]),
                    Answer(0x00ec_6370, &[Sample(7)]),
                    Answer(0x00ec_65a6, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn read_packed_word_range_paths() {
    Diff::new(entry!(0x00d8_6680, object_callbacks::read_packed_word_range(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(4)]), Region(0, 0x10)],
                &[Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)])],
                &[Arguments(&[At(0), Bits(5)]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn try_range() {
    Diff::new(entry!(0x00ec_3f12,object_callbacks::try_range(Ptr,i32,i32,Ptr,Ptr)->u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ed_1500])
        .inputs(&[
            Input::Of(&[u32::MAX, 0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 3]),
        ])
        .setup(|e, c| {
            let info = e.mem.alloc(20);
            let map = e.mem.alloc(80) + 20;
            e.mem.set_u32(info + 12, c.word(2));
            e.mem.set_u32(info + 16, map);
            for i in 0..3 {
                e.mem.set_u32(map + 20 * i + 4, i);
                e.mem.set_u32(map + 20 * i + 8, 4);
            }
            e.register(0x00ed_1500, |_, _| panic!("inconsistent exception nesting"));
            vec![info, c.word(0), c.word(1), e.mem.alloc(4), e.mem.alloc(4)]
        })
        .expect_stops(|c| c.word(0) > c.word(1).min(c.word(2)))
        .run()
        .assert_same();
}
#[test]
fn translator_guard() {
    Diff::new(entry!(0x00ec_3e73,object_callbacks::translator_guard(Ptr,Ptr,Ptr,u32)->u32))
        .goes_by_address(&[0x00ec_408c, 0x00ec_eeb8, 0x00ec_3cdf, 0x00ec_3d9c])
        .inputs(&[Input::Of(&[0, 1, 2, 4, 0x20, 0x40]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let record = e.mem.alloc(8);
            let guard = e.mem.alloc(40);
            e.mem.set_u32(record + 4, c.word(0));
            e.mem.set_u32(guard + 8, guard ^ 0x1234);
            e.mem.set_u32(guard + 0x24, c.word(1));
            for addr in [0x00ec_408c, 0x00ec_eeb8, 0x00ec_3cdf] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![record, guard, 0x9821, 0]
        })
        .expect_stops(|c| c.word(0) & 0x66 == 0)
        .run()
        .assert_same();
}
