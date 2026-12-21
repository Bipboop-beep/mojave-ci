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

use engine_typed::forms::{actor_forms, FORMS};

#[test]
fn bgs_save_game_buffer_invoke_change_flags_2_paths() {
    Diff::new(entry!(
        0x0058_06e0,
        actor_forms::bgs_save_game_buffer_invoke_change_flags_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_5df0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_load_game_buffer_update_change_flags_paths() {
    Diff::new(entry!(
        0x0058_0730,
        actor_forms::bgs_load_game_buffer_update_change_flags(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Answer(0x0048_4da0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_48a0, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0048_4da0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_paths() {
    Diff::new(entry!(0x0058_07a0, actor_forms::clear(Ptr, u32)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x84),
                    Answer(0x0045_34f0, &[Sample(2)]),
                    Answer(0x0042_ce30, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Answer(0x0045_34f0, &[Sample(2)]),
                    Answer(0x0042_ce30, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_form_array_query_offset_paths() {
    Diff::new(entry!(0x0058_bb50, actor_forms::ni_form_array_query_offset(Ptr, u32, u32) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x20), Sample(2)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[Arguments(&[Bits(0x3430_0000), Zero, Sample(2)])],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(2)),
                    Answer(0x004d_6170, &[Bits(1), Zero]),
                    Answer(0x0058_b510, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(2)),
                    Answer(0x004d_6170, &[Bits(1), Bits(0x8000_0000)]),
                    Answer(0x0058_b510, &[Zero, Bits(1)]),
                    Answer(0x0058_b470, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 0x10),
                    Region(9, 8),
                    Set32(Member(0, 0xc), Bits(2)),
                    Set32(Member(9, 4), Zero),
                    Set32(Member(9, 0), Zero),
                    Answer(0x004d_6170, &[Bits(1), Bits(0x8000_0000)]),
                    Answer(0x0058_b510, &[Zero, Bits(1)]),
                    Answer(0x0058_b470, &[Bits(0x80)]),
                    Answer(0x0089_1170, &[At(9)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 0x10),
                    Region(9, 8),
                    Set32(Member(0, 0xc), Bits(2)),
                    Set32(Member(9, 4), Bits(0x1000_0000)),
                    Set32(Member(9, 0), Bits(0x1000)),
                    Answer(0x004d_6170, &[Bits(1), Bits(0x8000_0000)]),
                    Answer(0x0058_b510, &[Zero, Bits(1)]),
                    Answer(0x0058_b470, &[Bits(0x80)]),
                    Answer(0x0089_1170, &[At(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_impact_data_update_copy_all_components_paths() {
    Diff::new(entry!(
        0x0058_dd10,
        actor_forms::bgs_impact_data_update_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x54),
                Region(0, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0059_32b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsimpactdataset_start_form_paths() {
    Diff::new(entry!(
        0x0058_ed50,
        actor_forms::bgsimpactdataset_start_form(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x48), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_5710, &[Sample(26)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(2, 0x10),
                Set32(Member(0, 0x1c), At(2)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x48), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_5710, &[Sample(26)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsimpactdataset_update_set_impact_paths() {
    Diff::new(entry!(
        0x0058_eeb0,
        actor_forms::bgsimpactdataset_update_set_impact(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x011c_a834), Sample(1)),
                Answer(
                    0x0058_f7f0,
                    &[
                        Sample(2),
                        Sample(4),
                        Sample(6),
                        Sample(8),
                        Sample(10),
                        Sample(12),
                        Sample(14),
                        Sample(16),
                        Sample(18),
                        Sample(20),
                    ],
                ),
                Answer(
                    0x0083_74e0,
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
                    ],
                ),
                Answer(0x0083_7500, &[Sample(22)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011c_a834), Sample(1)),
                Answer(
                    0x0083_74e0,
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
                    ],
                ),
                Answer(0x0083_7500, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsimpactdataset_query_map_lookup_paths() {
    Diff::new(
        entry!(0x0058_f6f0, actor_forms::bgsimpactdataset_query_map_lookup(Ptr, u32, u32) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0085_3130, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_form_list_paths() {
    Diff::new(entry!(0x0058_ffd0, actor_forms::update_form_list(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(2)),
                    Answer(0x0050_0940, &[Sample(2), Sample(4)]),
                    Answer(0x0063_f7b0, &[Sample(3), Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_base_paths() {
    Diff::new(entry!(0x0059_01c0, actor_forms::invoke_base(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0045_34f0, &[Sample(2)]),
                    Answer(0x0042_ce30, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                    Answer(0x0058_ffd0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0045_34f0, &[Sample(2)]),
                    Answer(0x0042_ce30, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_texture_set_save_paths() {
    Diff::new(entry!(0x0059_2810, actor_forms::bgs_texture_set_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x86),
                    Set32(Global(0x0118_c574), Sample(2)),
                    Set32(Global(0x0118_c578), Sample(4)),
                    Set32(Global(0x0118_c57c), Sample(6)),
                    Set32(Global(0x0118_c580), Sample(8)),
                    Set32(Global(0x0118_c584), Sample(10)),
                    Set32(Global(0x0118_c588), Sample(12)),
                    Set32(Member(0, 0x80), Bits(1)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(3),
                            Sample(5),
                            Sample(7),
                            Sample(9),
                            Sample(11),
                            Sample(13),
                        ],
                    ),
                    Answer(0x0059_3320, &[Sample(15)]),
                    Answer(0x0048_5950, &[Sample(17)]),
                    Answer(0x0048_5680, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x86),
                    Set32(Global(0x0118_c574), Sample(2)),
                    Set32(Global(0x0118_c578), Sample(4)),
                    Set32(Global(0x0118_c57c), Sample(6)),
                    Set32(Global(0x0118_c580), Sample(8)),
                    Set32(Global(0x0118_c584), Sample(10)),
                    Set32(Global(0x0118_c588), Sample(12)),
                    Set32(Member(0, 0x80), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(3),
                            Sample(5),
                            Sample(7),
                            Sample(9),
                            Sample(11),
                            Sample(13),
                        ],
                    ),
                    Answer(0x0048_5950, &[Sample(17)]),
                    Answer(0x0048_5680, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_texture_set_queue_texture_set_paths() {
    Diff::new(entry!(
        0x0059_30e0,
        actor_forms::bgs_texture_set_queue_texture_set(Ptr, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xa0),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Set32(Member(0, 0x8c), Bits(1)),
                Set32(Member(0, 0x90), Bits(1)),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0x98), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Answer(
                    0x0044_3af0,
                    &[
                        Sample(6),
                        Sample(8),
                        Sample(10),
                        Sample(12),
                        Sample(14),
                        Sample(16),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xa0),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Set32(Member(0, 0x8c), Bits(1)),
                Set32(Member(0, 0x90), Bits(1)),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0x98), Zero),
                Set32(Member(0, 0x9c), Bits(1)),
                Answer(
                    0x0044_3af0,
                    &[Sample(6), Sample(8), Sample(10), Sample(12), Sample(16)],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescaravan_query_card_value_paths() {
    Diff::new(entry!(0x0059_ae10, actor_forms::tescaravan_query_card_value(Ptr, Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Region(6, 4),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(6, 0), Zero),
                    Answer(0x006a_b360, &[At(3), At(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Region(6, 4),
                    Set32(Member(3, 0), Bits(0x2000_0001)),
                    Set32(Member(6, 0), Bits(0x3000_0000)),
                    Answer(0x006a_b360, &[At(3), At(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Region(6, 4),
                    Set32(Member(3, 0), Bits(0x1a61_0800)),
                    Set32(Member(6, 0), Bits(0x1a61_0800)),
                    Answer(0x006a_b360, &[At(3), At(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_sound_copy_from_form_paths() {
    Diff::new(entry!(
        0x005e_2d20,
        actor_forms::tes_sound_copy_from_form(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x69),
                Region(0, 0x69),
                Region(6, 0x24),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(5)]),
                Answer(0x004e_75d0, &[At(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsperk_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x005e_9620,
        actor_forms::bgsperk_update_frame_bytes(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 6),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_3710, &[Sample(5)]),
                Answer(0x0048_5990, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 6),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 6),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsperk_test_offset_paths() {
    Diff::new(entry!(0x005e_b410, actor_forms::bgsperk_test_offset(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005f_65d0, &[Zero]),
                    Answer(0x007a_7eb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_form_kind_paths() {
    Diff::new(entry!(0x005f_64f0, actor_forms::test_form_kind(u32) -> bool))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x006a_1b60, &[Sample(1)]),
                    Answer(0x005f_6570, &[Sample(2)]),
                    Answer(0x005f_65d0, &[Zero, Zero]),
                    Answer(0x005a_e3d0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x006a_1b60, &[Sample(1)]),
                    Answer(0x005f_6570, &[Sample(2)]),
                    Answer(0x005f_65d0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x006a_1b60, &[Sample(1)]),
                    Answer(0x005f_6570, &[Sample(2)]),
                    Answer(0x005f_65d0, &[Zero, Bits(1)]),
                    Answer(0x005a_e3d0, &[Sample(4)]),
                    Answer(0x0090_5330, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_class_save_paths() {
    Diff::new(entry!(0x005f_6810, actor_forms::tes_class_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x005f_68d0, &[Sample(6)]),
                    Answer(0x0048_5990, &[Sample(7)]),
                    Answer(0x0048_0100, &[Sample(10)]),
                    Answer(0x0048_56f0, &[Sample(11)]),
                    Answer(0x0048_5680, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5990, &[Sample(7)]),
                    Answer(0x0048_0100, &[Sample(10)]),
                    Answer(0x0048_56f0, &[Sample(11)]),
                    Answer(0x0048_5680, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5990, &[Sample(7)]),
                    Answer(0x005f_68d0, &[Sample(9)]),
                    Answer(0x0048_0100, &[Sample(10)]),
                    Answer(0x0048_56f0, &[Sample(11)]),
                    Answer(0x0048_5680, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_base_2_paths() {
    Diff::new(entry!(0x005f_7150, actor_forms::invoke_base_2(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4d60, &[Sample(2)]),
                    Answer(0x0042_8110, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                    Answer(0x0086_5e50, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4d60, &[Sample(2)]),
                    Answer(0x0042_8110, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_buffer_local_paths() {
    Diff::new(entry!(
        0x005f_71c0,
        actor_forms::invoke_buffer_local(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4da0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_4980, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4da0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_invoke_base_save_game_paths() {
    Diff::new(entry!(
        0x005f_b1e0,
        actor_forms::tescreature_invoke_base_save_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x200)]),
                Answer(0x005f_18c0, &[Sample(2)]),
                Answer(0x0048_4ce0, &[Sample(3), Sample(4), Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005f_18c0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_invoke_base_load_game_paths() {
    Diff::new(entry!(
        0x005f_b270,
        actor_forms::tescreature_invoke_base_load_game(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x200), Sample(2)]),
                Answer(0x005f_1b30, &[Sample(3)]),
                Answer(0x0048_4d00, &[Sample(4), Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x005f_1b30, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_invoke_buffer_flags_paths() {
    Diff::new(entry!(
        0x005f_b330,
        actor_forms::tescreature_invoke_buffer_flags(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_1f30, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_5e50, &[Sample(5), Sample(6), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_1f30, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescreature_invoke_base_load_game_buffer_paths() {
    Diff::new(entry!(
        0x005f_b3b0,
        actor_forms::tescreature_invoke_base_load_game_buffer(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_1fd0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_4980, &[Sample(5), Sample(6), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_1fd0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_rank_list_paths() {
    Diff::new(entry!(0x005f_c860, actor_forms::invoke_rank_list(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Region(4, 4),
                    Region(9, 8),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(9, 4), Zero),
                    Set32(Member(9, 0), Zero),
                    Answer(0x005a_8080, &[At(1), At(4), Sample(7), At(9)]),
                    Answer(0x0063_f7b0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Region(4, 4),
                    Region(9, 8),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(4, 0), Bits(0x0001_0000)),
                    Set32(Member(9, 4), Zero),
                    Set32(Member(9, 0), Zero),
                    Answer(0x005a_8080, &[At(1), At(4), Sample(7), At(9)]),
                    Answer(0x005f_c8d0, &[Sample(6)]),
                    Answer(0x0063_f7b0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_faction_init_item_paths() {
    Diff::new(entry!(0x005f_cf80, actor_forms::tes_faction_init_item(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set32(Global(0x011c_3f2c), Sample(7)),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0048_bc30, &[Sample(2)]),
                    Answer(0x0048_4ab0, &[Sample(3)]),
                    Answer(0x0048_4e60, &[Sample(5)]),
                    Answer(0x0048_5d50, &[Sample(6)]),
                    Answer(0x0046_1630, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0048_bc30, &[Sample(2)]),
                    Answer(0x0048_4ab0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesfaction_update_form_paths() {
    Diff::new(entry!(
        0x005f_d800,
        actor_forms::tesfaction_update_form(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x4c),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0042_ce30, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0042_ce30, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_idle_form_compare_with_form_paths() {
    Diff::new(entry!(0x005f_e510, actor_forms::tes_idle_form_compare_with_form(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                    Answer(0x0068_0b70, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x39),
                    Region(2, 0x39),
                    Set8(Member(0, 0x38), Bits(1)),
                    Set8(Member(2, 0x38), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                    Answer(0x0068_0b70, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x3e),
                    Region(2, 0x3e),
                    Set8(Member(0, 0x38), Zero),
                    Set8(Member(2, 0x38), Zero),
                    Set8(Member(0, 0x39), Zero),
                    Set8(Member(2, 0x39), Zero),
                    Set8(Member(0, 0x3a), Bits(1)),
                    Set8(Member(2, 0x3a), Bits(1)),
                    Set16(Member(0, 0x3c), Bits(1)),
                    Set16(Member(2, 0x3c), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                    Answer(0x0068_0b70, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x3f),
                    Region(2, 0x3f),
                    Set8(Member(0, 0x38), Zero),
                    Set8(Member(2, 0x38), Zero),
                    Set8(Member(0, 0x39), Zero),
                    Set8(Member(2, 0x39), Zero),
                    Set8(Member(0, 0x3a), Bits(1)),
                    Set8(Member(2, 0x3a), Bits(1)),
                    Set16(Member(0, 0x3c), Zero),
                    Set16(Member(2, 0x3c), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                    Answer(0x0068_0b70, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_initialize_data_paths() {
    Diff::new(entry!(
        0x0060_1570,
        actor_forms::tesnpc_initialize_data(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1fc),
                Set32(Global(0x011d_e45c), Sample(6)),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(10)]),
                Answer(0x006e_5cc0, &[Sample(9)]),
                Answer(0x0060_1800, &[Sample(16)]),
                Answer(0x0065_21e0, &[Sample(17)]),
                Answer(0x0065_29a0, &[Sample(18)]),
                Answer(0x0096_11e0, &[Zero, Zero, Zero, Zero]),
                Answer(0x005f_7b50, &[Sample(58)]),
                Answer(0x006e_cd40, &[Sample(59)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1fc),
                Set32(Global(0x011d_e45c), Sample(6)),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0060_1800, &[Sample(16)]),
                Answer(0x0065_21e0, &[Sample(17)]),
                Answer(0x0065_29a0, &[Sample(18)]),
                Answer(0x0096_11e0, &[Zero, Zero, Zero, Zero]),
                Answer(0x005f_7b50, &[Sample(58)]),
                Answer(0x006e_cd40, &[Sample(59)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1fc),
                Set32(Global(0x011d_e45c), Sample(6)),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(10)]),
                Answer(0x006e_5cc0, &[Sample(9)]),
                Answer(0x0060_1800, &[Sample(16)]),
                Answer(0x0065_21e0, &[Sample(17)]),
                Answer(0x0065_29a0, &[Sample(18)]),
                Answer(0x0096_11e0, &[Bits(1), Bits(1), Bits(2), Bits(1)]),
                Answer(
                    0x0060_b3b0,
                    &[Sample(20), Sample(22), Sample(24), Sample(26)],
                ),
                Answer(0x005f_7b50, &[Sample(58)]),
                Answer(0x006e_cd40, &[Sample(59)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_face_gen_manager_get_default_base_modulation_texture_paths() {
    Diff::new(entry!(0x0060_45f0, actor_forms::bs_face_gen_manager_get_default_base_modulation_texture() -> Ptr)).family(&FORMS).family(&LEAVES).with_paths(&[&[Arguments(&[]), Region(0,0x11a0), Set32(Global(0x011d_59e8),At(0))], &[Arguments(&[]), Set32(Global(0x011d_59e8),Zero), Answer(0x0063_3c90, &[Sample(2)]), Answer(0x0045_cec0, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn tesnpc_update_operator_new_paths() {
    Diff::new(entry!(
        0x0060_aeb0,
        actor_forms::tesnpc_update_operator_new(Ptr, u32)
    ))
    .family(&FORMS)
    .goes_by_address(&[0x00a6_9dd0])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(2, 4),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0096_ae90, &[Sample(6)]),
                Answer(0x0060_af60, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(2, 4),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0060_af60, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(2, 4),
                Set32(Member(0, 0x20), At(2)),
                Set32(Member(2, 0), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x00a6_9dd0, &[Sample(5)]),
                Answer(0x0096_ae90, &[Sample(6)]),
                Answer(0x0060_af60, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_update_vector_size_paths() {
    Diff::new(entry!(
        0x0060_b410,
        actor_forms::tesnpc_update_vector_size(Ptr, u32, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(2), Sample(2)]),
                Region(4, 8),
                Answer(0x0066_2820, &[Zero, Sample(7)]),
                Answer(0x0065_f550, &[At(4)]),
                Answer(0x0060_b4d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x9000_0002), Sample(2)]),
                Answer(0x0066_2820, &[Bits(0xa000_0000), Bits(0x8000_0003)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x9000_0002), Sample(2)]),
                Region(10, 8),
                Region(14, 8),
                Answer(0x0066_2820, &[Bits(0xa000_0000), Bits(0xa000_0003)]),
                Answer(0x0065_f550, &[At(10)]),
                Answer(0x0044_a170, &[Sample(13)]),
                Answer(0x0060_b820, &[At(14)]),
                Answer(0x0044_a1a0, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_update_vector_size_2_paths() {
    Diff::new(entry!(
        0x0060_b4d0,
        actor_forms::tesnpc_update_vector_size_2(Ptr, u32, u32, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Bits(0xffff_fffd), Zero, Zero]),
                Answer(0x0060_b860, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xffff_fff9), Bits(1), At(4)]),
                Region(0, 0x14),
                Region(4, 4),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Bits(0x0100_0000)]),
                Answer(0x0066_2820, &[Bits(0x3fff_ffff), Bits(0x85)]),
                Answer(0x0044_a2c0, &[Bits(0x4000_0000)]),
                Answer(0x0060_bb40, &[Sample(27)]),
                Answer(0x0060_bba0, &[Sample(28)]),
                Answer(0x0060_bb70, &[Sample(29)]),
            ],
            &[
                Arguments(&[
                    Bits(0x3430_0000),
                    Sample(1),
                    Bits(0x7fff_fff9),
                    Bits(0x8000_0001),
                    Bits(0x3434_0000),
                ]),
                Answer(0x0060_b860, &[Bits(0x0100_0000)]),
                Answer(0x0066_2820, &[Bits(0x3fff_ffff)]),
                Answer(0x0044_a2c0, &[Bits(0x4000_0000)]),
                Answer(0x0065_f640, &[Sample(8)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x7fff_fff9),
                    Bits(0x8000_0000),
                    Bits(0x3434_0000),
                ]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Bits(0x0100_0001)]),
                Answer(
                    0x0066_2820,
                    &[Bits(0x3fff_ffff), Bits(0x85), Bits(0x8000_0000), Zero],
                ),
                Answer(0x0044_a2c0, &[Bits(0xc000_0000), Bits(0x0101_0001)]),
                Answer(0x0044_abd0, &[Zero]),
                Answer(0x0060_bb40, &[Sample(15), Sample(18)]),
                Answer(0x0060_b8a0, &[Sample(16)]),
                Answer(0x0065_f2b0, &[Sample(20)]),
                Answer(0x0064_df10, &[Sample(22)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x7fff_fff9),
                    Bits(0x8000_0000),
                    Bits(0x3434_0000),
                ]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Zero]),
                Answer(
                    0x0066_2820,
                    &[Bits(0x3fff_ffff), Zero, Bits(0x8000_0000), Zero],
                ),
                Answer(0x0044_a2c0, &[Bits(0xc000_0000), Bits(0x000f_fff0)]),
                Answer(0x0044_abd0, &[Zero]),
                Answer(0x0060_bb40, &[Sample(15), Sample(18)]),
                Answer(0x0060_b8a0, &[Sample(16)]),
                Answer(0x0065_f2b0, &[Sample(20)]),
                Answer(0x0064_df10, &[Sample(22)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x7fff_fff9),
                    Bits(0x8000_0000),
                    Bits(0x3434_0000),
                ]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Zero]),
                Answer(
                    0x0066_2820,
                    &[Bits(0x3fff_ffff), Zero, Zero, Sample(12), Zero],
                ),
                Answer(0x0044_a2c0, &[Bits(0xc000_0000), Bits(0x000f_fff0)]),
                Answer(0x0044_abd0, &[Zero]),
                Answer(0x0060_bb40, &[Sample(15), Sample(18)]),
                Answer(0x0060_b8a0, &[Sample(16)]),
                Answer(0x0065_f2b0, &[Sample(20)]),
                Answer(0x0064_df10, &[Sample(22)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0x7fff_fff9),
                    Bits(0x8000_0000),
                    Bits(0x3434_0000),
                ]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Zero]),
                Answer(
                    0x0066_2820,
                    &[Bits(0x3fff_ffff), Zero, Zero, Sample(12), Zero],
                ),
                Answer(0x0044_a2c0, &[Bits(0xc000_0000), Bits(0x000f_fff0)]),
                Answer(0x0044_abd0, &[Zero]),
                Answer(0x0060_bb40, &[Sample(15), Sample(18)]),
                Answer(0x0060_b8a0, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Bits(0xffff_fff9),
                    Bits(0x8000_0000),
                    At(4),
                ]),
                Region(0, 0x14),
                Region(4, 4),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0060_b860, &[Zero]),
                Answer(0x0066_2820, &[Bits(0x3fff_ffff), Bits(0x8000_0000)]),
                Answer(0x0044_a2c0, &[Bits(0xc000_0000)]),
                Answer(0x0060_bb40, &[Sample(24)]),
                Answer(0x0060_b8a0, &[Sample(25)]),
                Answer(0x0060_bb70, &[Sample(26)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_response_get_audio_filename_paths() {
    Diff::new(entry!(
        0x0061_7400,
        actor_forms::tes_response_get_audio_filename(Ptr, u32, u32, u32, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0040_6f60])
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Bits(1), Bits(1), Sample(4)])],
            &[Arguments(&[
                Sample(0),
                Bits(0x10),
                Bits(1),
                Zero,
                Sample(4),
            ])],
            &[
                Arguments(&[Sample(0), Bits(0x10), Bits(1), Bits(0x8000_0000), Sample(4)]),
                Answer(0x0061_74b0, &[Zero]),
                Answer(0x0040_37f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x10), Bits(1), At(3), Sample(4)]),
                Region(3, 0x10),
                Answer(0x0061_74b0, &[Bits(0x80)]),
                Answer(0x0061_72c0, &[Sample(7)]),
                Answer(0x0040_6f60, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_3_paths() {
    Diff::new(entry!(0x0064_4490, actor_forms::construct_3(Ptr, u32, u32)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Zero])],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(2)]),
                    Answer(0x006e_6da0, &[Sample(3), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_3_paths() {
    Diff::new(entry!(
        0x0064_7ba0,
        actor_forms::initialize_3(Ptr, i32, i32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x4000_0000)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_4_paths() {
    Diff::new(entry!(
        0x0064_7bd0,
        actor_forms::initialize_4(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x4000_0000)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn game_play_formulas_get_required_experience_points_paths() {
    Diff::new(
        entry!(0x0064_8b50, actor_forms::game_play_formulas_get_required_experience_points(i32) -> i32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Bits(0x8000_0000)])],
            &[
                Arguments(&[Bits(2)]),
                Region(1, 4),
                Region(3, 4),
                Answer(0x0043_d4d0, &[At(1), At(3)]),
            ],
            &[
                Arguments(&[Bits(4)]),
                Region(1, 4),
                Region(3, 4),
                Answer(0x0043_d4d0, &[At(1), At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_ambush_package_data_compare_paths() {
    Diff::new(entry!(0x0067_af50, actor_forms::tes_ambush_package_data_compare(Ptr, Ptr) -> bool))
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
                    Answer(0x0067_f600, &[Zero]),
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
                    Set32(Member(0, 4), Bits(0x8000_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Bits(0x8000_0000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_use_item_package_data_save_game_paths() {
    Diff::new(entry!(
        0x0067_b000,
        actor_forms::tes_use_item_package_data_save_game(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0067_fb60])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 12),
                Set32(Member(0, 4), At(2)),
                Answer(
                    0x0086_5e50,
                    &[Sample(3), Sample(21), Sample(22), Sample(23)],
                ),
                Set32(Member(2, 0), Bits(5)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0086_5e50, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_dialogue_package_data_save_paths() {
    Diff::new(entry!(
        0x0067_b630,
        actor_forms::tes_dialogue_package_data_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(8, 0x10),
                Set32(Member(0, 8), At(8)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0067_b100, &[Sample(11)]),
                Answer(0x0048_5990, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(12)]),
                Answer(0x0067_b100, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(12)]),
                Answer(0x0067_f6c0, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_eat_package_data_compare_paths() {
    Diff::new(entry!(0x0067_bb40, actor_forms::tes_eat_package_data_compare(Ptr, Ptr) -> bool))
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
                    Answer(0x0067_f600, &[Zero]),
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
                    Set32(Member(0, 4), Bits(0x8000_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Bits(0x8000_0000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_escort_package_data_compare_paths() {
    Diff::new(entry!(0x0067_be40, actor_forms::tes_escort_package_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(0, 4), Bits(0x8000_0000)),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_escort_package_data_save_paths() {
    Diff::new(entry!(
        0x0067_bec0,
        actor_forms::tes_escort_package_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0050_3210, &[Sample(4)]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(5)]),
                Answer(0x0050_3210, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(5)]),
                Answer(0x0067_f6c0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_follow_package_data_save_game_paths() {
    Diff::new(entry!(
        0x0067_bf40,
        actor_forms::tes_follow_package_data_save_game(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0067_fb60])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 12),
                Set32(Member(0, 4), At(2)),
                Answer(
                    0x0086_5e50,
                    &[Sample(2), Sample(4), Sample(21), Sample(22), Sample(23)],
                ),
                Set32(Member(2, 0), Bits(5)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0086_5e50, &[Sample(2), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_follow_package_data_save_paths() {
    Diff::new(entry!(
        0x0067_c2b0,
        actor_forms::tes_follow_package_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0050_3210, &[Sample(4)]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(5)]),
                Answer(0x0050_3210, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(5)]),
                Answer(0x0067_f6c0, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_patrol_package_data_save_paths() {
    Diff::new(entry!(
        0x0067_c570,
        actor_forms::tes_patrol_package_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 5),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_3710, &[Sample(4)]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 5),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 5),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(5)]),
                Answer(0x0048_3710, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn package_location_save_paths() {
    Diff::new(entry!(
        0x0067_f6c0,
        actor_forms::package_location_save(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0067_8ca0, &[Sample(3), Bits(5)]),
                Answer(0x0067_f480, &[Sample(5)]),
                Answer(0x0067_f1c0, &[Sample(8)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0067_8ca0, &[Sample(3), Bits(0x8000_0005)]),
                Answer(0x0067_f1c0, &[Sample(8)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 0x10),
                Set32(Member(0, 8), At(6)),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0067_8ca0, &[Sample(3), Bits(0x8000_0005)]),
                Answer(0x0067_f1c0, &[Sample(8)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 0x10),
                Set32(Member(0, 8), At(6)),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0067_8ca0, &[Sample(3), Bits(0x8000_0005)]),
                Answer(0x0067_f1c0, &[Sample(8)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0067_eff0, &[Sample(10)]),
                Answer(0x0048_5990, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0067_8ca0, &[Sample(3), Bits(0x8000_0005)]),
                Answer(0x0067_f1c0, &[Sample(8)]),
                Answer(0x0040_1500, &[Bits(1), Bits(1)]),
                Answer(0x0067_eff0, &[Sample(10), Sample(13)]),
                Answer(0x0048_5990, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_save_load_game_load_numeric_id_paths() {
    Diff::new(
        entry!(0x0085_7aa0, actor_forms::tes_save_load_game_load_numeric_id(Ptr, Ptr, u32) -> bool),
    )
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x18),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0057_4900, &[Bits(1)]),
                Answer(0x0085_7bd0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x18),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0057_4900, &[Zero]),
                Answer(0x0085_7bd0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x18),
                Region(1, 8),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0057_4900, &[Bits(0x80)]),
                Answer(0x0086_1c00, &[Zero, Zero]),
                Answer(0x0085_7bd0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(8)]),
                Region(0, 0x18),
                Region(1, 8),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), Zero),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0057_4900, &[Bits(0x80)]),
                Answer(0x0086_1c00, &[Zero, Zero]),
                Answer(0x0085_7bd0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_get_shift_paths() {
    Diff::new(entry!(0x0085_7bf0, actor_forms::tessaveloadgame_get_shift(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x0100_0000)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0100_0000)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(0x8000_0000)),
                    Set8(Member(0, 0x4c), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1000_0000)]),
                    Region(0, 0x54),
                    Region(2, 0x11),
                    Set32(Member(0, 0x50), At(2)),
                    Set8(Member(0, 0x4c), Bits(0x18)),
                    Set8(Member(2, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1000_0000)]),
                    Region(0, 0x54),
                    Region(2, 0x11),
                    Set32(Member(0, 0x50), At(2)),
                    Set8(Member(0, 0x4c), Bits(0x18)),
                    Set8(Member(2, 0x10), Bits(0xff)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tessaveloadgame_get_shift_2_paths() {
    Diff::new(entry!(0x0085_7c70, actor_forms::tessaveloadgame_get_shift_2(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x0100_0000)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0xff00_0000)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(0x20)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xbf00_0000)]),
                    Region(0, 0x54),
                    Region(2, 2),
                    Set32(Member(0, 0x50), At(2)),
                    Set8(Member(0, 0x4c), Bits(2)),
                    Set8(Member(2, 0), Zero),
                    Set8(Member(2, 1), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0xbf00_0000)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(0x3432_0000)),
                    Set8(Member(0, 0x4c), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8a00_0000)]),
                    Region(0, 0x54),
                    Region(2, 2),
                    Set32(Member(0, 0x50), At(2)),
                    Set8(Member(0, 0x4c), Bits(2)),
                    Set8(Member(2, 0), Bits(0x8a)),
                    Set8(Member(2, 1), Bits(0x8a)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_save_load_game_check_new_reference_paths() {
    Diff::new(
        entry!(0x0085_9120, actor_forms::tes_save_load_game_check_new_reference(Ptr, Ptr, u32) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Zero, Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Set32(Global(0x011c_3f2c), Sample(4)),
                Answer(0x0046_9860, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_swap_word_paths() {
    Diff::new(entry!(0x0058_e3a0, actor_forms::invoke_swap_word(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(
                    0x0040_1080,
                    &[Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesloadscreen_call_member_swap_word_in_place_paths() {
    Diff::new(entry!(
        0x005a_6b10,
        actor_forms::tesloadscreen_call_member_swap_word_in_place(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_1080, &[Sample(1), Sample(2), Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_sound_generate_default_objects_paths() {
    Diff::new(entry!(
        0x005e_3600,
        actor_forms::tes_sound_generate_default_objects()
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[]),
            Answer(0x0040_4eb0, &[Sample(0)]),
            Answer(0x0040_4ee0, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_memset_paths() {
    Diff::new(entry!(0x005f_67c0, actor_forms::invoke_memset(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0040_3d30, &[Sample(1)]),
                Answer(0x005f_6e80, &[Sample(2), Sample(3), Sample(4), Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesclass_invoke_swap_word_paths() {
    Diff::new(entry!(
        0x005f_68d0,
        actor_forms::tesclass_invoke_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
                &[Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesclass_invoke_swap_word_2_paths() {
    Diff::new(entry!(
        0x005f_6c90,
        actor_forms::tesclass_invoke_swap_word_2(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_1080, &[Sample(1), Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_invoke_swap_word_paths() {
    Diff::new(entry!(
        0x0061_1db0,
        actor_forms::tesrace_invoke_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(
                0x0040_1080,
                &[Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesreputation_invoke_form_save_game_paths() {
    Diff::new(entry!(
        0x0061_6660,
        actor_forms::tesreputation_invoke_form_save_game(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0048_4d60, &[Sample(2)]),
            Answer(0x0086_5e50, &[Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesreputation_invoke_form_load_game_buffer_paths() {
    Diff::new(entry!(
        0x0061_66a0,
        actor_forms::tesreputation_invoke_form_load_game_buffer(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0048_4da0, &[Sample(2)]),
            Answer(0x0086_4980, &[Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesresponse_invoke_byte_swap_word_paths() {
    Diff::new(entry!(
        0x0061_6c70,
        actor_forms::tesresponse_invoke_byte_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_1080, &[Sample(1), Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_door_door_teleport_player_arrival_callback_paths() {
    Diff::new(entry!(
        0x0075_9030,
        actor_forms::tes_object_door_door_teleport_player_arrival_callback(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 0x10),
            Answer(0x005e_9100, &[At(2)]),
            Answer(0x0045_3a70, &[Sample(4)]),
            Answer(0x00ad_73b0, &[Sample(5)]),
            Answer(0x00ad_8830, &[Sample(6)]),
            Answer(0x0048_3710, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_get_offset_paths() {
    Diff::new(entry!(0x0086_1610, actor_forms::tessaveloadgame_get_offset(Ptr, u32, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x60),
                Region(3, 0x18),
                Set32(Member(0, 0x5c), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_form_list_2_paths() {
    Diff::new(entry!(
        0x0059_0010,
        actor_forms::update_form_list_2(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(2)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x24),
                Answer(0x0050_0940, &[Sample(2), Sample(4)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(5)]),
                Slot(0, 0x48, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_texture_set_get_texture_paths() {
    Diff::new(entry!(
        0x0059_2f30,
        actor_forms::bgs_texture_set_get_texture(Ptr, u32, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(4, 1),
                Set8(Member(4, 0), Zero),
                Answer(0x0063_3c90, &[Sample(3)]),
                Slot(0, 0x8c, &[At(4)]),
                Answer(0x006e_5cc0, &[Sample(9)]),
                Answer(0x0045_cec0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0063_3c90, &[Sample(3)]),
                Slot(0, 0x8c, &[Zero]),
                Answer(0x006e_5cc0, &[Sample(9)]),
                Answer(0x0045_cec0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(4, 1),
                Set8(Member(4, 0), Bits(1)),
                Answer(0x0063_3c90, &[Sample(3)]),
                Slot(0, 0x8c, &[At(4)]),
                Answer(0x0040_6d30, &[Sample(6)]),
                Answer(0x0040_6d50, &[Sample(7)]),
                Answer(0x00b5_5840, &[Sample(8)]),
                Answer(0x006e_5cc0, &[Sample(9)]),
                Answer(0x0045_cec0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_entry_point_perk_entry_init_item_paths() {
    Diff::new(entry!(
        0x005e_a330,
        actor_forms::bgs_entry_point_perk_entry_init_item(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set8(Member(0, 0xa), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0068_0a20, &[Sample(4), Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(6, 4),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), At(6)),
                Answer(0x0068_0a20, &[Sample(4), Sample(5)]),
                Slot(6, 0x18, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_entry_point_perk_entry_compare_paths() {
    Diff::new(
        entry!(0x005e_a560, actor_forms::bgs_entry_point_perk_entry_compare(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x200)]),
                Answer(0x005e_95e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 9),
                Region(2, 9),
                Set8(Member(0, 8), Bits(0x41)),
                Set8(Member(2, 8), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(1)),
                Set8(Member(2, 0xa), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Bits(1)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(1)),
                Set8(Member(2, 0xa), Bits(1)),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set32(Member(2, 0xc), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Region(10, 4),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(1)),
                Set8(Member(2, 0xa), Bits(1)),
                Set32(Member(0, 0xc), At(10)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
                Slot(10, 0xc, &[Zero]),
                Answer(0x0068_0b70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(1)),
                Set8(Member(2, 0xa), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(2, 0xc), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
                Answer(0x0068_0b70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Region(10, 4),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(1)),
                Set8(Member(2, 0xa), Bits(1)),
                Set32(Member(0, 0xc), At(10)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
                Slot(10, 0xc, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Region(10, 4),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Zero),
                Set8(Member(2, 0xa), Zero),
                Set32(Member(0, 0xc), At(10)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
                Slot(10, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 0x14),
                Region(10, 4),
                Set8(Member(0, 8), Zero),
                Set8(Member(2, 8), Zero),
                Set8(Member(0, 9), Zero),
                Set8(Member(2, 9), Zero),
                Set8(Member(0, 0xa), Bits(0x80)),
                Set8(Member(2, 0xa), Bits(0x80)),
                Set32(Member(0, 0xc), At(10)),
                Set32(Member(2, 0xc), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005e_95e0, &[Zero]),
                Slot(10, 0xc, &[Zero]),
                Answer(0x0068_0b70, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_entry_point_perk_entry_save_paths() {
    Diff::new(entry!(
        0x005e_a6b0,
        actor_forms::bgs_entry_point_perk_entry_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_3710, &[Sample(3)]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x0068_0f70, &[Bits(1), Bits(1)]),
                Answer(0x0048_58f0, &[Sample(10), Sample(13)]),
                Answer(0x0068_0910, &[Sample(11), Sample(14)]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x0068_0f70, &[Bits(1), Bits(1)]),
                Answer(0x0048_58f0, &[Sample(10), Sample(13)]),
                Answer(0x0068_0910, &[Sample(11), Sample(14)]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x0048_3710, &[Sample(6)]),
                Answer(0x0068_0f70, &[Bits(1), Bits(1)]),
                Answer(0x0048_58f0, &[Sample(10), Sample(13)]),
                Answer(0x0068_0910, &[Sample(11), Sample(14)]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set8(Member(0, 0xa), Zero),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x0068_0f70, &[Zero, Zero]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(15, 4),
                Set8(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 0xc), At(15)),
                Answer(0x005e_9620, &[Sample(1)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x0068_0f70, &[Zero, Zero]),
                Slot(15, 0x10, &[Sample(16)]),
                Answer(0x005e_9690, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_create_biped_anim_paths() {
    Diff::new(entry!(0x0060_55f0, actor_forms::tesnpc_create_biped_anim(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Answer(0x0040_4eb0, &[Sample(2)]),
                    Slot(1, 0x1e8, &[Bits(1)]),
                    Slot(0, 0x130, &[Sample(4)]),
                    Answer(0x005b_5e40, &[Sample(5)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_4eb0, &[Sample(2)]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(1, 0x1f0, &[Sample(8)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_4eb0, &[Sample(2)]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x004a_aca0, &[Sample(7)]),
                    Slot(1, 0x1f0, &[Sample(8)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn testopic_query_form_type_of_paths() {
    Diff::new(entry!(0x0061_9430, actor_forms::testopic_query_form_type_of(Ptr, u32) -> u8))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x45)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x8000_0045)]),
                    Answer(0x0048_4020, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Region(3, 0x10),
                    Answer(0x0040_1170, &[Bits(0x45)]),
                    Answer(0x00ec_43fb, &[At(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x0040_1170, &[Bits(0x46)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0061_a310, &[Bits(1)]),
                    Slot(0, 0x3c, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x46)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x46)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0061_a310, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x4000_0000), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x46)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0061_a310, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_dialogue_package_data_init_item_paths() {
    Diff::new(entry!(
        0x0067_b590,
        actor_forms::tes_dialogue_package_data_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(1, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_query_object_entry_at_paths() {
    Diff::new(
        entry!(0x0085_b170, actor_forms::tessaveloadgame_query_object_entry_at(Ptr, Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Region(7, 4),
                Region(11, 4),
                Region(15, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(7, 0), Zero),
                Set32(Member(11, 0), Zero),
                Set32(Member(15, 0), Zero),
                Slot(1, 0x1e8, &[Bits(0x0004_0000)]),
                Answer(0x0043_f220, &[At(3), At(7), At(11), At(15), Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x1e8, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Region(4, 0x10),
                Region(7, 4),
                Region(8, 0x10),
                Region(11, 4),
                Region(12, 0x10),
                Set32(Member(3, 0), At(4)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(11, 0), At(12)),
                Slot(1, 0x1e8, &[Bits(0x2000)]),
                Answer(0x0043_f220, &[At(3), At(7), At(11), Zero, Zero]),
                Answer(0x0085_7c70, &[Sample(6), Sample(10), Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_image_space_modifiable_count_form_initialize_data_component_paths() {
    Diff::new(entry!(
        0x0058_2000,
        actor_forms::tes_image_space_modifiable_count_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1c)]], false)
    .run()
    .assert_same();
}

#[test]
fn initialize_2_paths() {
    Diff::new(entry!(0x0058_9450, actor_forms::initialize_2(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Global(0x0102_6994), Sample(3)),
                Set32(Global(0x0103_20e4), Sample(5)),
                Set32(Global(0x011f_426c), Sample(7)),
                Set32(Global(0x011f_4270), Sample(9)),
                Set32(Global(0x011f_4274), Sample(11)),
                Answer(0x0040_2d00, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(0x0058_9980, actor_forms::initialize_offset_2(Ptr)))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x54)]], false)
        .run()
        .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(0x005e_d5f0, actor_forms::update_offset(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x24),
                Answer(0x0050_1c10, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(0x005e_d8c0, actor_forms::initialize_count(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1c)]], true)
        .run()
        .assert_same();
}

#[test]
fn tescreature_construct_paths() {
    Diff::new(entry!(0x005f_7a40, actor_forms::tescreature_construct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x15d),
                Set32(Global(0x0101_7718), Sample(9)),
                Answer(0x0047_dd50, &[Sample(19)]),
                Answer(0x005f_7b50, &[Sample(20)]),
                Answer(0x006e_cd40, &[Sample(21)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_set_stride_paths() {
    Diff::new(entry!(
        0x0060_7810,
        actor_forms::tesnpc_set_stride(Ptr, u32, f32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x0ccc_cccd), Sample(2)]),
            Region(0, 0x10c),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_initialize_paths() {
    Diff::new(entry!(0x0060_b820, actor_forms::tesnpc_initialize(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 8),
                Region(5, 8),
                Region(1, 8),
                Answer(0x0060_b8e0, &[At(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn save_game_file_construct_paths() {
    Diff::new(
        entry!(0x0085_fb40, actor_forms::save_game_file_construct(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x159),
            Answer(0x00b0_0260, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_initialize_file_time_low_paths() {
    Diff::new(entry!(
        0x0085_fe80,
        actor_forms::tessaveloadgame_initialize_file_time_low(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0, 0x164)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsworldlocation_initialize_count_paths() {
    Diff::new(entry!(0x0097_ede0, actor_forms::bgsworldlocation_initialize_count(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011f_426c), Sample(1)),
                Set32(Global(0x011f_4270), Sample(3)),
                Set32(Global(0x011f_4274), Sample(5)),
            ]],
            false,
        )
        .run()
        .assert_same();
}
