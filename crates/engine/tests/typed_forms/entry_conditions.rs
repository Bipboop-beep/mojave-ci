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
        d.inputs(&[
            Input::Of(&PATHS[..paths.len()]),
            Input::Of(if float { FLOAT_BITS } else { SEEDS }),
        ])
        .setup(move |e, c| world(e, paths[c.word(0) as usize], c.word(1)))
    }
}

use engine_fallout_forms::units::fallout_shared::{
    combatformulas, gameplayformulas, packagedatadialogue, run_00647960, tesnpc,
};
use engine_typed::forms::{entry_conditions, FORMS};

#[test]
fn bgs_impact_data_save_paths() {
    Diff::new(entry!(
        0x0058_e450,
        entry_conditions::bgs_impact_data_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0058_e3a0, &[Sample(4)]),
                Answer(0x0048_5e20, &[Sample(5)]),
                Answer(0x0058_de80, &[Zero]),
                Answer(0x0059_3320, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(5)]),
                Answer(0x0058_de80, &[Zero]),
                Answer(0x0059_3320, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5e20, &[Sample(5)]),
                Answer(0x0058_e3a0, &[Sample(7)]),
                Answer(0x0058_de80, &[Zero]),
                Answer(0x0059_3320, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(5)]),
                Answer(0x0058_de80, &[Bits(1)]),
                Answer(0x0048_5680, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Region(13, 0x10),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), At(13)),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(5)]),
                Answer(0x0058_de80, &[Zero]),
                Answer(0x0059_3320, &[Sample(9)]),
                Answer(0x0048_5910, &[Sample(15)]),
                Answer(0x0048_5680, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_value_address_paths() {
    Diff::new(entry!(0x0058_e790, entry_conditions::query_value_address(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(2, 4),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x0043_d4d0, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(2, 4),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0043_d4d0, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(2, 4),
                    Set32(Member(0, 0x40), Bits(2)),
                    Answer(0x0043_d4d0, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(0x8000_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsimpactdataset_get_case_paths() {
    Diff::new(entry!(0x0058_e8f0, entry_conditions::bgsimpactdataset_get_case(u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x13)])],
                &[Arguments(&[Bits(1)])],
                &[Arguments(&[Bits(2)])],
                &[Arguments(&[Bits(3)])],
                &[Arguments(&[Bits(4)])],
                &[Arguments(&[Bits(6)])],
                &[Arguments(&[Bits(8)])],
                &[Arguments(&[Bits(9)])],
                &[Arguments(&[Bits(0x10)])],
                &[Arguments(&[Bits(5)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_shader_texture_set_query_string_characters_paths() {
    Diff::new(entry!(0x0059_2e70, entry_conditions::bs_shader_texture_set_query_string_characters(Ptr, u32) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[Bits(5), Zero]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(9), Bits(1)]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(1), Bits(2)]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(1), Bits(3)]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(1), Bits(4)]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(1), Bits(5)]), Region(2,4), Set8(Member(2,0),Zero), Answer(0x0040_8da0, &[At(2)])], &[Arguments(&[Bits(1), Bits(0x8000_0005)])], &[Arguments(&[Bits(1), Bits(5)]), Answer(0x0040_8da0, &[Zero])]], false).run().assert_same();
}

#[test]
fn bgstextureset_invoke_set_string_paths() {
    Diff::new(entry!(
        0x0059_3030,
        entry_conditions::bgstextureset_invoke_set_string(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Zero, Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(2), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(3), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(4), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(5), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[Arguments(&[Bits(1), Bits(0x8000_0005), Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn media_location_controller_init_item_paths() {
    Diff::new(entry!(
        0x0059_62e0,
        entry_conditions::media_location_controller_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Member(0, 0x88), Zero),
                Set32(Member(0, 0x8c), Zero),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa0), Zero),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(0, 0xac), Zero),
                Set32(Member(0, 0xb0), Zero),
                Set32(Member(0, 0xb4), Zero),
                Set32(Member(0, 0x60), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4ab0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Member(0, 0x88), Zero),
                Set32(Member(0, 0x8c), Zero),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa0), Zero),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(0, 0xac), Zero),
                Set32(Member(0, 0xb0), Zero),
                Set32(Member(0, 0xb4), Zero),
                Set32(Member(0, 0x60), Bits(0x0800_0000)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(9)]),
                Answer(0x0048_5d50, &[Sample(10)]),
                Answer(0x0046_1600, &[Bits(0x0800_0000)]),
                Answer(0x0048_4ab0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Member(0, 0x88), Zero),
                Set32(Member(0, 0x8c), Zero),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(0, 0xa0), Zero),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(0, 0xac), Zero),
                Set32(Member(0, 0xb0), Zero),
                Set32(Member(0, 0xb4), Zero),
                Set32(Member(0, 0x60), Bits(0x0800_0000)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(9)]),
                Answer(0x0048_5d50, &[Sample(10)]),
                Answer(0x0046_1600, &[Zero]),
                Answer(0x005b_5e40, &[Sample(13)]),
                Answer(0x0048_4ab0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsperk_destruct_paths() {
    Diff::new(entry!(0x005e_a2c0, entry_conditions::bgsperk_destruct(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Answer(0x00ec_5fce, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Zero]),
                    Answer(0x0068_08b0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(3)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Answer(0x00ec_5fce, &[Sample(3)]),
                    Answer(0x0040_1030, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(1)]),
                    Answer(0x0068_08b0, &[Sample(5)]),
                    Answer(0x0040_1030, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_perk_is_perk_attainable_paths() {
    Diff::new(entry!(0x005e_ba00, entry_conditions::bgs_perk_is_perk_attainable(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0068_0f70, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(3, 4),
                    Region(9, 4),
                    Set16(Member(3, 0), Zero),
                    Set16(Member(9, 0), Zero),
                    Answer(0x0068_0f70, &[Bits(0x2000), Bits(0x2000), Zero]),
                    Answer(0x0041_3f40, &[At(3), At(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(3, 4),
                    Region(9, 4),
                    Region(11, 8),
                    Set16(Member(3, 0), Zero),
                    Set16(Member(9, 0), Bits(0x46)),
                    Answer(0x0068_0f70, &[Bits(0x2000), Bits(0x2000), Zero]),
                    Answer(0x0041_3f40, &[At(3), At(9), At(11)]),
                    Answer(0x0059_f3c0, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_challenge_save_paths() {
    Diff::new(entry!(
        0x005f_5540,
        entry_conditions::tes_challenge_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3)]),
                Answer(0x0047_a240, &[Sample(4)]),
                Answer(0x0048_cca0, &[Sample(5)]),
                Answer(0x0048_2cb0, &[Sample(6)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_5e20, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3)]),
                Answer(0x0047_a240, &[Sample(4)]),
                Answer(0x0048_cca0, &[Sample(5)]),
                Answer(0x0048_2cb0, &[Sample(6)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3)]),
                Answer(0x0047_a240, &[Sample(4)]),
                Answer(0x0048_cca0, &[Sample(5)]),
                Answer(0x0048_2cb0, &[Sample(6)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5e20, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Region(15, 0x10),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), At(15)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3)]),
                Answer(0x0047_a240, &[Sample(4)]),
                Answer(0x0048_cca0, &[Sample(5)]),
                Answer(0x0048_2cb0, &[Sample(6)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(9)]),
                Answer(0x0048_5910, &[Sample(17)]),
                Answer(0x0048_5680, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_string_text_paths() {
    Diff::new(entry!(0x005f_6ed0, entry_conditions::query_string_text(Ptr) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0040_8da0, &[Bits(2), Sample(2), Zero]),
                Answer(0x0044_a670, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_buffer_write_paths() {
    Diff::new(entry!(
        0x005f_6f70,
        entry_conditions::update_buffer_write(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_79b0, &[Sample(2), Sample(6), Sample(8), Sample(12)]),
                Answer(
                    0x0040_8da0,
                    &[Bits(1), Sample(4), Sample(7), Bits(1), Sample(10)],
                ),
                Answer(0x0044_a670, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_79b0, &[Sample(2), Sample(6), Sample(8), Sample(12)]),
                Answer(0x0040_8da0, &[Bits(1), Sample(4), Sample(7), Zero]),
                Answer(0x0044_a670, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_tescreature_paths() {
    Diff::new(entry!(0x005f_7230, entry_conditions::tescreature_tescreature(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x118),
                    Set32(Global(0x011c_3f2c), Sample(26)),
                    Set32(Global(0x011c_b550), Sample(28)),
                    Answer(0x005f_75e0, &[Sample(1)]),
                    Answer(0x0047_fdc0, &[Sample(2)]),
                    Answer(0x0048_9a60, &[Sample(3)]),
                    Answer(0x004f_15a0, &[Sample(20)]),
                    Answer(0x005f_7a40, &[Sample(21)]),
                    Answer(0x0047_ef50, &[Sample(22)]),
                    Answer(0x0047_ee00, &[Sample(23)]),
                    Answer(0x0047_eed0, &[Sample(24)]),
                    Answer(0x0047_ef00, &[Sample(25)]),
                    Answer(0x0045_16b0, &[Zero]),
                    Answer(0x0047_d800, &[Sample(29)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x118),
                    Set32(Global(0x011c_3f2c), Sample(26)),
                    Answer(0x005f_75e0, &[Sample(1)]),
                    Answer(0x0047_fdc0, &[Sample(2)]),
                    Answer(0x0048_9a60, &[Sample(3)]),
                    Answer(0x004f_15a0, &[Sample(20)]),
                    Answer(0x005f_7a40, &[Sample(21)]),
                    Answer(0x0047_ef50, &[Sample(22)]),
                    Answer(0x0047_ee00, &[Sample(23)]),
                    Answer(0x0047_eed0, &[Sample(24)]),
                    Answer(0x0047_ef00, &[Sample(25)]),
                    Answer(0x0045_16b0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tescreature_query_setting_value_address_paths() {
    Diff::new(
        entry!(0x005f_beb0, entry_conditions::tescreature_query_setting_value_address(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(2, 4),
                Set32(Member(0, 0x154), Zero),
                Answer(0x0043_d4d0, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(2, 4),
                Set32(Member(0, 0x154), Bits(1)),
                Answer(0x0043_d4d0, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Region(2, 4),
                Set32(Member(0, 0x154), Bits(2)),
                Answer(0x0043_d4d0, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x158),
                Set32(Member(0, 0x154), Bits(0x8000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_actor_base_test_frame_bytes_paths() {
    Diff::new(
        entry!(0x005f_c5f0, entry_conditions::tes_actor_base_test_frame_bytes(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_c110, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x005f_65d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x005f_65d0, &[Bits(1)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(0x005f_c530, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x005f_65d0, &[Bits(1)]),
                Answer(0x005f_0cc0, &[Bits(1)]),
                Answer(0x005f_c590, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x005f_65d0, &[Bits(1)]),
                Answer(0x005f_0cc0, &[Bits(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_actor_base_test_actor_paths() {
    Diff::new(entry!(0x005f_dfa0, entry_conditions::tes_actor_base_test_actor(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_c110, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                    Answer(0x0045_bb80, &[Sample(4)]),
                    Answer(0x005f_65d0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                    Answer(0x0045_bb80, &[Sample(4)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x005f_0cc0, &[Zero]),
                    Answer(0x005f_df60, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                    Answer(0x0045_bb80, &[Sample(4)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x005f_0cc0, &[Bits(1)]),
                    Answer(0x005f_df80, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_c110, &[Bits(1), Sample(3)]),
                    Answer(0x0045_bb80, &[Sample(4)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x005f_0cc0, &[Bits(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_get_weight_paths() {
    Diff::new(entry!(0x0060_4250, entry_conditions::tesnpc_get_weight(Ptr) -> f32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0094_4300, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1fc),
                    Set32(Member(0, 0xc), Bits(7)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Member(0, 0x1f8), Zero),
                    Answer(0x004a_c110, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1fc),
                    Set32(Member(0, 0xc), Bits(7)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x0010_0100)),
                    Set32(Member(0, 0x1f8), Bits(0xbf80_10c0)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1fc),
                    Set32(Member(0, 0xc), Bits(7)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3773_8000)),
                    Set32(Member(0, 0x1f8), Bits(0x2700)),
                    Region(2, 0x70),
                    Answer(0x004a_c110, &[Bits(1), At(2)]),
                    Answer(0x005f_0cc0, &[Bits(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_invoke_get_bool_setting_value_paths() {
    Diff::new(entry!(
        0x0060_44e0,
        entry_conditions::ni_pointer_invoke_get_bool_setting_value(Ptr, i32, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Region(3, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set8(Member(3, 0), Bits(1)),
                Answer(0x0040_8d60, &[At(3)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Region(3, 4),
                Region(4, 0x24),
                Set32(Global(0x011d_ea3c), At(4)),
                Set8(Member(3, 0), Zero),
                Set32(Member(4, 0x20), Zero),
                Answer(0x0040_8d60, &[At(3)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(5), Zero, Sample(2)]),
                Region(3, 4),
                Region(4, 0x24),
                Region(5, 0x1f4),
                Set32(Global(0x011d_ea3c), At(4)),
                Set8(Member(3, 0), Zero),
                Set32(Member(4, 0x20), Zero),
                Set32(Member(5, 0x1f0), Zero),
                Answer(0x0040_8d60, &[At(3)]),
                Answer(0x0048_4ee0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(0x4000_0000), Sample(2)]),
                Region(3, 4),
                Region(4, 0x24),
                Set32(Global(0x011d_ea3c), At(4)),
                Set8(Member(3, 0), Zero),
                Set32(Member(4, 0x20), Zero),
                Region(6, 0x11a0),
                Set32(Global(0x011d_59e8), At(6)),
                Answer(0x0040_8d60, &[At(3)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(5), Zero, Sample(2)]),
                Region(3, 4),
                Region(4, 0x24),
                Region(5, 0x1f4),
                Region(6, 4),
                Region(7, 0x10),
                Region(8, 8),
                Set32(Global(0x011d_ea3c), At(4)),
                Set8(Member(3, 0), Zero),
                Set32(Member(4, 0x20), Zero),
                Set32(Member(5, 0x1f0), Zero),
                Set32(Global(0x011d_ea10), Sample(13)),
                Answer(0x0040_8d60, &[At(3)]),
                Answer(0x0048_4ee0, &[At(6)]),
                Answer(0x004a_c110, &[At(7)]),
                Answer(0x0089_1170, &[At(8), At(8)]),
                Answer(0x0045_64f0, &[Bits(1)]),
                SlotAt(Member(5, 0x30), 9, 0x2c, &[Zero]),
                Answer(0x0040_6d00, &[Zero]),
                Answer(0x0063_3c90, &[Sample(12)]),
                Answer(0x0045_68c0, &[Sample(14)]),
                Answer(0x006e_5cc0, &[Sample(15)]),
                Answer(0x0045_cec0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_get_f32_paths() {
    Diff::new(entry!(0x0061_3120, entry_conditions::tesrace_get_f32(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Bits(0x8000_0024)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0xc0e2_1000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Bits(0x0380_00a8)),
                    Set32(Global(0x0101_2060), Bits(0x0080_0000)),
                    Set32(Global(0x0101_2064), Bits(0x3870_0801)),
                    Set32(Global(0x0101_712c), Sample(4)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_get_f32_2_paths() {
    Diff::new(entry!(0x0061_3160, entry_conditions::tesrace_get_f32_2(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Set32(Member(0, 0xa4), Bits(0xc1de_1609)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0xe016_0a44)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Set32(Member(0, 0xa4), Bits(0x7f80_0091)),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0x6080_0000)),
                    Set32(Global(0x0101_7718), Sample(4)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_skill_save_paths() {
    Diff::new(entry!(0x0061_7fc0, entry_conditions::tes_skill_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_5910, &[Sample(3)]),
                    Answer(0x0048_2cb0, &[Sample(4)]),
                    Answer(0x0048_e370, &[Sample(5)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x0048_5e20, &[Sample(8)]),
                    Answer(
                        0x0048_2cd0,
                        &[Sample(11), Sample(12), Sample(13), Sample(14)],
                    ),
                    Answer(0x0048_5680, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_5910, &[Sample(3)]),
                    Answer(0x0048_2cb0, &[Sample(4)]),
                    Answer(0x0048_e370, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(8)]),
                    Answer(
                        0x0048_2cd0,
                        &[Sample(11), Sample(12), Sample(13), Sample(14)],
                    ),
                    Answer(0x0048_5680, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_5910, &[Sample(3)]),
                    Answer(0x0048_2cb0, &[Sample(4)]),
                    Answer(0x0048_e370, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(8)]),
                    Answer(
                        0x0048_2cd0,
                        &[Sample(11), Sample(12), Sample(13), Sample(14)],
                    ),
                    Answer(0x0048_5680, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatformulas_query_setting_ai_melee_hand_mult_paths() {
    Diff::new(entry!(0x0064_4540, entry_conditions::combatformulas_query_setting_ai_melee_hand_mult(f32, u32, bool) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Bits(1)]), Region(3,4), Answer(0x0040_3e20, &[At(3)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Region(5,4), Answer(0x0040_3e20, &[At(5)])]], true).run().assert_same();
}

#[test]
fn combatformulas_query_combat_style_block_skill_mult_paths() {
    Diff::new(entry!(0x0064_4580, entry_conditions::combatformulas_query_combat_style_block_skill_mult(Ptr, i32, u32, bool, bool) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Bits(1)]), Region(13,4), Set32(Global(0x0101_7a40),Sample(5)), Set32(Global(0x0101_7a44),Sample(6)), Answer(0x0064_4640, &[Sample(7)]), Answer(0x0064_4660, &[Sample(8)]), Answer(0x0088_5d70, &[Sample(9)]), Answer(0x009a_5480, &[Sample(10)]), Answer(0x0040_3e20, &[At(13)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Bits(0x80), Zero]), Set32(Global(0x0101_7a40),Sample(5)), Set32(Global(0x0101_7a44),Sample(6)), Answer(0x0064_4640, &[Sample(7)]), Answer(0x0064_4660, &[Sample(8)]), Answer(0x0088_5d70, &[Sample(9)]), Answer(0x004e_45e0, &[Sample(11)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero]), Region(13,4), Set32(Global(0x0101_7a40),Sample(5)), Set32(Global(0x0101_7a44),Sample(6)), Set32(Global(0x0101_622c),Sample(12)), Answer(0x0064_4640, &[Sample(7)]), Answer(0x0064_4660, &[Sample(8)]), Answer(0x0088_5d70, &[Sample(9)]), Answer(0x004e_45e0, &[Sample(11)]), Answer(0x0040_3e20, &[At(13)])]], true).run().assert_same();
}

#[test]
fn combatformulas_query_combat_style_attack_hand_bonus_paths() {
    Diff::new(entry!(0x0064_4680, entry_conditions::combatformulas_query_combat_style_attack_hand_bonus(Ptr, i32, u32, bool, bool, bool, bool, bool) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero, Bits(1), Zero, Zero]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x0064_4790, &[Sample(10)]), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x004e_4620, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero, Zero, Zero, Zero]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x004e_4620, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero, Zero, Bits(1), Zero]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x0064_47b0, &[Sample(11)]), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x004e_4620, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Bits(1), Zero, Zero, Zero]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x0051_b8e0, &[Sample(12)]), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x004e_4620, &[Sample(17)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1), Zero, Zero, Zero, Zero]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x0064_47d0, &[Sample(16)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Zero, Zero, Zero, Bits(1)]), Set32(Global(0x0101_7a40),Sample(8)), Set32(Global(0x0101_7a44),Sample(9)), Answer(0x004e_4600, &[Sample(13)]), Answer(0x0096_6a20, &[Sample(14)]), Answer(0x0079_8420, &[Sample(15)]), Answer(0x004e_4620, &[Sample(17)]), Answer(0x0064_47f0, &[Sample(18)])]], true).run().assert_same();
}

#[test]
fn combat_formulas_calc_weapon_damage_for_display_paths() {
    Diff::new(entry!(
        0x0064_50f0,
        entry_conditions::combat_formulas_calc_weapon_damage_for_display(Ptr, f32, Ptr, Ptr) -> f32
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Zero, Zero]),
                Region(4, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(6, 0xa8),
                Region(8, 4),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), At(6)),
                Set32(Global(0x0101_6410), Bits(0x42c8_0000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Global(0x0101_1590), Zero),
                Set32(Global(0x0101_1594), Bits(0x4000_0000)),
                SlotAt(
                    Member(6, 0xa4),
                    30,
                    0xc,
                    &[Sample(10), Sample(11), Sample(12)],
                ),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0040_3e20, &[At(4), At(8), At(9)]),
                Answer(0x0040_ebd0, &[Sample(13), Sample(14)]),
                Answer(0x0066_ef50, &[Sample(15)]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Zero, Zero]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero, Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Bits(1), Zero]),
                Answer(0x0064_50c0, &[Zero]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero, Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Bits(1), Zero]),
                Answer(0x0064_50c0, &[Bits(1)]),
                Answer(0x0064_5320, &[Sample(8), Sample(10)]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero, Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Region(6, 0xa8),
                Set32(Global(0x011d_ea3c), At(6)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                SlotAt(Member(6, 0xa4), 30, 0xc, &[Sample(10)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Bits(1), Zero]),
                Answer(0x0064_50c0, &[Bits(1), Zero]),
                Answer(0x0064_5320, &[Sample(8), Sample(9)]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0066_ef50, &[Sample(15)]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Zero, Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Bits(1)]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Bits(1), Zero]),
                Answer(0x0064_50c0, &[Bits(1)]),
                Answer(0x0064_5320, &[Sample(8), Sample(10)]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0092_3000, &[Sample(14)]),
                Answer(0x0059_a030, &[Sample(15)]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Zero, Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Zero, Zero]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Bits(1)]),
                Answer(0x0092_3000, &[Sample(14)]),
                Answer(0x0059_a030, &[Sample(15)]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Bits(1), Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_6410), Sample(2)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Zero, Zero]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x004b_d8d0, &[Sample(11)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Bits(1)]),
                Answer(0x0092_3000, &[Sample(14)]),
                Answer(0x0059_a030, &[Sample(15)]),
                Answer(0x004b_da70, &[Zero]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(5), Sample(1), Bits(0x8000_0000), Zero]),
                Region(4, 4),
                Region(5, 0xa0),
                Region(6, 0xa8),
                Set32(Global(0x011d_ea3c), At(6)),
                Set32(Global(0x0105_1678), Sample(17)),
                Set32(Global(0x0105_167c), Sample(18)),
                SlotAt(Member(5, 0x9c), 31, 0x10, &[Sample(7)]),
                SlotAt(Member(6, 0xa4), 30, 0xc, &[Sample(10)]),
                Answer(0x0064_5380, &[Sample(5)]),
                Answer(0x0052_4b40, &[Zero, Zero]),
                Answer(0x0064_50c0, &[Zero]),
                Answer(0x008d_85e0, &[Sample(3)]),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x004b_d8d0, &[Sample(11)]),
                Answer(0x0044_6390, &[Zero, Zero]),
                Answer(0x0066_ef50, &[Sample(15)]),
                Answer(0x0052_5ae0, &[Zero]),
                Answer(0x0064_6d00, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0052_5980, &[Bits(0xffff_fffc)]),
                Answer(0x0092_3000, &[Sample(14)]),
                Answer(0x0059_a030, &[Sample(15)]),
                Answer(0x004b_da70, &[Bits(4)]),
                Answer(0x005e_58f0, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_weap_get_attack_speed_paths() {
    Diff::new(
        entry!(0x0064_6020, entry_conditions::tes_object_weap_get_attack_speed(Ptr, bool) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x134),
                Answer(0x004b_cf60, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x134)],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_formulas_calc_hand_to_hand_damage_paths() {
    Diff::new(entry!(
        0x0064_6310,
        entry_conditions::combat_formulas_calc_hand_to_hand_damage(Ptr, bool, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, At(2), At(3)]),
                Region(2, 4),
                Region(3, 4),
                Region(4, 4),
                Set32(Global(0x0101_1588), Sample(6)),
                Set32(Global(0x0101_158c), Sample(7)),
                Set32(Global(0x0101_6410), Sample(8)),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0064_6d00, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Bits(0x80), At(2), Bits(0x3433_0000)]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x0101_6410), Sample(8)),
                Answer(0x0040_3e20, &[At(4)]),
                Answer(0x0064_6d00, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatformulas_query_float_function_paths() {
    Diff::new(entry!(0x0064_66e0, entry_conditions::combatformulas_query_float_function(f32, bool) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(2)]),
                    Region(2, 4),
                    Region(6, 4),
                    Region(10, 4),
                    Region(14, 4),
                    Answer(0x0040_3e20, &[At(2), At(6), At(10), At(14)]),
                    Answer(0x0040_8840, &[Sample(18)]),
                    Answer(0x0040_4010, &[Sample(19)]),
                    Answer(0x0040_ebd0, &[Sample(20)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(4, 4),
                    Region(8, 4),
                    Region(12, 4),
                    Region(16, 4),
                    Answer(0x0040_3e20, &[At(4), At(8), At(12), At(16)]),
                    Answer(0x0040_8840, &[Sample(18)]),
                    Answer(0x0040_4010, &[Sample(19)]),
                    Answer(0x0040_ebd0, &[Sample(20)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combatformulas_query_case_paths() {
    Diff::new(entry!(0x0064_6880, entry_conditions::combatformulas_query_case(Ptr, i32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(8)]),
                    Region(0, 4),
                    Set32(Global(0x0101_6410), Bits(0x42c8_0000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_1590), Zero),
                    Set32(Global(0x0101_1594), Bits(0x4000_0000)),
                    Slot(0, 0xc, &[Sample(2), Sample(3)]),
                    Answer(0x0040_ebd0, &[Sample(4), Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1c)]),
                    Region(0, 4),
                    Set32(Global(0x0101_6410), Bits(0x42c8_0000)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Slot(0, 0xc, &[Sample(6)]),
                    Answer(0x0040_ebd0, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_value_of_paths() {
    Diff::new(entry!(0x0064_79e0, entry_conditions::query_value_of(u32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Region(2, 4),
                    Region(4, 4),
                    Answer(0x006a_78f0, &[Sample(1)]),
                    Answer(0x0040_3e20, &[At(2), At(4)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Region(4, 4),
                    Answer(0x0040_3e20, &[At(2), At(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn gameplayformulas_update_record_paths() {
    Diff::new(entry!(
        0x0064_8620,
        entry_conditions::gameplayformulas_update_record(
            Ptr, f32, f32, u32, bool, f32, f32, f32, bool
        )
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(1),
                    Zero,
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(12, 4),
                Answer(0x0040_3e20, &[At(9), At(12)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(2),
                    Zero,
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Answer(0x0040_3e20, &[At(9)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(2),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(14, 4),
                Answer(0x0040_3e20, &[At(9), At(14)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(4),
                    Zero,
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Bits(0x80),
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(22, 4),
                Answer(0x0040_3e20, &[At(9), At(22)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(4),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Bits(0x80),
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(22, 4),
                Answer(0x0040_3e20, &[At(9), At(22)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(4),
                    Zero,
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Answer(0x0040_3e20, &[At(9), At(18), At(20)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(5),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Bits(0x80),
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(28, 4),
                Answer(0x0040_3e20, &[At(9), At(28)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(5),
                    Zero,
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Bits(0x80),
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(28, 4),
                Answer(0x0040_3e20, &[At(9), At(28)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(5),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(24, 4),
                Region(26, 4),
                Answer(0x0040_3e20, &[At(9), At(24), At(26)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(3),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Region(16, 4),
                Answer(0x0040_3e20, &[At(9), At(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Bits(0x8000_0003),
                    Bits(0x80),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Zero,
                ]),
                Region(9, 4),
                Region(0, 4),
                Answer(0x0040_3e20, &[At(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn gameplayformulas_query_record_2_paths() {
    Diff::new(entry!(0x0064_8a80, entry_conditions::gameplayformulas_query_record_2(f32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0x4020_1430)]),
                    Region(1, 4),
                    Set32(Member(1, 0), Bits(0x8009_1002)),
                    Answer(0x0040_3e20, &[At(1)]),
                ],
                &[
                    Arguments(&[Bits(0xc020_1430)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(5, 4),
                    Region(7, 4),
                    Region(9, 4),
                    Set32(Member(1, 0), Bits(0x0009_1002)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(5), At(7), At(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn gameplayformulas_query_hour_seconds_paths() {
    Diff::new(entry!(0x0064_8b00, entry_conditions::gameplayformulas_query_hour_seconds(f32, bool) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(4, 4),
                    Region(6, 4),
                    Set32(Global(0x0101_2640), Sample(2)),
                    Set32(Global(0x0101_2644), Sample(3)),
                    Answer(0x0040_3e20, &[At(4), At(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Set32(Global(0x0101_2640), Sample(2)),
                    Set32(Global(0x0101_2644), Sample(3)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_dialogue_package_data_compare_paths() {
    Diff::new(
        entry!(0x0067_b470, entry_conditions::tes_dialogue_package_data_compare(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Bits(0xff80_0002)),
                Set32(Member(2, 4), Bits(0x0080_0001)),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0xff80_0002)),
                Set32(Member(2, 0x14), Bits(0xff80_0001)),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Bits(1)),
                Set8(Member(2, 0x10), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(2, 8), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(2, 0xc), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_f600, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Bits(0x0400_0000)),
                Set32(Member(2, 0xc), Bits(1)),
                Set8(Member(0, 0x11), Bits(1)),
                Set8(Member(2, 0x11), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_f600, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(2, 0x18),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Zero),
                Set8(Member(0, 0x11), Bits(1)),
                Set8(Member(2, 0x11), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x19),
                Region(2, 0x19),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Zero),
                Set8(Member(0, 0x11), Bits(1)),
                Set8(Member(2, 0x11), Bits(1)),
                Set8(Member(0, 0x18), Bits(1)),
                Set8(Member(2, 0x18), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Region(2, 0x20),
                Set32(Member(0, 4), Bits(0x5b80_0002)),
                Set32(Member(2, 4), Bits(0x5b80_0002)),
                Set32(Member(0, 0x14), Bits(0x3f80_0002)),
                Set32(Member(2, 0x14), Bits(0x3f80_0002)),
                Set8(Member(0, 0x10), Zero),
                Set8(Member(2, 0x10), Zero),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Zero),
                Set8(Member(0, 0x11), Bits(1)),
                Set8(Member(2, 0x11), Bits(1)),
                Set8(Member(0, 0x18), Zero),
                Set8(Member(2, 0x18), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_dialogue_package_data_save_game_paths() {
    Diff::new(entry!(
        0x0067_b6f0,
        entry_conditions::tes_dialogue_package_data_save_game(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 12),
                Set32(Member(0, 0xc), At(2)),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(12),
                        Sample(21),
                        Sample(22),
                        Sample(23),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(10)]),
                Set32(Member(2, 0), Bits(5)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(12),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_follow_package_data_compare_paths() {
    Diff::new(
        entry!(0x0067_c220, entry_conditions::tes_follow_package_data_compare(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(0, 8), Bits(0x8102_0000)),
                Set32(Member(2, 8), Bits(0x0080_0001)),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(0, 8), Bits(0x0182_0000)),
                Set32(Member(2, 8), Bits(0x0182_0000)),
                Set32(Member(0, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(0, 8), Bits(0x0182_0000)),
                Set32(Member(2, 8), Bits(0x0182_0000)),
                Set32(Member(0, 4), Bits(0x0001_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0067_f600, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn patrol_ref_data_compare_paths() {
    Diff::new(entry!(0x0067_c720, entry_conditions::patrol_ref_data_compare(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x0067_dbf0, &[Bits(1)])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x0067_dbf0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_use_weapon_package_data_compare_paths() {
    Diff::new(entry!(0x0067_cfc0, entry_conditions::tes_use_weapon_package_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Bits(0x0010_0000)),
                    Set32(Member(2, 4), Bits(0x400)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0068_0220, &[Bits(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Bits(0x400)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Bits(0x0200_0000)),
                    Set32(Member(2, 4), Bits(0x400)),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(2, 8), Bits(0x2000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0068_0220, &[Zero]),
                    Answer(0x0067_f600, &[Bits(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(2, 8), Bits(0x2000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Bits(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Bits(0x2000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Bits(0x1000)),
                    Set32(Member(2, 8), Bits(0x2000)),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Zero),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Zero),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Bits(1)),
                    Set8(Member(0, 0xd), Zero),
                    Set8(Member(2, 0xd), Zero),
                    Set8(Member(0, 0xe), Bits(0x20)),
                    Set8(Member(2, 0xe), Bits(0x20)),
                    Set8(Member(0, 0xf), Zero),
                    Set8(Member(2, 0xf), Zero),
                    Set8(Member(0, 0x10), Zero),
                    Set8(Member(2, 0x10), Zero),
                    Set8(Member(0, 0x11), Bits(0x40)),
                    Set8(Member(2, 0x11), Bits(0x40)),
                    Set16(Member(0, 0x12), Bits(0x20)),
                    Set16(Member(2, 0x12), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Zero),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Bits(1)),
                    Set8(Member(0, 0xd), Zero),
                    Set8(Member(2, 0xd), Zero),
                    Set8(Member(0, 0xe), Bits(0x20)),
                    Set8(Member(2, 0xe), Bits(0x20)),
                    Set8(Member(0, 0xf), Zero),
                    Set8(Member(2, 0xf), Zero),
                    Set8(Member(0, 0x10), Zero),
                    Set8(Member(2, 0x10), Zero),
                    Set8(Member(0, 0x11), Bits(0x40)),
                    Set8(Member(2, 0x11), Bits(0x40)),
                    Set16(Member(0, 0x12), Zero),
                    Set16(Member(2, 0x12), Zero),
                    Set16(Member(0, 0x14), Zero),
                    Set16(Member(2, 0x14), Zero),
                    Set16(Member(0, 0x16), Zero),
                    Set16(Member(2, 0x16), Zero),
                    Set32(Global(0x0103_1148), Bits(0x4000_0001)),
                    Set32(Global(0x0103_114c), Bits(0x6cfc_20e0)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0040_8860, &[Bits(0x7fa1_2024), Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x24),
                    Region(2, 0x24),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Set32(Member(2, 0x20), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Zero),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Bits(1)),
                    Set8(Member(0, 0xd), Zero),
                    Set8(Member(2, 0xd), Zero),
                    Set8(Member(0, 0xe), Bits(0x20)),
                    Set8(Member(2, 0xe), Bits(0x20)),
                    Set8(Member(0, 0xf), Zero),
                    Set8(Member(2, 0xf), Zero),
                    Set8(Member(0, 0x10), Zero),
                    Set8(Member(2, 0x10), Zero),
                    Set8(Member(0, 0x11), Bits(0x40)),
                    Set8(Member(2, 0x11), Bits(0x40)),
                    Set16(Member(0, 0x12), Zero),
                    Set16(Member(2, 0x12), Zero),
                    Set16(Member(0, 0x14), Zero),
                    Set16(Member(2, 0x14), Zero),
                    Set16(Member(0, 0x16), Zero),
                    Set16(Member(2, 0x16), Zero),
                    Set32(Global(0x0103_1148), Bits(0xc000_0001)),
                    Set32(Global(0x0103_114c), Bits(0xb409_8783)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0040_8860, &[Bits(0x7fc2_0083), Bits(0x43ff_fc17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_use_weapon_package_data_save_game_paths() {
    Diff::new(entry!(
        0x0067_d550,
        entry_conditions::tes_use_weapon_package_data_save_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(16),
                        Sample(19),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(14)]),
                Answer(0x0068_0720, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Zero),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(16),
                        Sample(19),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Zero),
                Region(2, 12),
                Set32(Member(0, 8), At(2)),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(16),
                        Sample(19),
                        Sample(21),
                        Sample(22),
                        Sample(23),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(14)]),
                Set32(Member(2, 0), Bits(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn packagelocation_initialize_offset_paths() {
    Diff::new(
        entry!(0x0067_f060, entry_conditions::packagelocation_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xc),
                Set8(Member(1, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xc),
                Set8(Member(1, 0), Bits(5)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xc),
                Set8(Member(1, 0), Bits(2)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 8),
                Set8(Member(1, 0), Bits(0x82)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn package_location_set_loc_type_paths() {
    Diff::new(entry!(
        0x0067_f140,
        entry_conditions::package_location_set_loc_type(Ptr, i32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0067_8ca0, &[Zero])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x0067_8ca0, &[Bits(1), Bits(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Answer(0x0067_8ca0, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Answer(0x0067_8ca0, &[Bits(1), Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_test_crt_finite_paths() {
    Diff::new(
        entry!(0x0086_2430, entry_conditions::tessaveloadgame_test_crt_finite(Ptr, Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Bits(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x00ec_75b1, &[Zero, Zero, Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x00ec_75b1, &[Zero, Zero, Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn record_words_0058_e250_invoke_swap_word_paths() {
    Diff::new(entry!(
        0x0058_e250,
        entry_conditions::record_words_0058_e250_invoke_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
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
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn decal_words_invoke_swap_word_paths() {
    Diff::new(entry!(
        0x0059_3370,
        entry_conditions::decal_words_invoke_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
                &[
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_caravan_money_save_paths() {
    Diff::new(entry!(
        0x0059_b1b0,
        entry_conditions::tes_caravan_money_save(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0048_55a0, &[Sample(1)]),
            Answer(0x0048_7010, &[Sample(2)]),
            Answer(0x0048_a520, &[Sample(3), Sample(9), Sample(11)]),
            Answer(0x0048_e370, &[Sample(4)]),
            Answer(0x0047_a240, &[Sample(5)]),
            Answer(0x0047_b560, &[Sample(6)]),
            Answer(0x0048_5e00, &[Sample(7)]),
            Answer(0x0059_b270, &[Sample(8), Sample(10)]),
            Answer(0x0048_5680, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessound_invoke_swap_u32_paths() {
    Diff::new(entry!(
        0x005e_3020,
        entry_conditions::tessound_invoke_swap_u32(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
                &[Sample(1), Sample(10), Sample(11), Sample(12)],
            ),
            Answer(
                0x0040_7a90,
                &[
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Sample(9),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_reputation_get_offset_paths() {
    Diff::new(entry!(0x0061_6a20, entry_conditions::tes_reputation_get_offset(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x48)]], true)
        .run()
        .assert_same();
}

#[test]
fn tes_reputation_get_offset_2_paths() {
    Diff::new(entry!(0x0061_6a40, entry_conditions::tes_reputation_get_offset_2(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x4c)]], true)
        .run()
        .assert_same();
}

#[test]
fn combatformulas_get_paths() {
    Diff::new(entry!(0x0064_6250, entry_conditions::combatformulas_get(u32, i32) -> f64))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], true)
        .run()
        .assert_same();
}

#[test]
fn combatformulas_query_setting_damage_to_armor_percentage_paths() {
    Diff::new(entry!(0x0064_62e0, entry_conditions::combatformulas_query_setting_damage_to_armor_percentage(f32, f32) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Answer(0x0040_3e20, &[At(2)])]], true).run().assert_same();
}

#[test]
fn combatformulas_query_setting_block_skill_base_paths() {
    Diff::new(
        entry!(0x0064_63a0, entry_conditions::combatformulas_query_setting_block_skill_base(i32) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(1, 4),
            Answer(0x0040_3e20, &[At(1), At(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_formulas_calc_weapon_reach_paths() {
    Diff::new(entry!(0x0064_63e0, entry_conditions::combat_formulas_calc_weapon_reach(f32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0040_3e20, &[At(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_formulas_get_knockback_speed_paths() {
    Diff::new(
        entry!(0x0064_6580, entry_conditions::combat_formulas_get_knockback_speed(Ptr, i32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(6, 4),
            Region(5, 4),
            Region(10, 4),
            Region(9, 4),
            Set32(Global(0x0102_0758), Sample(3)),
            Set32(Global(0x0102_075c), Sample(4)),
            Answer(0x0066_ef50, &[Sample(2)]),
            Answer(0x0040_3e20, &[At(5), At(6), At(9), At(10)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn query_random_float_paths() {
    Diff::new(entry!(0x0064_7ae0, entry_conditions::query_random_float(f32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(5, 4),
                Region(7, 4),
                Region(9, 4),
                Answer(0x0040_3e20, &[At(1), At(3), At(5), At(7), At(9)]),
                Answer(0x0047_6b70, &[Sample(11)]),
                Answer(0x00ec_62c0, &[Sample(12)]),
                Answer(0x0064_7b70, &[Sample(13)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn object_get_paths() {
    Diff::new(entry!(0x0064_7cf0, entry_conditions::object_get(u32) -> f64))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0)])]], true)
        .run()
        .assert_same();
}

#[test]
fn query_setting_paths() {
    Diff::new(
        entry!(0x0064_7f00, entry_conditions::query_setting(u32, u32, u32, u8, u8, u8, u8) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero, Zero, Bits(1), Bits(1), Bits(1), Bits(1)]),
            Region(0, 4),
            Region(8, 4),
            Set32(Global(0x0101_2060), Zero),
            Set32(Global(0x0101_2064), Zero),
            Set32(Global(0x0101_2070), Zero),
            Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
            Set32(Global(0x0101_1590), Zero),
            Set32(Global(0x0101_1594), Bits(0x4000_0000)),
            Set32(Global(0x0103_1148), Bits(0x47ae_147b)),
            Set32(Global(0x0103_114c), Bits(0x3f84_7ae1)),
            Answer(0x0064_6800, &[Sample(4), Sample(5)]),
            Slot(0, 0xc, &[Sample(3)]),
            Answer(0x0040_3e20, &[At(8), At(8), At(8), At(8), At(8), At(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn game_play_formulas_swim_breath_time_paths() {
    Diff::new(
        entry!(0x0064_8a10, entry_conditions::game_play_formulas_swim_breath_time(i32) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(2, 4),
            Region(1, 4),
            Answer(0x0040_3e20, &[At(1), At(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn gameplayformulas_query_record_paths() {
    Diff::new(entry!(0x0064_8a50, entry_conditions::gameplayformulas_query_record(i32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0040_3e20, &[At(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn gameplayformulas_query_argument_2_paths() {
    Diff::new(
        entry!(0x0064_8c80, entry_conditions::gameplayformulas_query_argument_2(f32, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Bits(2)]),
            Region(2, 4),
            Set32(Global(0x0119_b340), Sample(3)),
            Answer(0x0040_3e20, &[At(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn game_play_formulas_get_force_lock_chance_paths() {
    Diff::new(
        entry!(0x0064_8d30, entry_conditions::game_play_formulas_get_force_lock_chance(i32, i32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 4),
            Answer(0x0040_3e20, &[At(2)]),
            Answer(0x00ec_62c0, &[Sample(4)]),
            Answer(0x004a_8f20, &[Sample(5)]),
            Answer(0x0064_7b70, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn game_play_formulas_pain_change_per_second_paths() {
    Diff::new(entry!(0x0064_8e10, entry_conditions::game_play_formulas_pain_change_per_second(f32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2638), Sample(1)),
                Set32(Global(0x0101_263c), Sample(2)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn gameplayformulas_query_record_3_paths() {
    Diff::new(entry!(0x0064_8f60, entry_conditions::gameplayformulas_query_record_3(i32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Global(0x0101_7a40), Sample(5)),
                Set32(Global(0x0101_7a44), Sample(6)),
                Answer(0x0040_3e20, &[At(1), At(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn impact_swap_destruct_paths() {
    Diff::new(entry!(
        0x0058_f010,
        entry_conditions::impact_swap_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x30),
            Region(1, 4),
            Set32(Member(0, 0), At(1)),
            Set32(Member(0, 4), Zero),
            Set32(Member(0, 8), Zero),
            Set32(Member(0, 0xc), Zero),
            Set32(Member(0, 0x10), Zero),
            Set32(Member(0, 0x14), Zero),
            Set32(Member(0, 0x18), Zero),
            Set32(Member(0, 0x1c), Zero),
            Set32(Member(0, 0x20), Zero),
            Set32(Member(0, 0x24), Zero),
            Set32(Member(0, 0x28), Zero),
            Set32(Member(0, 0x2c), Zero),
            Slot(1, 0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_data_construct_paths() {
    Diff::new(entry!(
        0x0059_2450,
        entry_conditions::initialize_data_construct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x86),
            SlotAt(Member(0, 0x38), 128, 0, &[Sample(1)]),
            SlotAt(Member(0, 0x44), 129, 0, &[Sample(2)]),
            SlotAt(Member(0, 0x50), 130, 0, &[Sample(3)]),
            SlotAt(Member(0, 0x5c), 131, 0, &[Sample(4)]),
            SlotAt(Member(0, 0x68), 132, 0, &[Sample(5)]),
            SlotAt(Member(0, 0x74), 133, 0, &[Sample(6)]),
            Answer(0x0040_3d30, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_data_clear_paths() {
    Diff::new(entry!(0x0059_24d0, entry_conditions::clear_data_clear(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x86),
                    Set32(Member(0, 0x80), Bits(1)),
                    SlotAt(Member(0, 0x38), 128, 4, &[Sample(1)]),
                    SlotAt(Member(0, 0x44), 129, 4, &[Sample(2)]),
                    SlotAt(Member(0, 0x50), 130, 4, &[Sample(3)]),
                    SlotAt(Member(0, 0x5c), 131, 4, &[Sample(4)]),
                    SlotAt(Member(0, 0x68), 132, 4, &[Sample(5)]),
                    SlotAt(Member(0, 0x74), 133, 4, &[Sample(6)]),
                    Answer(0x007b_3fa0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x86),
                    Set32(Member(0, 0x80), Zero),
                    SlotAt(Member(0, 0x38), 128, 4, &[Sample(1)]),
                    SlotAt(Member(0, 0x44), 129, 4, &[Sample(2)]),
                    SlotAt(Member(0, 0x50), 130, 4, &[Sample(3)]),
                    SlotAt(Member(0, 0x5c), 131, 4, &[Sample(4)]),
                    SlotAt(Member(0, 0x68), 132, 4, &[Sample(5)]),
                    SlotAt(Member(0, 0x74), 133, 4, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgstextureset_update_delete_paths() {
    Diff::new(entry!(
        0x0059_2560,
        entry_conditions::bgstextureset_update_delete(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Zero),
                Set32(Member(0, 0x80), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(3)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x50), 130, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x5c), 131, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x68), 132, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x74), 133, 8, &[Sample(8)]),
                Answer(0x0048_51b0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Bits(1)),
                Set32(Member(0, 0x80), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(3)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x50), 130, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x5c), 131, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x68), 132, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x74), 133, 8, &[Sample(8)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0059_3240, &[Sample(13)]),
                Answer(0x0059_32b0, &[Sample(14)]),
                Answer(0x0048_51b0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Zero),
                Set32(Member(0, 0x80), Bits(0x400)),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(3)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x50), 130, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x5c), 131, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x68), 132, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x74), 133, 8, &[Sample(8)]),
                Answer(0x007b_3fa0, &[Sample(11)]),
                Answer(0x0048_51b0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Bits(0x2000_0000)),
                Set32(Member(0, 0x80), Bits(0x400)),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(3)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x50), 130, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x5c), 131, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x68), 132, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x74), 133, 8, &[Sample(8)]),
                Answer(0x0059_32b0, &[Sample(14)]),
                Answer(0x0048_51b0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Bits(0x2000_0000)),
                Set32(Member(0, 0x80), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(3)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x50), 130, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x5c), 131, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x68), 132, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x74), 133, 8, &[Sample(8)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0059_32b0, &[Sample(14)]),
                Answer(0x0048_51b0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgstextureset_test_decal_data_differs_paths() {
    Diff::new(
        entry!(0x0059_26f0, entry_conditions::bgstextureset_test_decal_data_differs(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Region(2, 0x84),
                Set32(Member(2, 0x80), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
                Answer(0x0059_32e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Region(2, 0x84),
                Set32(Member(2, 0x80), Zero),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Zero),
                Set32(Member(0, 0x80), Zero),
                Set16(Member(0, 0x84), Zero),
                Set16(Member(2, 0x84), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
                Answer(0x0048_5270, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Region(2, 0x84),
                Set32(Member(2, 0x80), Bits(0x8000_0000)),
                Set32(Member(0, 0x80), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Bits(0x8000_0000)),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set16(Member(0, 0x84), Zero),
                Set16(Member(2, 0x84), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
                Answer(0x0059_32e0, &[Zero]),
                Answer(0x0048_5270, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x86),
                Region(2, 0x86),
                Set32(Member(2, 0x80), Bits(0x8000_0000)),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set16(Member(0, 0x84), Bits(1)),
                Set16(Member(2, 0x84), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x50), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0x5c), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x68), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x74), 133, 0xc, &[Zero]),
                Answer(0x0059_32e0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_caravan_money_destruct_paths() {
    Diff::new(entry!(
        0x0059_b0e0,
        entry_conditions::tes_caravan_money_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xb0),
            SlotAt(Member(0, 0x8c), 128, 4, &[Sample(1)]),
            SlotAt(Member(0, 0xac), 129, 4, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_caravan_money_construct_paths() {
    Diff::new(entry!(
        0x0059_b120,
        entry_conditions::tes_caravan_money_construct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xb0),
            SlotAt(Member(0, 0x8c), 128, 0, &[Sample(1)]),
            SlotAt(Member(0, 0xac), 129, 0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_caravan_money_invoke_copy_all_components_paths() {
    Diff::new(entry!(
        0x0059_b680,
        entry_conditions::tes_caravan_money_invoke_copy_all_components(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(4, 4),
                Region(0, 0xb0),
                Region(7, 4),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0059_b270, &[At(4), At(7)]),
                Slot(4, 0x14, &[Sample(5)]),
                SlotAt(Member(0, 0x8c), 128, 0x18, &[Sample(6)]),
                Slot(7, 0x14, &[Sample(8)]),
                SlotAt(Member(0, 0xac), 129, 0x18, &[Sample(9)]),
                Answer(0x0040_1170, &[Sample(10)]),
                Answer(0x004f_15a0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_caravan_money_test_compare_all_components_paths() {
    Diff::new(entry!(0x0059_b740, entry_conditions::tes_caravan_money_test_compare_all_components(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(4,4), Region(0,0x90), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0059_b270, &[At(4)]), Slot(4,0x14, &[Sample(5)]), SlotAt(Member(0,0x8c),128,0x14, &[Sample(6)]), Answer(0x0040_8b20, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(4,4), Region(0,0xb0), Region(8,4), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0059_b270, &[At(4), At(8)]), Slot(4,0x14, &[Sample(5)]), SlotAt(Member(0,0x8c),128,0x14, &[Sample(6)]), Answer(0x0040_8b20, &[Zero, Zero]), Slot(8,0x14, &[Sample(9)]), SlotAt(Member(0,0xac),129,0x14, &[Sample(10)])]], false).run().assert_same();
}

#[test]
fn actor_value_owner_get_permanent_actor_float_value_paths() {
    Diff::new(entry!(0x005f_7420, entry_conditions::actor_value_owner_get_permanent_actor_float_value(Ptr, u32) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Slot(0,4, &[Sample(2)]), Slot(0,0x18, &[Sample(3)])]], true).run().assert_same();
}

#[test]
fn tes_attack_damage_form_query_argument_paths() {
    Diff::new(entry!(0x005f_a180, entry_conditions::tes_attack_damage_form_query_argument(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(1), Zero]),
                    Prefix(1, 0x100),
                    Region(1, 0x30),
                    Answer(0x0040_6d70, &[Bits(1)]),
                    Answer(0x0046_1560, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x0040_6d70, &[Zero]),
                    Answer(0x005f_0fb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x38)]),
                    Region(0, 0x10),
                    Answer(0x0040_6d70, &[Zero]),
                    SlotAt(Member(0, 0xc), 128, 0x10, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_idle_form_check_idle_file_paths() {
    Diff::new(entry!(0x005f_f280, entry_conditions::tes_idle_form_check_idle_file(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    SlotAt(Member(0, 0x18), 128, 0x14, &[Sample(1)]),
                    Answer(0x00ec_6e30, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    SlotAt(Member(0, 0x18), 128, 0x14, &[Sample(1)]),
                    Answer(0x00ec_6e30, &[Bits(1)]),
                    Answer(0x0040_4dc0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_copy_quiets_signaling_nans() {
    fn check<T>(run: fn(&mut Engine, Ptr<T>, Ptr<T>)) {
        let mut e = Engine::new();
        let args = world(&mut e, NPC_COPY, 0);
        e.register(0x0060_3790, |_, _| Ret::default());
        run(&mut e, Ptr::new(args[0]), Ptr::new(args[1]));
        assert_eq!(e.mem.u32(args[0] + 0x1f4), 0x7fc0_1234);
        assert_eq!(e.mem.u32(args[0] + 0x1f8), 0xffc0_5678);
    }

    check(entry_conditions::tesnpc_copy);
    check(tesnpc::tesnpc_copy);
}

const NPC_COPY: &[Setup] = &[
    Arguments(&[At(0), At(1)]),
    Region(0, 0x1fc),
    Region(1, 0x1fc),
    // Both x87 copies quiet signaling NaNs while retaining sign and payload.
    Set32(Member(1, 0x1f4), Bits(0x7f80_1234)),
    Set32(Member(1, 0x1f8), Bits(0xff80_5678)),
    Answer(0x0040_1170, &[Bits(0x2a)]),
    Answer(0x0047_f190, &[Sample(3)]),
    Answer(0x0048_d630, &[Sample(4)]),
    Answer(0x0047_bdd0, &[Sample(5)]),
    Answer(0x0048_b870, &[Sample(6)]),
    Answer(0x0047_d220, &[Sample(7)]),
    Answer(0x0048_7240, &[Sample(8)]),
    Answer(0x0048_0000, &[Sample(9)]),
    Answer(0x0048_70f0, &[Sample(10)]),
    Answer(0x0048_9430, &[Sample(11)]),
    Answer(0x0048_cce0, &[Sample(12)]),
    Answer(0x0048_1c80, &[Sample(13)]),
    Answer(0x0047_fb50, &[Sample(14)]),
    Answer(0x0047_86e0, &[Sample(15)]),
    Answer(0x0063_4890, &[Sample(16)]),
    Answer(0x0040_1460, &[Sample(17)]),
    Answer(0x0050_2430, &[Sample(18)]),
    Slot(1, 0x188, &[Sample(20)]),
    Slot(0, 0x18c, &[Sample(21)]),
    SlotAt(Member(1, 0x30), 128, 0x58, &[Sample(22)]),
    SlotAt(Member(0, 0x30), 129, 0x5c, &[Sample(23)]),
    Region(2, 8),
    Set32(Member(2, 4), Zero),
    Set32(Global(0x011d_ea3c), Zero),
    Answer(0x0060_2170, &[At(3), At(2), At(3)]),
    Answer(0x0047_0470, &[Sample(25)]),
    Answer(0x0060_3b50, &[Sample(26)]),
    Answer(0x0060_2130, &[Sample(27)]),
    Answer(0x0060_2150, &[Sample(28)]),
    Answer(0x0041_69d0, &[Sample(29)]),
    Answer(0x0090_5820, &[Sample(30)]),
    Answer(0x0060_1800, &[Sample(31), Sample(32)]),
    Answer(0x0065_29a0, &[Sample(33)]),
    Answer(0x004c_0cd0, &[Sample(34)]),
];

#[test]
fn tesnpc_copy_paths() {
    Diff::new(entry!(0x0060_35e0, entry_conditions::tesnpc_copy(Ptr, Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x0040_1170, &[Zero])],
                NPC_COPY,
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_query_argument_paths() {
    Diff::new(entry!(0x0060_7850, entry_conditions::tesnpc_query_argument(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x25),
                    Prefix(0, 0x100),
                    Set8(Member(0, 0x24), Zero),
                    Answer(0x0047_f060, &[Bits(0x20)]),
                    Answer(0x0066_ec80, &[Bits(0x10)]),
                    SlotAt(Before(0, 0x100), 128, 0x144, &[Bits(8)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Answer(0x0047_f060, &[Zero]),
                    Answer(0x005f_0fb0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x33),
                    Prefix(0, 0x100),
                    Set8(Member(0, 0x24), Zero),
                    Set8(Member(0, 0x32), Bits(0x11)),
                    Answer(0x0047_f060, &[Bits(4)]),
                    Answer(0x0066_ec80, &[Bits(0x10)]),
                    SlotAt(Before(0, 0x100), 128, 0x144, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_race_form_update_set_word_at_4_paths() {
    Diff::new(entry!(
        0x0060_b240,
        entry_conditions::tes_race_form_update_set_word_at_4(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x114),
                Set32(Member(0, 0x110), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x1f8),
                Set32(Member(0, 0x110), Zero),
                Set32(Member(0, 0x1f4), Zero),
                Set32(Member(0, 0x1ec), Zero),
                Answer(0x0060_41d0, &[Zero, Sample(11)]),
                Answer(0x006e_cd40, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x1f8),
                Set32(Member(0, 0x110), Zero),
                Set32(Member(0, 0x1f4), Zero),
                Set32(Member(0, 0x1ec), Bits(1)),
                Answer(0x0060_41d0, &[Zero, Sample(11)]),
                Answer(0x006e_cd40, &[Sample(7)]),
                Slot(0, 0x4c, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x1f8),
                Set32(Member(0, 0x110), Zero),
                Set32(Member(0, 0x1f4), Zero),
                Set32(Member(0, 0x1ec), Bits(2)),
                Answer(0x0060_41d0, &[Zero, Sample(11)]),
                Answer(0x006e_cd40, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0421_d018), Zero]),
                Region(0, 0x1f8),
                Set32(Member(0, 0x110), Zero),
                Set32(Member(0, 0x1f4), Bits(0x3f80_0148)),
                Set32(Member(0, 0x1ec), Zero),
                Answer(0x0060_41d0, &[Bits(0xc000_e003)]),
                Answer(0x006e_cd40, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0423_d018), Bits(1)]),
                Region(0, 0x1f8),
                Set32(Member(0, 0x110), Zero),
                Set32(Member(0, 0x1f4), Bits(0x7f88_3040)),
                Set32(Member(0, 0x1ec), Bits(0x0002_0000)),
                Answer(0x0060_41d0, &[Bits(0xff88_3000)]),
                Answer(0x006e_cd40, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
                Answer(0x008b_78c0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn fld1_update_reset_tail_paths() {
    Diff::new(entry!(
        0x0061_7ea0,
        entry_conditions::fld1_update_reset_tail(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x5c),
            SlotAt(Member(0, 0x40), 128, 0, &[Sample(6)]),
            SlotAt(Member(0, 0x48), 129, 0, &[Sample(7)]),
            SlotAt(Member(0, 0x50), 130, 0, &[Sample(8)]),
            SlotAt(Member(0, 0x58), 131, 0, &[Sample(9)]),
            Slot(0, 0xc8, &[Sample(10)]),
            Answer(0x0046_0110, &[Sample(11)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tescaravan_destruct_paths() {
    Diff::new(entry!(
        0x0059_afc0,
        entry_conditions::tescaravan_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x84),
            Answer(0x0059_b0e0, &[Sample(8)]),
            Answer(0x00ec_5fce, &[Sample(9)]),
            Answer(0x0047_b520, &[Sample(10)]),
            Answer(0x0048_e7d0, &[Sample(11)]),
            Answer(0x0047_a1a0, &[Sample(12)]),
            Answer(0x0040_2c40, &[Sample(13)]),
            Answer(0x0048_a490, &[Sample(14)]),
            Answer(0x0059_1300, &[Sample(15)]),
            Answer(0x0050_e9f0, &[Sample(16)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(0x005e_d790, entry_conditions::initialize_offset_2(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_77e8), Sample(1)),
                Set32(Global(0x0103_0ff0), Sample(3)),
                Set32(Global(0x0102_31a8), Sample(5)),
                Set32(Global(0x0101_df44), Sample(7)),
                Set32(Global(0x0101_e2bc), Sample(9)),
                Set32(Global(0x0101_7870), Sample(11)),
                Set32(Global(0x0101_b268), Sample(14)),
                Set32(Global(0x0101_81e8), Sample(17)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesactorbase_tesactorbase_paths() {
    Diff::new(entry!(0x005f_75e0, entry_conditions::tesactorbase_tesactorbase(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x108),
                Answer(0x0050_f6f0, &[Sample(1)]),
                Answer(0x0047_c700, &[Sample(2)]),
                Answer(0x0048_1610, &[Sample(3)]),
                Answer(0x0047_bd10, &[Sample(4)]),
                Answer(0x0048_cfe0, &[Sample(5)]),
                Answer(0x0047_ec40, &[Sample(6)]),
                Answer(0x0048_71d0, &[Sample(7)]),
                Answer(0x0047_ff70, &[Sample(8)]),
                Answer(0x0047_f9c0, &[Sample(9)]),
                Answer(0x0040_2d00, &[Sample(10)]),
                Answer(0x0048_8f50, &[Sample(11)]),
                Answer(0x0048_cc50, &[Sample(12)]),
                Answer(0x005f_78e0, &[Sample(13)]),
                Answer(0x0047_5350, &[Sample(14)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_creature_destruct_paths() {
    Diff::new(entry!(
        0x005f_7900,
        entry_conditions::tes_creature_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x118),
            Answer(0x005f_7b80, &[Sample(17)]),
            Answer(0x0048_9ae0, &[Sample(18)]),
            Answer(0x0047_fdf0, &[Sample(19)]),
            Answer(0x0047_5380, &[Sample(20)]),
            Answer(0x0048_9070, &[Sample(21)]),
            Answer(0x0059_1300, &[Sample(22)]),
            Answer(0x0047_f9f0, &[Sample(23)]),
            Answer(0x0047_ffa0, &[Sample(24)]),
            Answer(0x0048_7200, &[Sample(25)]),
            Answer(0x0047_ecb0, &[Sample(26)]),
            Answer(0x0048_d060, &[Sample(27)]),
            Answer(0x0048_1680, &[Sample(28)]),
            Answer(0x0047_c880, &[Sample(29)]),
            Answer(0x0050_f740, &[Sample(30)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_tesnpc_paths() {
    Diff::new(entry!(0x0060_1170, entry_conditions::tesnpc_tesnpc(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20c),
                Set32(Global(0x011d_e45c), Sample(30)),
                Answer(0x005f_75e0, &[Sample(1)]),
                Answer(0x0048_b800, &[Sample(2)]),
                Answer(0x00ec_782f, &[Sample(18)]),
                Answer(0x0063_3c90, &[Sample(19), Sample(20), Sample(21)]),
                Answer(0x0096_a2d0, &[Sample(22)]),
                Answer(0x0060_b9e0, &[Sample(23)]),
                Answer(0x004f_15a0, &[Sample(24)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(31), Sample(32)]),
                Answer(0x006e_5cc0, &[Sample(33)]),
                Answer(0x0060_1800, &[Sample(34)]),
                Answer(0x0065_21e0, &[Sample(35)]),
                Answer(0x0065_29a0, &[Sample(36)]),
                Answer(0x0096_11e0, &[Bits(1), Zero, Bits(1), Zero]),
                Answer(0x0060_b3b0, &[Sample(37), Sample(38)]),
                Answer(0x005f_7b50, &[Sample(39)]),
                Answer(0x006e_cd40, &[Sample(40)]),
                Answer(0x0047_ef50, &[Sample(26)]),
                Answer(0x0047_ee00, &[Sample(27)]),
                Answer(0x0047_eed0, &[Sample(28)]),
                Answer(0x0047_ef00, &[Sample(29)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_2_paths() {
    Diff::new(entry!(0x0061_5560, entry_conditions::construct_2(Ptr)))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x4c)]], true)
        .run()
        .assert_same();
}

#[test]
fn tes_weight_form_initialize_data_component_paths() {
    Diff::new(entry!(
        0x0091_0b10,
        entry_conditions::tes_weight_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 8)]], true)
    .run()
    .assert_same();
}

#[test]
fn random_float_reads_factor_before_offset() {
    fn check(run: fn(&mut Engine, f32) -> i32) {
        let mut e = Engine::new();
        const BASE: u32 = 0x011c_ee24;
        const OFFSET: u32 = 0x011c_f314;
        const FACTOR: u32 = 0x011c_ed28;
        const RANGE: u32 = 0x011c_eb38;
        e.map(0x011c_e000, 0x2000);
        e.register(0x0040_3e20, |e, args| {
            // Mark lookups with byte reads so the audit orders them with float loads.
            e.mem.u8(args[0]);
            Ret {
                eax: args[0] + 4,
                ..Ret::default()
            }
        });
        for address in [0x0047_6b70, 0x00ec_62c0, 0x0064_7b70] {
            e.register(address, |_, _| Ret::default());
        }

        e.mem.read_audit_begin();
        run(&mut e, 1.0);
        let reads: Vec<_> = e
            .mem
            .read_audit_end()
            .into_iter()
            .filter(|(at, _)| (0x011c_e000..0x011d_0000).contains(at))
            .collect();
        assert_eq!(
            reads,
            [
                (BASE, 1),
                (BASE + 4, 4),
                (OFFSET, 1),
                (FACTOR, 1),
                (FACTOR + 4, 4),
                (OFFSET + 4, 4),
                (RANGE, 1),
                (RANGE + 4, 4),
                (RANGE, 1),
                (RANGE + 4, 4),
            ]
        );
    }

    check(entry_conditions::query_random_float);
    check(run_00647960::fn_00647ae0);
}

#[test]
fn interpolation_reads_high_before_both_low_values() {
    fn check(run: fn(&mut Engine, f32) -> f32) {
        let mut e = Engine::new();
        const LIMIT: u32 = 0x011d_111c;
        const LOW: u32 = 0x011d_061c;
        const HIGH: u32 = 0x011d_08a4;
        const FIRST_LOW: u32 = LOW + 4;
        const SECOND_LOW: u32 = DATA;
        e.map(0x011d_0000, 0x2000);
        e.map(SECOND_LOW, WORD);
        e.mem.set_f32(LIMIT + 4, 2.0);
        e.mem.set_f32(FIRST_LOW, 3.0);
        e.mem.set_f32(SECOND_LOW, 6.0);
        e.mem.set_f32(HIGH + 4, 10.0);
        let mut lows = [FIRST_LOW, SECOND_LOW].into_iter();
        e.register_double(0x0040_3e20, move |e, args| {
            // Each byte read marks a lookup, before the caller reads the returned pointer.
            e.mem.u8(args[0]);
            let eax = if args[0] == LOW {
                lows.next().unwrap()
            } else {
                args[0] + 4
            };
            Ret {
                eax,
                ..Ret::default()
            }
        });

        e.mem.read_audit_begin();
        let result = run(&mut e, 1.0);
        let reads: Vec<_> = e
            .mem
            .read_audit_end()
            .into_iter()
            .filter(|(at, _)| (0x011d_0000..0x011d_2000).contains(at) || *at == SECOND_LOW)
            .collect();
        assert_eq!(
            reads,
            [
                (LIMIT, 1),
                (LIMIT + 4, 4),
                (LIMIT, 1),
                (LIMIT + 4, 4),
                (LOW, 1),
                (HIGH, 1),
                (LOW, 1),
                (HIGH + 4, 4),
                (SECOND_LOW, 4),
                (FIRST_LOW, 4),
            ]
        );
        assert_eq!(result, 5.0);
    }

    check(entry_conditions::gameplayformulas_query_record_2);
    check(gameplayformulas::fn_00648a80);
}

#[test]
fn dialogue_save_rechecks_the_flag_and_location_after_saving_the_flag() {
    fn check<T>(run: fn(&mut Engine, Ptr<T>, Ptr)) {
        const PACKAGE: u32 = DATA;
        const LOCATION: u32 = PACKAGE + 0xc;
        const BUFFER: u32 = DATA + 0x100;
        const REPLACEMENT: u32 = DATA + 0x200;
        for keep_flag in [true, false] {
            let mut e = Engine::new();
            e.map(DATA, REGION_SIZE);
            e.mem.set_u32(LOCATION, DATA + 0x300);
            e.register(0x0086_5df0, |_, _| Ret::default());
            e.register_double(0x0086_5e50, move |e, args| {
                // The presence byte is the only byte saved from outside the package.
                if !(PACKAGE..PACKAGE + 0x20).contains(&args[1]) {
                    assert_eq!(e.mem.u8(args[1]), 1);
                    e.mem.set_u8(args[1], u8::from(keep_flag));
                    e.mem.set_u32(LOCATION, REPLACEMENT);
                }
                Ret::default()
            });
            e.register(0x0067_fb60, |e, args| {
                e.mem.set_u32(args[1], args[0]);
                Ret::default()
            });

            e.mem.read_audit_begin();
            run(&mut e, Ptr::new(PACKAGE), Ptr::new(BUFFER));
            let location_reads = e
                .mem
                .read_audit_end()
                .into_iter()
                .filter(|&(at, _)| at == LOCATION)
                .count();
            assert_eq!(location_reads, if keep_flag { 2 } else { 1 });
            assert_eq!(e.mem.u32(LOCATION), REPLACEMENT);
            assert_eq!(e.mem.u32(BUFFER), if keep_flag { REPLACEMENT } else { 0 });
        }
    }

    check(entry_conditions::tes_dialogue_package_data_save_game);
    check(packagedatadialogue::tes_dialogue_package_data_save_game);
}

#[test]
fn enabled_texture_setting_skips_the_player_read() {
    fn check<T>(run: fn(&mut Engine, Ptr<T>, i32, Ptr)) {
        const SETTING: u32 = 0x011d_5ae0;
        const PLAYER: u32 = 0x011d_ea3c;
        let mut e = Engine::new();
        e.map(SETTING, 1);
        e.map(PLAYER, 4);
        e.mem.set_u8(SETTING, 1);
        e.register(0x0040_8d60, |_, args| Ret {
            eax: args[0] + 4,
            ..Ret::default()
        });
        e.register(0x0066_b0d0, |e, args| {
            e.mem.set_u32(args[0], args[1]);
            Ret::default()
        });
        e.map(DATA, WORD);
        e.mem.set_u32(DATA, 1);
        e.mem.read_audit_begin();
        run(&mut e, Ptr::new(DATA + 4), 0, Ptr::new(DATA));
        let reads = e.mem.read_audit_end();
        assert_eq!(e.mem.u32(DATA), 0);
        assert!(reads.contains(&(SETTING, 1)));
        assert!(!reads.contains(&(PLAYER, WORD)));
    }

    check(entry_conditions::ni_pointer_invoke_get_bool_setting_value);
    check(tesnpc::fn_006044e0);
}

#[test]
fn player_weight_reloads_after_a_missing_race() {
    fn check<T>(run: fn(&mut Engine, Ptr<T>) -> f32) {
        const WEIGHT: u32 = DATA + 0x1f8;
        let mut e = Engine::new();
        e.map(DATA, 0x200);
        e.map(0x0101_2060, 8);
        e.mem.set_f64(0x0101_2060, 0.0);
        e.mem.set_f32(WEIGHT, 0.0);
        e.register(0x0084_e3a0, |_, _| Ret {
            eax: 7,
            ..Ret::default()
        });
        e.register(0x004a_c110, |_, _| Ret::default());
        for (bits, expected) in [
            (0x3f80_0000, 0x3f80_0000),
            (0x8000_0000, 0x8000_0000),
            (0x7fc0_5678, 0x7fc0_5678),
            (0x7f80_1234, 0x7fc0_1234),
            (0xff80_5678, 0xffc0_5678),
        ] {
            e.mem.set_u32(WEIGHT, bits);
            let weight = run(&mut e, Ptr::new(DATA));
            assert_eq!(weight.to_bits(), expected);
        }
        e.mem.set_f32(WEIGHT, 0.0);
        e.register(0x004a_c110, |e, _| {
            e.mem.set_f32(WEIGHT, 1.25);
            Ret::default()
        });
        e.mem.read_audit_begin();
        let weight = run(&mut e, Ptr::new(DATA));
        let reads: Vec<_> = e
            .mem
            .read_audit_end()
            .into_iter()
            .filter(|(at, _)| *at == WEIGHT || *at == 0x0101_2060)
            .collect();
        assert_eq!(reads, [(WEIGHT, 4), (0x0101_2060, 8), (WEIGHT, 4)]);
        assert_eq!(weight.to_bits(), 1.25_f32.to_bits());
    }

    check(entry_conditions::tesnpc_get_weight);
    check(tesnpc::tesnpc_get_weight);
}

#[test]
fn unmodified_attack_speed_quiets_signaling_nan() {
    fn check(run: fn(&mut Engine, Ptr, bool) -> f32) {
        let mut e = Engine::new();
        e.map(DATA, 0x134);
        for (bits, expected) in [
            (0x3f80_0000, 0x3f80_0000),
            (0x8000_0000, 0x8000_0000),
            (0x7fc0_5678, 0x7fc0_5678),
            (0x7f80_1234, 0x7fc0_1234),
            (0xff80_5678, 0xffc0_5678),
        ] {
            e.mem.set_u32(DATA + 0x130, bits);
            let speed = run(&mut e, Ptr::new(DATA), false);
            assert_eq!(speed.to_bits(), expected);
        }
    }

    check(entry_conditions::tes_object_weap_get_attack_speed);
    check(combatformulas::tes_object_weap_get_attack_speed);
}
