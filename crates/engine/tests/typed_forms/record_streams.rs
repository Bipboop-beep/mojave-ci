//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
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
    let regions = regions(e, steps, seed);
    let mut args = Vec::new();
    for &step in steps {
        match step {
            Arguments(values) => args.extend(values.iter().map(|v| v.resolve(seed))),
            Region(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(), v.resolve(seed).to_le_bytes()[0]),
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

use engine_typed::forms::{record_streams, FORMS};

#[test]
fn tes_data_handler_new_cell_paths() {
    Diff::new(
        entry!(0x0046_1330, record_streams::tes_data_handler_new_cell(Ptr, u32, i32, i32, Ptr) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3), At(4)]),
                Region(4, 0x10),
                Region(7, 4),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x0054_15b0, &[At(7)]),
                Answer(0x0086_1640, &[Bits(1)]),
                Slot(7, 0x128, &[Sample(11)]),
                Slot(7, 0x134, &[Sample(12)]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0046_1310, &[Sample(14)]),
                Answer(0x0054_4630, &[Sample(15)]),
                Answer(0x0054_4c90, &[Sample(16)]),
                Answer(0x0058_7670, &[Bits(1)]),
                Slot(7, 0x88, &[Sample(18)]),
                Answer(0x0040_4ee0, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Sample(3), At(4)]),
                Region(4, 0x10),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0046_1310, &[Sample(14)]),
                Answer(0x0054_4630, &[Sample(15)]),
                Answer(0x0054_4c90, &[Sample(16)]),
                Answer(0x0058_7670, &[Zero]),
                Answer(0x0040_4ee0, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Sample(3), At(4)]),
                Region(4, 0x10),
                Region(7, 4),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0040_1000, &[Bits(0x10)]),
                Answer(0x0054_15b0, &[At(7)]),
                Answer(0x0086_1640, &[Zero]),
                Answer(0x0054_4300, &[Sample(13)]),
                Answer(0x0046_1310, &[Sample(14)]),
                Answer(0x0054_4630, &[Sample(15)]),
                Answer(0x0054_4c90, &[Sample(16)]),
                Answer(0x0058_7670, &[Zero]),
                Slot(7, 0x10, &[Sample(19)]),
                Answer(0x0040_4ee0, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_get_icon_paths() {
    Diff::new(entry!(0x0048_0e60, record_streams::tes_biped_model_form_get_icon(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0056_7790, &[Zero]),
                    Answer(0x0048_1190, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 0x50),
                    Answer(0x00ec_43fb, &[At(2)]),
                    SlotAt(Member(2, 0x4c), 128, 0x14, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x8000_0000)]),
                    Answer(0x00ec_43fb, &[Bits(0x3432_0000)]),
                    Answer(0x0056_7790, &[Bits(1)]),
                    Answer(0x0040_1170, &[Zero]),
                    Answer(0x0048_1190, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x8000_0000)]),
                    Answer(0x00ec_43fb, &[Bits(0x3432_0000)]),
                    Answer(0x0056_7790, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x2a)]),
                    Answer(0x005f_0cc0, &[Sample(6)]),
                    Answer(0x0048_1190, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesenchantableform_init_item_paths() {
    Diff::new(entry!(
        0x0048_3210,
        record_streams::tesenchantableform_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0040_94f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x10),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Bits(0x14)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(0x0400_0000)]),
                Slot(1, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x10),
                Region(6, 0x10),
                Set32(Member(0, 4), Bits(0x14)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[At(6)]),
                Answer(0x0040_94f0, &[Zero]),
                Slot(1, 0x130, &[Sample(14)]),
                Slot(6, 0x130, &[Sample(15)]),
                Answer(0x005b_5e40, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_get_distant_model_name_paths() {
    Diff::new(entry!(
        0x0048_9120,
        record_streams::tes_model_get_distant_model_name(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x14, &[Sample(2)]),
                Answer(0x0040_6d30, &[Sample(3), Sample(5)]),
                Answer(0x0040_ab30, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x14, &[Sample(2)]),
                Answer(0x0040_6d30, &[Sample(3)]),
                Answer(0x0040_ab30, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_invoke_index_in_group_paths() {
    Diff::new(entry!(
        0x005f_a200,
        record_streams::tescreature_invoke_index_in_group(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Answer(0x0040_6d70, &[Bits(1)]),
                Answer(0x005f_a2c0, &[Sample(4)]),
                Slot(0, 0x48, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Zero]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x005f_12d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x38), Zero]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0047_ff50, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x38), Bits(0x8000_0000)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0047_ff50, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x38), Bits(0x0001_0000)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0047_ff50, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_paths() {
    Diff::new(entry!(
        0x0085_78b0,
        record_streams::tessaveloadgame_destruct(Ptr, Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(2)])],
            &[
                Arguments(&[Zero, Bits(0x800), Bits(2)]),
                Answer(0x00af_fd10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x74),
                Region(1, 4),
                Set32(Member(0, 0x70), Bits(1)),
                Answer(0x0090_5330, &[Sample(4)]),
                Slot(1, 0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x74),
                Region(1, 4),
                Set32(Member(0, 0x70), Zero),
                Slot(1, 0, &[Sample(5)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x3431_0000), Bits(4)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_player_get_animation_paths() {
    Diff::new(entry!(
        0x0085_f150,
        record_streams::tessaveloadgame_update_player_get_animation(Ptr, Ptr, u32, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1), Sample(3)]),
                Region(7, 0x6c),
                Region(9, 4),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Bits(1)]),
                Answer(0x00ec_43fb, &[At(7), At(9)]),
                Slot(9, 0x3e4, &[Sample(10)]),
                Slot(9, 0x3e8, &[Bits(0x10)]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Answer(0x0049_a1c0, &[Sample(15)]),
                Answer(0x0049_1040, &[Sample(16)]),
                Slot(9, 0x3ec, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1), Sample(3)]),
                Region(1, 4),
                Region(7, 0x6c),
                Region(9, 4),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_e45c), Sample(13)),
                Slot(1, 0x1e4, &[Bits(8)]),
                Answer(0x00ec_43fb, &[At(7), At(9)]),
                Slot(9, 0x3e4, &[Sample(10)]),
                Slot(9, 0x3e8, &[Bits(0x10)]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Answer(0x0049_a1c0, &[Sample(15)]),
                Answer(0x0049_1040, &[Sample(16)]),
                Slot(9, 0x3ec, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Zero, Sample(3)]),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Bits(8)]),
                Answer(0x00ec_43fb, &[Bits(0x3437_0000)]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Answer(0x0049_a1c0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Zero, Sample(3)]),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Bits(8)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Answer(0x0049_a1c0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Bits(0x8000_0000), Sample(3)]),
                Region(7, 0x6c),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Bits(8)]),
                Answer(0x00ec_43fb, &[At(7), Zero]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Answer(0x0049_a1c0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Bits(0x8000_0000), Sample(3)]),
                Region(7, 0x6c),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x00ec_43fb, &[At(7), Zero]),
                Answer(0x0085_79e0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Bits(0x8000_0000), Sample(3)]),
                Region(7, 0x6c),
                Region(9, 4),
                Region(0, 0x18),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011d_e45c), Sample(13)),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x00ec_43fb, &[At(7), At(9)]),
                Slot(9, 0x3e4, &[Sample(10)]),
                Slot(9, 0x3e8, &[Zero]),
                Answer(0x0085_79e0, &[Sample(14)]),
                Slot(9, 0x3ec, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdestructibleobjectform_query_get_extra_list_paths() {
    Diff::new(
        entry!(0x0047_7430, record_streams::bgsdestructibleobjectform_query_get_extra_list(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0047_5400, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 8),
                Set32(Member(2, 4), Zero),
                Answer(0x0047_5400, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 8),
                Region(3, 0xc),
                Region(13, 4),
                Region(14, 4),
                Set32(Member(2, 4), At(3)),
                Set32(Global(0x0101_a6b0), Bits(0x0004_0000)),
                Set32(Global(0x0101_a6b4), Bits(0x2001_0000)),
                Set32(Global(0x0101_7a40), Sample(9)),
                Set32(Global(0x0101_7a44), Sample(10)),
                Set8(Member(3, 4), Bits(2)),
                Set32(Member(3, 8), At(13)),
                Set32(Member(13, 0), At(14)),
                Set8(Member(14, 1), Zero),
                Answer(0x0047_5400, &[At(2)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b6b0, &[Bits(0xbfa3_0a16)]),
                Answer(0x0047_5ab0, &[Sample(8)]),
                Answer(0x0047_6b20, &[Bits(0xbf82_c100)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 8),
                Set32(Member(2, 4), Bits(0x3433_0000)),
                Set32(Global(0x0101_a6b0), Bits(0x8000_0000)),
                Set32(Global(0x0101_a6b4), Bits(0xc004_4142)),
                Answer(0x0047_5400, &[At(2)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b6b0, &[Bits(0xc022_0a14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 8),
                Region(3, 5),
                Set32(Member(2, 4), At(3)),
                Set32(Global(0x0101_a6b0), Bits(0x8000_0000)),
                Set32(Global(0x0101_a6b4), Bits(0xc004_4142)),
                Set32(Global(0x0101_7a40), Sample(9)),
                Set32(Global(0x0101_7a44), Sample(10)),
                Set8(Member(3, 4), Zero),
                Answer(0x0047_5400, &[At(2)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b6b0, &[Bits(0x4022_0a14)]),
                Answer(0x0047_5ab0, &[Sample(8)]),
                Answer(0x0047_6b20, &[Bits(0xbf82_c100)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 8),
                Region(3, 0xc),
                Region(13, 8),
                Region(14, 4),
                Region(16, 4),
                Set32(Member(2, 4), At(3)),
                Set32(Global(0x0101_a6b0), Bits(0x8000_0000)),
                Set32(Global(0x0101_a6b4), Bits(0xc004_4142)),
                Set32(Global(0x0101_7a40), Sample(9)),
                Set32(Global(0x0101_7a44), Sample(10)),
                Set8(Member(3, 4), Bits(0x80)),
                Set32(Member(3, 8), At(13)),
                Set32(Member(13, 0), At(14)),
                Set8(Member(14, 1), Bits(0xff)),
                Set32(Member(13, 4), At(16)),
                Set8(Member(16, 1), Zero),
                Answer(0x0047_5400, &[At(2)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b6b0, &[Bits(0x4022_0a14)]),
                Answer(0x0047_5ab0, &[Sample(8)]),
                Answer(0x0047_6b20, &[Bits(0xbf82_c100)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_destructible_object_form_preload_replacement_models_paths() {
    Diff::new(entry!(
        0x0047_7780,
        record_streams::bgs_destructible_object_form_preload_replacement_models(Ptr, u32)
    ))
    .family(&LEAVES)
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
                Region(2, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x10), Bits(1)),
                Answer(0x0040_b460, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x00c3_c590, &[Sample(5)]),
                Answer(0x006f_74f0, &[Sample(6), Sample(9)]),
                Answer(0x0047_7640, &[Sample(7)]),
                Answer(0x0044_6990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_74f0, &[Sample(6), Sample(9)]),
                Answer(0x0047_7640, &[Sample(7)]),
                Answer(0x0044_6990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 0x14),
                Set32(Member(0, 4), At(2)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_74f0, &[Sample(6)]),
                Answer(0x0047_7640, &[Sample(7)]),
                Answer(0x0044_6990, &[Bits(0x2000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesbipedmodelform_query_offset_paths() {
    Diff::new(entry!(0x0048_0ef0, record_streams::tesbipedmodelform_query_offset(u32, u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_8da0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0056_7790, &[Zero]),
                    Answer(0x0048_1230, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0056_7790, &[Bits(1)]),
                    Answer(0x0040_1170, &[Zero]),
                    Answer(0x0048_1230, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0056_7790, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x2a)]),
                    Answer(0x005f_0cc0, &[Sample(6)]),
                    Answer(0x0048_1230, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesbipedmodelform_query_offset_2_paths() {
    Diff::new(
        entry!(0x0048_0f80, record_streams::tesbipedmodelform_query_offset_2(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0047_a300, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0048_1280, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0048_1280, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Bits(0x2a)]),
                Answer(0x005f_0cc0, &[Sample(6)]),
                Answer(0x0048_1280, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_get_biped_tes_model_paths() {
    Diff::new(
        entry!(0x0048_1090, record_streams::tes_biped_model_form_get_biped_tes_model(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0048_1150, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0048_1150, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Bits(0x2a)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_1150, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescontainer_update_extra_is_default_paths() {
    Diff::new(entry!(
        0x0048_1540,
        record_streams::tescontainer_update_extra_is_default(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 8),
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 8),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xc),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0040_e980, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xc),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x0040_e690, &[Sample(9)]),
                Answer(0x0040_e980, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn object_get_paths() {
    Diff::new(entry!(0x0049_c7b0, record_streams::object_get(Ptr, Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(0x2082_2211)),
                    Set32(Member(1, 0), Bits(0x1000_a210)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(0x4002_2419)),
                    Set32(Member(1, 0), Bits(0x5000_6414)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(0x7f82_241a)),
                    Set32(Member(1, 0), Bits(0x7080_6414)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x0049_c800, record_streams::get_offset(Ptr, Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), Bits(0x08c1_0001)),
                    Set32(Member(1, 4), Bits(0x0121_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), Bits(0x0080_0080)),
                    Set32(Member(1, 4), Bits(0x4000_0002)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), Bits(0x7fb0_0080)),
                    Set32(Member(1, 4), Bits(0x0028_0008)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_extra_total_count_paths() {
    Diff::new(
        entry!(0x004b_c8f0, record_streams::item_change_get_extra_total_count(Ptr, bool) -> i32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Region(2, 8),
                Region(7, 8),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), Zero),
                Answer(0x0041_d120, &[Zero, Bits(4)]),
                Answer(0x0041_8ab0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Region(2, 8),
                Region(7, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0041_d120, &[Zero]),
                Answer(0x0041_8ab0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 4),
                Region(2, 8),
                Region(7, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0041_d120, &[Zero]),
                Answer(0x0041_8770, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_test_extra_has_leveled_item_paths() {
    Diff::new(
        entry!(0x004b_cb70, record_streams::inventorychanges_test_extra_has_leveled_item(Ptr) -> bool),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(4, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Bits(2)),
                Answer(0x0041_8750, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(4, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0041_8750, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_remove_original_changes_paths() {
    Diff::new(entry!(
        0x004b_cbd0,
        record_streams::item_change_remove_original_changes(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(5, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x0041_8630, &[Bits(1)]),
                Answer(0x0041_8600, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(5, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x0041_8630, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_number_leveled_extra_paths() {
    Diff::new(entry!(0x004b_cc30, record_streams::item_change_number_leveled_extra(Ptr) -> i32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0041_8750, &[Bits(1)]),
                    Answer(0x0041_8770, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0041_8750, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn inventorychanges_test_extra_test_d030_paths() {
    Diff::new(
        entry!(0x004b_ccb0, record_streams::inventorychanges_test_extra_test_d030(Ptr) -> bool),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(4, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Bits(1)),
                Answer(0x0041_d030, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(4, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0041_d030, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_get_worn_paths() {
    Diff::new(entry!(0x004b_ddd0, record_streams::item_change_get_worn(Ptr, u8) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(2, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Bits(1)),
                    Answer(0x0041_8ab0, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(2, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0041_8ab0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_script_paths() {
    Diff::new(entry!(0x004b_de40, record_streams::item_change_get_script(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Bits(1)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x0041_8800, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0041_8800, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Bits(0x8000_0000)),
                    Answer(0x0041_8800, &[Zero, Bits(0x8000_0000), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_script_locals_paths() {
    Diff::new(entry!(0x004b_dea0, record_streams::item_change_get_script_locals(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Bits(2)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x0041_8830, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0041_8830, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Bits(0x8000_0000)),
                    Answer(0x0041_8830, &[Zero, Bits(0x8000_0000), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn inventorychanges_invoke_extra_after_load_game_paths() {
    Diff::new(entry!(
        0x004b_ed00,
        record_streams::inventorychanges_invoke_extra_after_load_game(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0042_6020, &[Sample(5), Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_save_game_paths() {
    Diff::new(entry!(
        0x004b_ed60,
        record_streams::item_change_save_game(Ptr, u32)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 0), Zero),
                Answer(0x0086_5df0, &[Sample(3)]),
                Answer(0x0086_5e50, &[Sample(4)]),
                Answer(0x0086_5f20, &[Sample(5)]),
                Answer(0x0086_5ff0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 8),
                Region(9, 8),
                Set32(Member(0, 0), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x0086_5df0, &[Sample(3)]),
                Answer(0x0086_5e50, &[Sample(4)]),
                Answer(0x0086_5f20, &[Sample(5)]),
                Answer(0x0042_6a30, &[Sample(8), Sample(11)]),
                Answer(0x0086_5ff0, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 8),
                Region(9, 8),
                Set32(Member(0, 0), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), At(9)),
                Set32(Member(9, 0), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0086_5df0, &[Sample(3)]),
                Answer(0x0086_5e50, &[Sample(4)]),
                Answer(0x0086_5f20, &[Sample(5)]),
                Answer(0x0042_6a30, &[Sample(8)]),
                Answer(0x0086_5ff0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_invoke_extra_after_load_game_buffer_paths() {
    Diff::new(entry!(
        0x004b_ef60,
        record_streams::inventorychanges_invoke_extra_after_load_game_buffer(Ptr, u32)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 8),
                Region(6, 8),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x0042_ceb0, &[Sample(5), Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 8),
                Region(6, 8),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x0042_ceb0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_test_extra_get_worn_paths() {
    Diff::new(
        entry!(0x004b_fc80, record_streams::inventorychanges_test_extra_get_worn(Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0xc),
                Region(14, 8),
                Region(15, 0xc),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(1, 4), At(14)),
                Set32(Member(14, 0), At(15)),
                Set32(Member(14, 4), Zero),
                Answer(0x0040_1170, &[Bits(0x18), Bits(0x8000_0018)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0xc),
                Region(5, 8),
                Region(9, 8),
                Region(14, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 0), At(5)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Set32(Member(1, 4), At(14)),
                Set32(Member(14, 0), Zero),
                Answer(0x0040_1170, &[Bits(0x18)]),
                Answer(0x0041_8ab0, &[Bits(0x80), Zero]),
                Answer(0x004b_fd80, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0xc),
                Region(5, 8),
                Region(9, 8),
                Region(14, 8),
                Region(15, 0xc),
                Region(18, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 0), At(5)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Set32(Member(1, 4), At(14)),
                Set32(Member(14, 0), At(15)),
                Set32(Member(15, 0), At(18)),
                Set32(Member(18, 0), Zero),
                Set32(Member(14, 4), Zero),
                Answer(0x0040_1170, &[Bits(0x18), Bits(0x18)]),
                Answer(0x0041_8ab0, &[Bits(0x80), Zero]),
                Answer(0x004b_fd80, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 0xc),
                Region(5, 8),
                Region(14, 8),
                Region(15, 0xc),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 0), At(5)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), Zero),
                Set32(Member(1, 4), At(14)),
                Set32(Member(14, 0), At(15)),
                Set32(Member(14, 4), Zero),
                Answer(0x0040_1170, &[Bits(0x18), Bits(0x8000_0018)]),
                Answer(0x0041_8ab0, &[Bits(0x80)]),
                Answer(0x004b_fd80, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_invoke_in_order_paths() {
    Diff::new(entry!(
        0x004d_4030,
        record_streams::inventorychanges_invoke_in_order(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
                Answer(0x004b_ed00, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_get_offset_paths() {
    Diff::new(
        entry!(0x004d_43c0, record_streams::inventorychanges_get_offset(Ptr, u32, u32) -> i32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(0x2000_0400)])],
            &[Arguments(&[Zero, Bits(0x2000_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Bits(0x40)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Bits(0x40)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x41)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Region(12, 0xc),
                Region(15, 4),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(5, 0), At(12)),
                Set32(Member(5, 4), Zero),
                Set32(Member(12, 8), Bits(0x4000_0000)),
                Set32(Member(12, 0), At(15)),
                Set32(Member(15, 0), Bits(0x41)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0080_0000), Bits(0x41)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), Bits(0x3435_0000)),
                Set32(Member(4, 8), Bits(0x0080_0000)),
                Set32(Member(4, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0080_0000), Bits(0x41)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(7, 8),
                Region(9, 8),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), Bits(0x3435_0000)),
                Set32(Member(4, 8), Bits(0x0080_0000)),
                Set32(Member(4, 0), At(7)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0080_0000), Bits(0x0010_0041)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(7, 8),
                Region(9, 8),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), Bits(0x3435_0000)),
                Set32(Member(4, 8), Bits(0x0080_0000)),
                Set32(Member(4, 0), At(7)),
                Set32(Member(7, 0), Zero),
                Set32(Member(7, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_get_offset_2_paths() {
    Diff::new(
        entry!(0x004d_4480, record_streams::inventorychanges_get_offset_2(Ptr, u32, i32) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(1)])],
            &[Arguments(&[Zero, Bits(0x8000_0000), Bits(u32::MAX)])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0xffff_fffb)]),
                Region(0, 4),
                Region(3, 8),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0xffff_fffb)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0xffff_fffb)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Region(12, 0xc),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(1)),
                Set32(Member(5, 0), At(12)),
                Set32(Member(5, 4), Zero),
                Set32(Member(12, 8), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0xffff_fff0)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Region(12, 0xc),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(3)),
                Set32(Member(5, 0), At(12)),
                Set32(Member(5, 4), Zero),
                Set32(Member(12, 8), Bits(1)),
                Set32(Member(12, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0xffff_fff0)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Region(12, 0xc),
                Region(15, 8),
                Region(17, 8),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(3)),
                Set32(Member(5, 0), At(12)),
                Set32(Member(5, 4), Zero),
                Set32(Member(12, 8), Bits(1)),
                Set32(Member(12, 0), At(15)),
                Set32(Member(15, 4), At(17)),
                Set32(Member(17, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Region(3, 8),
                Region(4, 0xc),
                Region(5, 8),
                Region(12, 0xc),
                Region(15, 8),
                Region(17, 4),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(4, 8), Bits(3)),
                Set32(Member(5, 0), At(12)),
                Set32(Member(5, 4), Zero),
                Set32(Member(12, 8), Bits(1)),
                Set32(Member(12, 0), At(15)),
                Set32(Member(15, 4), At(17)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_list_head_paths() {
    Diff::new(entry!(0x0050_c000, record_streams::update_list_head(Ptr, u32, u16) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x0048_78a0, &[Bits(1)]),
                    Answer(0x0071_7e50, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x0048_78a0, &[Zero]),
                    Answer(0x0050_bf90, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(14, 8),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), Zero),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(5, 4),
                    Region(14, 8),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), Zero),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                    Answer(0x0040_1000, &[Bits(4)]),
                    Answer(0x0096_a2d0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(5, 4),
                    Region(14, 8),
                    Region(15, 4),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), At(15)),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                    Answer(0x0040_1000, &[Bits(4)]),
                    Answer(0x0096_a2d0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Zero, Zero, Zero, Bits(1)]),
                    Answer(0x0050_bf90, &[Bits(1)]),
                    Answer(0x005a_e3d0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(5, 4),
                    Region(14, 8),
                    Region(15, 4),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), At(15)),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                    Answer(0x0040_1000, &[Zero, Zero]),
                    Answer(0x00ec_43fb, &[Zero, Zero, Zero, Bits(1)]),
                    Answer(0x0050_bf90, &[Bits(1)]),
                    Answer(0x005a_e3d0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(5, 4),
                    Region(14, 8),
                    Region(15, 4),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), At(15)),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                    Answer(0x0040_1000, &[Zero, Zero]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000), Zero, Bits(1)]),
                    Answer(0x005a_e3d0, &[Sample(10), Sample(23)]),
                    Answer(0x0050_bf90, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Region(4, 8),
                    Region(5, 4),
                    Region(14, 8),
                    Region(15, 4),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(14)),
                    Set32(Member(14, 0), At(15)),
                    Set32(Member(14, 4), Zero),
                    Answer(0x0048_78a0, &[Bits(8)]),
                    Answer(0x0071_7e50, &[At(4)]),
                    Answer(0x0040_1000, &[Zero, Zero]),
                    Answer(0x00ec_43fb, &[Zero, Bits(0x2000_0000), Zero, Bits(1)]),
                    Answer(0x0050_bf90, &[Zero, Bits(1)]),
                    Answer(0x005a_e3d0, &[Sample(23)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x0048_78a0, &[Zero]),
                    Answer(0x0050_bf90, &[Bits(2)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_e3d0, &[Sample(28)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x0048_78a0, &[Zero]),
                    Answer(0x0050_bf90, &[Bits(1)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0096_a2d0, &[Sample(27)]),
                    Answer(0x005a_e3d0, &[Sample(28)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesfaction_invoke_offset_paths() {
    Diff::new(entry!(
        0x005f_d690,
        record_streams::tesfaction_invoke_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0048_c9d0, &[Sample(3)]),
                Answer(0x0042_8110, &[Sample(4), Sample(7)]),
                Answer(0x0042_80f0, &[Bits(1), Zero]),
                Answer(0x0086_5e50, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0048_c9d0, &[Sample(3)]),
                Answer(0x0042_8110, &[Sample(4), Sample(7)]),
                Answer(0x0042_80f0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0048_c9d0, &[Sample(3)]),
                Answer(0x0042_8110, &[Sample(4), Sample(7)]),
                Answer(0x0042_80f0, &[Zero, Bits(1)]),
                Answer(0x0086_5e50, &[Sample(9), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_dialogue_package_data_copy_paths() {
    Diff::new(entry!(
        0x0067_b310,
        record_streams::tes_dialogue_package_data_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(2, 0xc), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_0b30, &[Sample(10)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0067_f030, &[Sample(13)]),
                Answer(0x0067_f4d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0067_f030, &[Sample(13)]),
                Answer(0x0067_f4d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Bits(2)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f4d0, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_follow_package_data_copy_paths() {
    Diff::new(entry!(
        0x0067_c110,
        record_streams::tes_follow_package_data_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0xc),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_0b30, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0xc),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0xc),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f4d0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0xc),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Bits(0x4000_0000)]),
                Answer(0x0067_f030, &[Sample(9)]),
                Answer(0x0067_f4d0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_use_item_package_data_copy_paths() {
    Diff::new(entry!(
        0x0067_c860,
        record_streams::tes_use_item_package_data_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_0b30, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Bits(0x1000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f4d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Bits(0x1000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1000, &[Bits(0x20)]),
                Answer(0x0067_f030, &[Sample(7)]),
                Answer(0x0067_f4d0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn change_data_initialize_paths() {
    Diff::new(entry!(0x0085_5010, record_streams::change_data_initialize(Ptr, Ptr, u32) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(1, 0x10),
                    Answer(0x0085_3130, &[Zero]),
                    Answer(0x0040_4eb0, &[Sample(5)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0084_4700, &[Sample(8)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                    Answer(0x0085_4e40, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(1, 0x10),
                    Answer(0x0085_3130, &[Bits(1)]),
                    Answer(0x0085_4e40, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(1, 0x10),
                    Answer(0x0085_3130, &[Zero]),
                    Answer(0x0040_4eb0, &[Sample(5)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0096_a2d0, &[Sample(7)]),
                    Answer(0x0084_4700, &[Sample(8)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                    Answer(0x0085_4e40, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_save_load_game_save_numeric_id_paths() {
    Diff::new(entry!(
        0x0085_7a10,
        record_streams::tes_save_load_game_save_numeric_id(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(1, 8),
                Region(0, 0x18),
                Answer(0x0057_4900, &[Bits(1), Bits(1)]),
                Answer(0x0086_1b70, &[Sample(5), Sample(11)]),
                Answer(0x0040_1460, &[Sample(7), Sample(12)]),
                Answer(0x0085_7bd0, &[Sample(8), Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(1, 8),
                Region(0, 0x18),
                Answer(0x0057_4900, &[Zero, Bits(1)]),
                Answer(0x0040_1460, &[Sample(7), Sample(12)]),
                Answer(0x0085_7bd0, &[Sample(8), Sample(13)]),
                Answer(0x0086_1b70, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_add_form_to_deferred_deletions_list_paths() {
    Diff::new(entry!(
        0x0085_a3d0,
        record_streams::tes_save_load_game_add_form_to_deferred_deletions_list(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_list_contains_paths() {
    Diff::new(entry!(
        0x0085_a410,
        record_streams::tessaveloadgame_update_list_contains(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
                Answer(0x0090_5330, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_invoke_map_get_at_paths() {
    Diff::new(entry!(
        0x0085_f010,
        record_streams::tessaveloadgame_invoke_map_get_at(Ptr, Ptr, u16)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Region(0, 0x5c),
                Answer(0x0085_3130, &[Bits(1)]),
                Answer(0x0085_efc0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Region(0, 0x5c),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0085_efc0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_list_contains_2_paths() {
    Diff::new(entry!(
        0x0085_f710,
        record_streams::tessaveloadgame_update_list_contains_2(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_invoke_ref_get_node_paths() {
    Diff::new(entry!(
        0x0085_f750,
        record_streams::tessaveloadgame_invoke_ref_get_node(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ff98)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(8, 8),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), At(8)),
                Set32(Member(8, 0), Bits(1)),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1), Bits(1)]),
                Answer(0x0085_f810, &[Bits(1), Bits(1)]),
                Answer(0x0043_fcd0, &[Zero, Zero]),
                Answer(0x008c_d210, &[Sample(7), Sample(15)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(8, 8),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0085_f810, &[Bits(1)]),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x008c_d210, &[Sample(7)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(8, 8),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), At(8)),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x0085_f810, &[Bits(1)]),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x008c_d210, &[Sample(7)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(8, 8),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), At(8)),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1), Bits(0x8000_0000)]),
                Answer(0x0085_f810, &[Bits(1), Zero]),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x008c_d210, &[Sample(7), Sample(15)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(8, 8),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), At(8)),
                Set32(Member(8, 0), Bits(0x8000_0000)),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1), Bits(0x8000_0000)]),
                Answer(0x0085_f810, &[Bits(1), Bits(0x8000_0000)]),
                Answer(0x0043_fcd0, &[Zero, Bits(0x8000_0000)]),
                Answer(0x008c_d210, &[Sample(7), Sample(15)]),
                Answer(0x0043_d410, &[Sample(13)]),
                Answer(0x00a5_9c60, &[Sample(14)]),
                Answer(0x0047_0470, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_get_saving_allowed_paths() {
    Diff::new(
        entry!(0x0086_16f0, record_streams::tes_save_load_game_get_saving_allowed(Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Bits(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Zero]),
                Answer(0x0093_a740, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x0070_2640, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Zero]),
                Answer(0x0093_a740, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Zero]),
                Answer(0x0093_a740, &[Zero]),
                Answer(0x004a_4040, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Zero]),
                Answer(0x0093_a740, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0070_23c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x004f_8960, &[Zero, Zero]),
                Answer(0x0093_a740, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0070_23c0, &[Bits(3)]),
                Answer(0x0070_2640, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_add_created_base_object_paths() {
    Diff::new(entry!(
        0x0086_1780,
        record_streams::tes_save_load_game_add_created_base_object(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005b_5e40, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Bits(1)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Zero]),
                Answer(0x005b_5e40, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Bits(0x80)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_add_numeric_id_to_array_paths() {
    Diff::new(
        entry!(0x0086_1b70, record_streams::tes_save_load_game_add_numeric_id_to_array(Ptr, u32) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0046_9860, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x7c),
                Region(4, 0x10),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Member(0, 0x78), At(4)),
                Set32(Member(4, 0xc), Zero),
                Answer(0x0046_9860, &[Zero]),
                Answer(0x0086_3d90, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x7c),
                Region(4, 0x10),
                Region(6, 8),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Member(0, 0x78), At(4)),
                Set32(Member(4, 0xc), Bits(2)),
                Set32(Member(4, 4), At(6)),
                Set32(Member(6, 0), Bits(0x10)),
                Set32(Member(6, 4), Zero),
                Answer(0x0046_9860, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_query_data_handler_has_form_paths() {
    Diff::new(
        entry!(0x0086_1c00, record_streams::tessaveloadgame_query_data_handler_has_form(Ptr, u32) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0046_9860, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x7c),
                Region(4, 0x10),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Member(0, 0x78), At(4)),
                Set32(Member(4, 0xc), Zero),
                Answer(0x0046_9860, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0004)]),
                Region(0, 0x7c),
                Region(4, 0x10),
                Region(6, 0x14),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Member(0, 0x78), At(4)),
                Set32(Member(4, 0xc), Bits(0xc000_0000)),
                Set32(Member(4, 4), At(6)),
                Answer(0x0046_9860, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_invoke_get_tick_count_import_paths() {
    Diff::new(entry!(
        0x0086_1ea0,
        record_streams::tes_invoke_get_tick_count_import(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e464), Bits(0xffff_f440)),
                Set32(Global(0x011d_ea10), Sample(4)),
                Answer(0x00fd_f060, &[Bits(0xffff_fff9)]),
                Answer(0x0070_5e80, &[Zero]),
                Answer(0x0045_7d70, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e464), Bits(0xffff_f440)),
                Answer(0x00fd_f060, &[Bits(0x7fff_fff9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_log_error_paths() {
    Diff::new(entry!(
        0x0086_1ee0,
        record_streams::tessaveloadgame_update_log_error(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x81),
                Answer(0x005b_5e40, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Bits(0x80)]), Region(0, 0x81)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_use_save_game_blocks_paths() {
    Diff::new(
        entry!(0x0086_2110, record_streams::tes_save_load_game_use_save_game_blocks(Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x008d_f040, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x008d_f040, &[Bits(0x20), Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_invoke_array_remove_at_paths() {
    Diff::new(entry!(
        0x0086_23a0,
        record_streams::tessaveloadgame_invoke_array_remove_at(Ptr, u32)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Region(2, 0x10),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Region(2, 0x10),
                Region(4, 8),
                Region(5, 4),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0xc), Bits(2)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Member(4, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Region(2, 0x10),
                Region(4, 4),
                Region(5, 4),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0xc), Bits(2)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x0048_6b80, &[Sample(7)]),
                Answer(0x0040_1030, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_operator_new_paths() {
    Diff::new(entry!(
        0x0086_32a0,
        record_streams::tessaveloadgame_update_operator_new(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x0047_c850, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Bits(1)),
                Answer(0x0047_c850, &[Bits(0x80)]),
                Answer(0x0086_3d90, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Zero),
                Answer(0x0047_c850, &[Bits(0x80)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0047_01d0, &[Sample(5)]),
                Answer(0x0086_3d90, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Zero),
                Answer(0x0047_c850, &[Bits(0x80)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0086_3d90, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_pointer_map_unsigned_int_change_data_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_3480, record_streams::ni_t_pointer_map_unsigned_int_change_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3640, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3640, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_pointer_map_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_34b0, record_streams::ni_t_pointer_map_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3740, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3740, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_pointer_map_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor_paths(
) {
    Diff::new(entry!(0x0086_34e0, record_streams::ni_t_pointer_map_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3860, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3860, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_pointer_map_unsigned_int_void_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_3510, record_streams::ni_t_pointer_map_unsigned_int_void_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3960, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3960, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_pointer_map_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor_paths(
) {
    Diff::new(entry!(0x0086_3540, record_streams::ni_t_pointer_map_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3cd0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3cd0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn tessaveloadgame_destruct_2_paths() {
    Diff::new(entry!(0x0086_3570, record_streams::tessaveloadgame_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0086_3ea0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0086_3ea0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_t_large_primitive_array_destruct_paths() {
    Diff::new(
        entry!(0x0086_3f30, record_streams::ni_t_large_primitive_array_destruct(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0086_40e0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0086_40e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_map_base_unsigned_int_change_data_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_3f60, record_streams::ni_t_map_base_unsigned_int_change_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_36a0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_36a0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_map_base_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_3f90, record_streams::ni_t_map_base_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_37a0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_37a0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_map_base_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor_paths(
) {
    Diff::new(entry!(0x0086_3fc0, record_streams::ni_t_map_base_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_38c0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_38c0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_map_base_unsigned_int_void_p_scalar_deleting_destructor_paths() {
    Diff::new(entry!(0x0086_3ff0, record_streams::ni_t_map_base_unsigned_int_void_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_39c0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_39c0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor_paths()
{
    Diff::new(entry!(0x0086_4020, record_streams::ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0086_3d30, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0086_3d30, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn initialize_paths() {
    Diff::new(entry!(0x004f_cc20, record_streams::initialize(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Global(0x0101_3974), Sample(3)),
                Set32(Global(0x0102_2958), Sample(5)),
                Set32(Global(0x0101_6248), Sample(15)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn save_stats_add_extra_stat_paths() {
    Diff::new(entry!(
        0x0085_58a0,
        record_streams::save_stats_add_extra_stat(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(4, 8),
            Region(0, 8),
            Answer(0x0040_4eb0, &[Sample(3)]),
            Answer(0x0040_1000, &[At(4), Sample(7)]),
            Answer(0x0044_a670, &[Sample(6)]),
            Answer(0x0040_6d30, &[Sample(9)]),
            Answer(0x005a_e3d0, &[Sample(11)]),
            Answer(0x0040_4ee0, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_initialize_paths() {
    Diff::new(entry!(0x0085_ef80, record_streams::tessaveloadgame_initialize(Ptr, u16) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_1000, &[Sample(2)]),
                Answer(0x0040_1460, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_update_set_loading_state_paths() {
    Diff::new(entry!(
        0x0085_f3d0,
        record_streams::tessaveloadgame_update_set_loading_state(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x18),
            Set32(Global(0x011d_e45c), Sample(4)),
            Answer(0x0085_79e0, &[Sample(5)]),
            Answer(0x0045_34f0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_update_reference_apply_havok_block_paths() {
    Diff::new(entry!(
        0x0085_f6c0,
        record_streams::tessaveloadgame_update_reference_apply_havok_block(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x18),
            Set32(Global(0x011d_e45c), Sample(4)),
            Answer(0x0085_79e0, &[Sample(5)]),
            Answer(0x0056_0530, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn changes_map_construct_paths() {
    Diff::new(entry!(0x0086_35d0, record_streams::changes_map_construct(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn changes_map_destruct_paths() {
    Diff::new(entry!(
        0x0086_3640,
        record_streams::changes_map_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_36a0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn changes_map_destruct_2_paths() {
    Diff::new(entry!(
        0x0086_36a0,
        record_streams::changes_map_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_construct_paths() {
    Diff::new(entry!(0x0086_36d0, record_streams::tessaveloadgame_construct(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_destruct_3_paths() {
    Diff::new(entry!(
        0x0086_3740,
        record_streams::tessaveloadgame_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_37a0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_4_paths() {
    Diff::new(entry!(
        0x0086_37a0,
        record_streams::tessaveloadgame_destruct_4(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_construct_2_paths() {
    Diff::new(entry!(0x0086_37d0, record_streams::tessaveloadgame_construct_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_destruct_5_paths() {
    Diff::new(entry!(
        0x0086_3860,
        record_streams::tessaveloadgame_destruct_5(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_38c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_6_paths() {
    Diff::new(entry!(
        0x0086_38c0,
        record_streams::tessaveloadgame_destruct_6(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_construct_3_paths() {
    Diff::new(entry!(0x0086_38f0, record_streams::tessaveloadgame_construct_3(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_destruct_7_paths() {
    Diff::new(entry!(
        0x0086_3960,
        record_streams::tessaveloadgame_destruct_7(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_39c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_8_paths() {
    Diff::new(entry!(
        0x0086_39c0,
        record_streams::tessaveloadgame_destruct_8(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_construct_4_paths() {
    Diff::new(entry!(0x0086_39f0, record_streams::tessaveloadgame_construct_4(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_destruct_9_paths() {
    Diff::new(entry!(
        0x0086_3cd0,
        record_streams::tessaveloadgame_destruct_9(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_3d30, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_10_paths() {
    Diff::new(entry!(
        0x0086_3d30,
        record_streams::tessaveloadgame_destruct_10(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_construct_5_paths() {
    Diff::new(entry!(0x0086_3e30, record_streams::tessaveloadgame_construct_5(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_destruct_11_paths() {
    Diff::new(entry!(
        0x0086_3ea0,
        record_streams::tessaveloadgame_destruct_11(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0086_3f00, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_destruct_12_paths() {
    Diff::new(entry!(
        0x0086_3f00,
        record_streams::tessaveloadgame_destruct_12(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn change_data_query_map_get_at_paths() {
    Diff::new(entry!(0x0085_5100, record_streams::change_data_query_map_get_at(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0085_3130, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_do_write_paths() {
    Diff::new(entry!(0x0085_6300, record_streams::tessaveloadgame_do_write(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0044_a670, &[Sample(3)]),
                Answer(0x0085_6350, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}
