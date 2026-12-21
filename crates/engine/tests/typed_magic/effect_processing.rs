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
            Region(..) | Prefix(..) => {}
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

use engine_typed::draw_f;
use engine_typed::magic::{effect_processing, MAGIC};

#[test]
fn update_word_at_9_c_paths() {
    Diff::new(entry!(
        0x0040_3be0,
        effect_processing::update_word_at_9_c(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x0040_3c60, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x0040_3c60, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn effect_item_load_paths() {
    Diff::new(entry!(0x0040_4120, effect_processing::effect_item_load(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1), Zero]),
                    Answer(0x0047_26b0, &[Bits(0x4144_5443)]),
                    Answer(0x0040_9140, &[Sample(4)]),
                    Answer(0x0068_0960, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Zero]),
                    Answer(0x0047_26b0, &[Bits(0x4144_5447)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(1)),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Zero]),
                    Answer(0x0040_3c60, &[Bits(1)]),
                    Answer(0x0040_3e80, &[Bits(1)]),
                    Answer(0x0058_6150, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(1)),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Bits(0x80)]),
                    Answer(0x0058_e3a0, &[Sample(9)]),
                    Answer(0x0040_3c60, &[Bits(1)]),
                    Answer(0x0040_3e80, &[Bits(1)]),
                    Answer(0x0058_6150, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Bits(0x80)]),
                    Answer(0x0058_e3a0, &[Sample(9)]),
                    Answer(0x005b_5e40, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Bits(0x80)]),
                    Answer(0x0058_e3a0, &[Sample(9)]),
                    Answer(0x005b_5e40, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x2000_0000)),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Bits(0x80)]),
                    Answer(0x0058_e3a0, &[Sample(9)]),
                    Answer(0x0040_3c60, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x2000_0000)),
                    Answer(0x0047_26b0, &[Bits(0x5449_4645)]),
                    Answer(0x0040_3d30, &[Sample(6)]),
                    Answer(0x0047_2890, &[Sample(7)]),
                    Answer(0x0040_1680, &[Bits(0x80)]),
                    Answer(0x0058_e3a0, &[Sample(9)]),
                    Answer(0x0040_3c60, &[Bits(0x80)]),
                    Answer(0x0040_3e80, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_test_in_order_paths() {
    Diff::new(entry!(0x0040_42a0, effect_processing::effectitem_test_in_order(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Bits(1), Zero]),
                    Answer(0x0040_9140, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x0082_5c00, &[Zero, Bits(1)]),
                    Answer(0x0040_9140, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Zero, Zero]),
                    Answer(0x0040_44d0, &[Bits(1), Zero]),
                    Answer(0x0040_9140, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x10),
                    Region(0, 0x10),
                    Set32(Member(1, 0xc), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Zero, Zero]),
                    Answer(0x0040_44d0, &[Zero, Zero]),
                    Answer(0x0040_3ea0, &[Sample(12), Sample(13)]),
                    Answer(0x0040_9140, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x10),
                    Region(0, 0x10),
                    Set32(Member(1, 0xc), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Zero, Zero]),
                    Answer(0x0040_44d0, &[Zero, Zero]),
                    Answer(0x0040_3ea0, &[Sample(12), Sample(13)]),
                    Answer(0x0040_9140, &[Bits(0x4000_0000), Sample(15), Sample(16)]),
                    Answer(0x0068_0b70, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x10),
                    Region(0, 0x10),
                    Set32(Member(1, 0xc), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Zero, Zero]),
                    Answer(0x0040_44d0, &[Zero, Zero]),
                    Answer(0x0040_3ea0, &[Sample(12), Sample(13)]),
                    Answer(0x0040_9140, &[Bits(1), Sample(15), Sample(16)]),
                    Answer(0x0068_0b70, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x10),
                    Region(0, 0x10),
                    Set32(Member(1, 0xc), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0082_5c00, &[Zero, Zero]),
                    Answer(0x0040_4390, &[Zero, Zero]),
                    Answer(0x0040_4420, &[Zero, Zero]),
                    Answer(0x0040_44d0, &[Zero, Zero]),
                    Answer(0x0040_3ea0, &[Sample(12), Sample(13)]),
                    Answer(0x0040_9140, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_call_member_offset_paths() {
    Diff::new(entry!(
        0x0040_4760,
        effect_processing::effectitem_call_member_offset(Ptr, Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0068_0a70, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0068_0890, &[Sample(3)]),
                Answer(0x0068_0a70, &[Sample(4)]),
                Answer(0x0068_08b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn setting_collection_map_add_paths() {
    Diff::new(entry!(
        0x0040_4de0,
        effect_processing::setting_collection_map_add(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00c3_35a0])
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0085_3130, &[Bits(1)]),
                Answer(0x00c3_35a0, &[Sample(5)]),
                Answer(0x0040_4ee0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0040_4ee0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0040_4ee0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0047_0200, &[Sample(6)]),
                Answer(0x0040_4ee0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_list_add_paths() {
    Diff::new(entry!(0x0040_9060, effect_processing::update_list_add(u32)))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Answer(0x005a_e3d0, &[Sample(1)])],
                &[Arguments(&[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn magic_item_get_magic_item_form_id_paths() {
    Diff::new(
        entry!(0x0040_a1e0, effect_processing::magic_item_get_magic_item_form_id(Ptr) -> u32),
    )
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x10),
                Answer(0x00ec_43fb, &[At(1), Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x10),
                Answer(0x00ec_43fb, &[Zero, At(2)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero, Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_item_get_magic_item_by_numeric_id_paths() {
    Diff::new(
        entry!(0x0040_a250, effect_processing::magic_item_get_magic_item_by_numeric_id(u32) -> u32),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0048_39c0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_39c0, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_39c0, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_39c0, &[Bits(1)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_save_game_paths() {
    Diff::new(entry!(
        0x0068_2920,
        effect_processing::bs_temp_effect_save_game(Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 0x10),
                Set32(Global(0x011d_e45c), Sample(1)),
                Set32(Member(0, 0xc), At(4)),
                Answer(0x0085_79b0, &[Sample(2), Sample(3)]),
                Answer(0x0085_7a10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_e45c), Sample(1)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0085_79b0, &[Sample(2), Sample(3)]),
                Answer(0x0085_7a10, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_load_game_paths() {
    Diff::new(entry!(0x0068_2990, effect_processing::bs_temp_effect_load_game(Ptr) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Global(0x011d_e45c), Sample(1)),
                    Answer(0x0085_79e0, &[Sample(2), Sample(3)]),
                    Answer(0x0085_7aa0, &[Sample(4)]),
                    Answer(0x0048_39c0, &[Sample(5)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0054_5cb0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Global(0x011d_e45c), Sample(1)),
                    Answer(0x0085_79e0, &[Sample(2), Sample(3)]),
                    Answer(0x0085_7aa0, &[Sample(4)]),
                    Answer(0x0048_39c0, &[Sample(5)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bstempeffectdebris_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0068_3310,
        effect_processing::bstempeffectdebris_update_frame_bytes(u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[Arguments(&[Bits(1)]), Answer(0x0068_34e0, &[Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bstempeffectdebris_read_global_paths() {
    Diff::new(entry!(
        0x0068_33b0,
        effect_processing::bstempeffectdebris_read_global()
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[]), Answer(0x0069_b080, &[Bits(1)])],
            &[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011d_6a80), Bits(1)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011d_6a80), Bits(0x8000_0001)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Zero),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Set32(Global(0x011d_6a80), Bits(0x8000_0001)),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0000)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Region(7, 4),
                Set32(Global(0x011d_6a80), Bits(1)),
                Set32(Member(2, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0001)),
                Set32(Member(7, 0), Bits(0x0002_0000)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
                Answer(0x0063_17a0, &[At(7)]),
                Answer(0x0068_3460, &[Sample(9)]),
                Answer(0x007b_5300, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Region(7, 4),
                Set32(Global(0x011d_6a80), Bits(1)),
                Set32(Member(2, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0001)),
                Set32(Member(7, 0), Bits(0x0002_0000)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
                Answer(0x0063_17a0, &[At(7)]),
                Answer(0x0068_3460, &[Sample(9)]),
                Answer(0x007b_5300, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Region(7, 4),
                Region(11, 4),
                Set32(Global(0x011d_6a80), Bits(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0001)),
                Set32(Member(7, 0), Bits(0x0002_0000)),
                Set32(Member(11, 0), Bits(4)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
                Answer(0x0063_17a0, &[At(7), At(11)]),
                Answer(0x0068_3460, &[Sample(9), Sample(13)]),
                Answer(0x007b_5300, &[Bits(0x0080_0000), Bits(1)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Region(7, 4),
                Region(11, 4),
                Set32(Global(0x011d_6a80), Bits(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0001)),
                Set32(Member(7, 0), Bits(0x0002_0000)),
                Set32(Member(11, 0), Bits(4)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
                Answer(0x0063_17a0, &[At(7), At(11)]),
                Answer(0x0068_3460, &[Sample(9), Sample(13)]),
                Answer(0x007b_5300, &[Bits(0x0080_0000), Zero]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Region(4, 4),
                Region(7, 4),
                Region(11, 4),
                Set32(Global(0x011d_6a80), Bits(3)),
                Set32(Member(2, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Global(0x011d_6a7c), Bits(0x8000_0001)),
                Set32(Member(7, 0), Zero),
                Set32(Member(11, 0), Bits(4)),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x0043_d4d0, &[At(2), At(4)]),
                Answer(0x0063_17a0, &[At(7), At(11)]),
                Answer(0x007b_5300, &[Bits(0x0080_0000), Zero]),
                Answer(0x0068_3460, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_particle_update_paths() {
    Diff::new(
        entry!(0x0068_9a10, effect_processing::bs_temp_effect_particle_update(Ptr, f32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 8),
                Set32(Member(0, 0x20), At(3)),
                Set32(Member(3, 4), Zero),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0068_28a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0068_28a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 8),
                Set32(Member(0, 0x20), At(3)),
                Set32(Member(3, 4), Bits(1)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0068_28a0, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 8),
                Set32(Member(0, 0x20), At(3)),
                Set32(Member(3, 4), Bits(1)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0068_28a0, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(5)]),
                Answer(0x0046_1130, &[Sample(7)]),
                Answer(0x0062_c250, &[Sample(8)]),
                Answer(0x0044_0460, &[Sample(9)]),
                Answer(0x0043_fa80, &[Sample(10)]),
                Answer(0x0044_0490, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_particle_stop_sounds_paths() {
    Diff::new(entry!(
        0x0068_a850,
        effect_processing::bs_temp_effect_particle_stop_sounds(Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00ad_8ce0, &[Bits(1), Zero, Bits(1), Zero]),
                Answer(0x00ad_88f0, &[Sample(2), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00ad_8ce0, &[Bits(2), Zero, Zero]),
                Answer(0x00ad_88f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00ad_8ce0, &[Bits(1), Zero, Bits(1), Bits(1)]),
                Answer(0x00ad_88f0, &[Sample(2), Sample(6)]),
                Answer(0x00ad_8d10, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bstempeffectsimpledecal_construct_paths() {
    Diff::new(entry!(
        0x0068_b3e0,
        effect_processing::bstempeffectsimpledecal_construct()
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_6c40), Bits(1))],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_6c40), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_74f0, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(5)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_6c40), Zero),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x00c3_c590, &[Sample(3)]),
                Answer(0x006f_74f0, &[Sample(4)]),
                Answer(0x0040_4ee0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magichiteffect_update_remove_hit_effect_paths() {
    Diff::new(entry!(
        0x0081_b830,
        effect_processing::magichiteffect_update_remove_hit_effect(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x0090_5330, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_hit_effect_init_load_game_ov2_paths() {
    Diff::new(entry!(
        0x0081_bf20,
        effect_processing::magic_hit_effect_init_load_game_ov2(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_clone3_d_ov2_paths() {
    Diff::new(entry!(0x0081_e460, effect_processing::magic_projectile_clone3_d_ov2(u32) -> u32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 1), Set8(Member(0, 0), Zero)],
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set32(Global(0x011c_3b3c), Sample(2)),
                    Answer(0x0044_7080, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set32(Global(0x011c_3b3c), Sample(2)),
                    Answer(0x0044_7080, &[Bits(1)]),
                    Answer(0x004a_d050, &[Sample(4)]),
                    Answer(0x00a5_d2c0, &[Zero]),
                    Answer(0x004a_d270, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set32(Global(0x011c_3b3c), Sample(2)),
                    Answer(0x0044_7080, &[Bits(1)]),
                    Answer(0x004a_d050, &[Sample(4)]),
                    Answer(0x00a5_d2c0, &[Bits(1)]),
                    Answer(0x0044_0490, &[Sample(6)]),
                    Answer(0x0045_0f90, &[Sample(7)]),
                    Answer(0x0043_fa80, &[Sample(8)]),
                    Answer(0x0044_0460, &[Sample(9)]),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x00a5_a040, &[Sample(12)]),
                    Answer(0x004a_d270, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set32(Global(0x011c_3b3c), Sample(2)),
                    Answer(0x0044_7080, &[Bits(1)]),
                    Answer(0x004a_d050, &[Sample(4)]),
                    Answer(0x00a5_d2c0, &[Bits(1)]),
                    Answer(0x0044_0490, &[Sample(6)]),
                    Answer(0x0045_0f90, &[Sample(7)]),
                    Answer(0x0043_fa80, &[Sample(8)]),
                    Answer(0x0044_0460, &[Sample(9)]),
                    Answer(0x0096_11e0, &[Bits(1)]),
                    Answer(0x0050_f5a0, &[Sample(11)]),
                    Answer(0x00a5_a040, &[Sample(12)]),
                    Answer(0x004a_d270, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn magic_projectile_save_game_paths() {
    Diff::new(entry!(
        0x0081_e8c0,
        effect_processing::magic_projectile_save_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(10)),
                Answer(0x0093_2070, &[Sample(2)]),
                Answer(0x0081_8be0, &[Sample(4)]),
                Answer(0x0048_4d20, &[Sample(5), Sample(8)]),
                Answer(0x0040_a1e0, &[Sample(7)]),
                Answer(0x0048_4ce0, &[Sample(9), Sample(12)]),
                Answer(0x008d_f040, &[Bits(0x80), Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(10)),
                Answer(0x0093_2070, &[Sample(2)]),
                Answer(0x0081_8be0, &[Sample(4)]),
                Answer(0x0048_4d20, &[Sample(5), Sample(8)]),
                Answer(0x0040_a1e0, &[Sample(7)]),
                Answer(0x0048_4ce0, &[Sample(9)]),
                Answer(0x008d_f040, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(10)),
                Answer(0x0093_2070, &[Sample(2)]),
                Answer(0x0081_8be0, &[Sample(4)]),
                Answer(0x0048_4d20, &[Sample(5), Sample(8)]),
                Answer(0x0040_a1e0, &[Sample(7)]),
                Answer(0x0048_4ce0, &[Sample(9), Sample(14)]),
                Answer(0x008d_f040, &[Zero, Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magicprojectile_update_mobile_object_load_game_paths() {
    Diff::new(entry!(
        0x0081_e980,
        effect_processing::magicprojectile_update_mobile_object_load_game(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0093_20e0, &[Sample(3)]),
                Answer(0x0048_4d40, &[Sample(4), Sample(6)]),
                Answer(0x0048_4d00, &[Sample(8), Sample(11)]),
                Answer(0x008d_f040, &[Bits(0x80), Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0093_20e0, &[Sample(3)]),
                Answer(0x0048_4d40, &[Sample(4), Sample(6)]),
                Answer(0x0048_4d00, &[Sample(8)]),
                Answer(0x008d_f040, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x9c),
                Set32(Global(0x011d_e45c), Sample(9)),
                Answer(0x0093_20e0, &[Sample(3)]),
                Answer(0x0048_4d40, &[Sample(4), Sample(6)]),
                Answer(0x0048_4d00, &[Sample(8), Sample(13)]),
                Answer(0x008d_f040, &[Zero, Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_save_game_paths() {
    Diff::new(entry!(
        0x0082_1e40,
        effect_processing::magic_shader_hit_effect_save_game(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(4)),
                Answer(0x0081_bd80, &[Sample(3)]),
                Answer(0x0085_79b0, &[Sample(5)]),
                Answer(0x008d_f040, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x30),
                Set32(Global(0x011d_e45c), Sample(4)),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x0081_bd80, &[Sample(3)]),
                Answer(0x0085_79b0, &[Sample(5), Sample(7)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
                Answer(0x0085_7a10, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x30),
                Region(8, 0x10),
                Set32(Global(0x011d_e45c), Sample(4)),
                Set32(Member(0, 0x2c), At(8)),
                Answer(0x0081_bd80, &[Sample(3)]),
                Answer(0x0085_79b0, &[Sample(5), Sample(7)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
                Answer(0x0085_7a10, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magicshaderhiteffect_query_roll_paths() {
    Diff::new(entry!(0x0082_2650, effect_processing::magicshaderhiteffect_query_roll(Ptr) -> u32))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 8), Zero),
                    Answer(0x005a_00a0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(4, 4),
                    Region(6, 4),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Set32(Member(4, 0), Bits(3)),
                    Set32(Member(8, 0), Bits(0xffff_c002)),
                    Answer(0x005a_00a0, &[Bits(2)]),
                    Answer(0x006a_7ad0, &[At(4), At(6), At(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(4, 4),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(4, 0), Bits(3)),
                    Set32(Member(8, 0), Bits(0xffff_c002)),
                    Answer(0x005a_00a0, &[Bits(0x0008_0002)]),
                    Answer(0x006a_7ad0, &[At(4), At(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_string_assign_paths() {
    Diff::new(entry!(0x0040_6f90, effect_processing::query_string_assign(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_7000, &[Sample(3)]),
                Answer(0x0040_37f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bstempeffectdebris_invoke_slot_paths() {
    Diff::new(entry!(
        0x0068_3190,
        effect_processing::bstempeffectdebris_invoke_slot(Ptr, u32)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Slot(0, 0x98, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Slot(0, 0x98, &[Bits(0x2000_0000)]),
                Answer(0x0065_3270, &[Bits(1)]),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Bits(0x8000)]),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero]),
                Answer(0x0043_b480, &[Zero]),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000)]),
                Answer(0x0043_b4a0, &[Zero]),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000), Zero]),
                Answer(0x0043_b4a0, &[Bits(4), Bits(0x3432_0000)]),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Bits(0x8000_0000)]),
                Answer(0x0043_b480, &[Bits(0x1000_0000)]),
                Answer(0x0043_b4a0, &[Bits(4), Bits(0x3432_0000)]),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000), Bits(0x8000_0000)]),
                Answer(
                    0x0043_b4a0,
                    &[Bits(4), Bits(0x3420_0000), Bits(1), Bits(0x3420_0000)],
                ),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0093_1ed0, &[Sample(17)]),
                Answer(0x004a_3a20, &[Sample(18)]),
                Answer(0x00c6_a3d0, &[Sample(19)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000), Bits(0x8000_0000)]),
                Answer(
                    0x0043_b4a0,
                    &[Bits(4), Bits(0x3420_0000), Bits(1), Bits(0x3420_0000)],
                ),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 0xc), Bits(0x10)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000), Bits(0x8000_0000)]),
                Answer(
                    0x0043_b4a0,
                    &[Bits(4), Bits(0x3420_0000), Bits(1), Bits(0x3420_0000)],
                ),
                Answer(0x0045_43c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 4),
                Region(15, 4),
                Set32(Member(0, 0xc), Bits(0x10)),
                Slot(0, 0x98, &[At(2)]),
                Answer(0x0065_3270, &[Zero]),
                Slot(2, 0xc, &[Bits(1)]),
                Answer(0x004a_8b00, &[Zero, Zero]),
                Answer(0x0043_b480, &[Bits(0x1000_0000), Bits(0x8000_0000)]),
                Answer(
                    0x0043_b4a0,
                    &[
                        Bits(4),
                        Bits(0x3420_0000),
                        Bits(0x1000_0000),
                        Bits(0x3420_2000),
                    ],
                ),
                Answer(0x0045_43c0, &[At(15)]),
                Slot(15, 0xd4, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_geometry_decal_destruct_paths() {
    Diff::new(entry!(
        0x0068_8770,
        effect_processing::bs_temp_effect_geometry_decal_destruct(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 0x24), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(6), Sample(9), Sample(10)]),
                Answer(
                    0x0045_cec0,
                    &[Sample(11), Sample(12), Sample(13), Sample(14)],
                ),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x24), Zero),
                Answer(0x0066_b0d0, &[Sample(9), Sample(10)]),
                Answer(
                    0x0045_cec0,
                    &[Sample(11), Sample(12), Sample(13), Sample(14)],
                ),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(4, 4),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 0x24), Zero),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(4)]),
                Slot(4, 0xe8, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6), Sample(9), Sample(10)]),
                Answer(
                    0x0045_cec0,
                    &[Sample(11), Sample(12), Sample(13), Sample(14)],
                ),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(4, 4),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(4)]),
                Slot(4, 0xe8, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6), Sample(9), Sample(10)]),
                Answer(0x0040_1030, &[Sample(8)]),
                Answer(
                    0x0045_cec0,
                    &[Sample(11), Sample(12), Sample(13), Sample(14)],
                ),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_temp_effect_particle_detach_paths() {
    Diff::new(entry!(
        0x0068_96c0,
        effect_processing::bs_temp_effect_particle_detach(Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), At(1)),
                Slot(1, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), At(1)),
                Slot(1, 0xc, &[Bits(1)]),
                Answer(0x0057_8170, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_model_hit_effect_save_game_ov2_paths() {
    Diff::new(entry!(
        0x0081_d640,
        effect_processing::magic_model_hit_effect_save_game_ov2(Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x30),
            Region(1, 0x10),
            Set32(Member(0, 0x1c), At(1)),
            Set32(Global(0x011d_e45c), Sample(3)),
            Answer(0x0085_7a10, &[Sample(4)]),
            Answer(0x0044_a670, &[Sample(6)]),
            Answer(0x0085_79b0, &[Sample(7), Sample(8)]),
            Slot(0, 0xd4, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_save_game_ov2_paths() {
    Diff::new(entry!(
        0x0082_20c0,
        effect_processing::magic_shader_hit_effect_save_game_ov2(Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x34),
            Region(1, 0x10),
            Region(5, 0x10),
            Set32(Member(0, 0x1c), At(1)),
            Set32(Global(0x011d_e45c), Sample(3)),
            Set32(Member(0, 0x30), At(5)),
            Answer(0x0085_7a10, &[Sample(4), Sample(7)]),
            Slot(0, 0xd4, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn night_eye_effect_copy_paths() {
    Diff::new(entry!(0x0082_5760, effect_processing::night_eye_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_5710, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn open_effect_copy_paths() {
    Diff::new(entry!(0x0082_60e0, effect_processing::open_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_60b0, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn paralysis_effect_copy_paths() {
    Diff::new(entry!(0x0082_6310, effect_processing::paralysis_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_62e0, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn value_and_conditions_effect_copy_paths() {
    Diff::new(entry!(0x0082_b7f0, effect_processing::value_and_conditions_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_b7b0, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn value_modifier_effect_copy_paths() {
    Diff::new(entry!(0x0082_bb30, effect_processing::value_modifier_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_ba60, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn value_modifier_effect_show_attribute_reduction_message_paths() {
    Diff::new(entry!(
        0x0082_be10,
        effect_processing::value_modifier_effect_show_attribute_reduction_message(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 8), At(9)),
                Set32(Global(0x0101_62c0), Sample(22)),
                Answer(0x0059_bb30, &[Zero]),
                Answer(0x0040_3ea0, &[Sample(4), Sample(6), Sample(18)]),
                Answer(0x005d_1260, &[Zero]),
                Answer(0x0047_f060, &[Bits(1)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Zero]),
                Answer(0x0082_5c00, &[Sample(11), Sample(13)]),
                Answer(0x0040_3e60, &[Bits(1), Bits(1)]),
                Answer(0x0040_3df0, &[Sample(16), Sample(20)]),
                Answer(0x0066_e950, &[Sample(19)]),
                Answer(0x00ec_623a, &[Sample(21)]),
                Answer(0x0070_52f0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 8), At(9)),
                Set32(Global(0x0101_62c0), Sample(22)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4), Sample(6), Sample(18)]),
                Answer(0x005d_1260, &[Zero]),
                Answer(0x0047_f060, &[Bits(1)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Zero]),
                Answer(0x0082_5c00, &[Sample(11), Sample(13)]),
                Answer(0x0040_3e60, &[Bits(1), Bits(1)]),
                Answer(0x0040_3df0, &[Sample(16), Sample(20)]),
                Answer(0x0066_e950, &[Sample(19)]),
                Answer(0x00ec_623a, &[Sample(21)]),
                Answer(0x0070_52f0, &[Sample(23)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x0059_bb30, &[Bits(0x8000_0095)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 8), At(9)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4)]),
                Answer(0x005d_1260, &[Bits(0x10)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Bits(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4), Sample(6)]),
                Answer(0x005d_1260, &[Zero]),
                Answer(0x0047_f060, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4)]),
                Answer(0x005d_1260, &[Bits(0x80)]),
                Answer(0x0040_4710, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 8), At(9)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4)]),
                Answer(0x005d_1260, &[Bits(0x80)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Bits(0x8000_0004)]),
                Answer(0x0082_5c00, &[Sample(11)]),
                Answer(0x0040_3e60, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 8), At(9)),
                Set32(Global(0x0101_62c0), Sample(22)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4), Sample(18)]),
                Answer(0x005d_1260, &[Bits(0x80)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Bits(0x8000_0004)]),
                Answer(0x0082_5c00, &[Sample(11), Sample(13)]),
                Answer(0x0040_3e60, &[Bits(0x80), Zero]),
                Answer(0x0080_4b60, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(16), Sample(20)]),
                Answer(0x0066_e950, &[Sample(19)]),
                Answer(0x00ec_623a, &[Sample(21)]),
                Answer(0x0070_52f0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(9, 4),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 8), At(9)),
                Set32(Global(0x0101_62c0), Sample(22)),
                Answer(0x0059_bb30, &[Bits(0x95)]),
                Answer(0x0040_3ea0, &[Sample(4), Sample(18)]),
                Answer(0x005d_1260, &[Bits(0x80)]),
                Answer(0x0040_4710, &[Bits(1)]),
                Slot(9, 0x18, &[Bits(0x8000_0004)]),
                Answer(0x0082_5c00, &[Sample(11), Sample(13)]),
                Answer(0x0040_3e60, &[Bits(0x80), Zero]),
                Answer(0x0080_4b60, &[Zero]),
                Answer(0x0040_3df0, &[Sample(17), Sample(20)]),
                Answer(0x0066_e950, &[Sample(19)]),
                Answer(0x00ec_623a, &[Sample(21)]),
                Answer(0x0070_52f0, &[Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn vampirism_effect_copy_paths() {
    Diff::new(entry!(0x0082_cfb0, effect_processing::vampirism_effect_copy(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0082_cf80, &[Sample(5)]),
                    Slot(0, 0x44, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bstempeffectgeometrydecal_initialize_count_paths() {
    Diff::new(entry!(
        0x0068_8430,
        effect_processing::bstempeffectgeometrydecal_initialize_count(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x24), Region(0, 0x8c)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_skin_instance_construct_paths() {
    Diff::new(entry!(0x0068_84c0, effect_processing::ni_skin_instance_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x34),
                Answer(0x00a5_d3a0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(6), Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x0040_2d50, effect_processing::destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb0),
                Answer(0x0040_2ef0, &[Sample(12)]),
                Answer(0x0040_2c40, &[Sample(13), Sample(18)]),
                Answer(0x0047_b520, &[Sample(14)]),
                Answer(0x0047_5380, &[Sample(15)]),
                Answer(0x0048_eaf0, &[Sample(16)]),
                Answer(0x0047_a1a0, &[Sample(17)]),
                Answer(0x0048_a490, &[Sample(19)]),
                Answer(0x0040_2bc0, &[Sample(20)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_temp_effect_update_paths() {
    Diff::new(entry!(0x0068_28a0, effect_processing::bs_temp_effect_update(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], true)
        .run()
        .assert_same();
}

#[test]
fn bstempeffectgeometrydecal_construct_paths() {
    Diff::new(
        entry!(0x0068_5d40, effect_processing::bstempeffectgeometrydecal_construct(Ptr) -> Ptr),
    )
    .family(&MAGIC)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], true)
    .run()
    .assert_same();
}

#[test]
fn bstempeffectgeometrydecal_update_color_component_paths() {
    Diff::new(entry!(
        0x0068_5d70,
        effect_processing::bstempeffectgeometrydecal_update_color_component(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x01fc_6b30), Sample(2)]),
            Region(0, 8),
            Region(5, 0x1c),
            Region(7, 4),
            Region(10, 4),
            Region(13, 4),
            Region(15, 4),
            Set32(Member(0, 4), Bits(0x00da_587b)),
            Set32(Member(0, 0), At(5)),
            Answer(0x0045_34f0, &[Sample(3)]),
            Answer(0x0056_0d30, &[At(7), At(10), At(13), At(15)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_string_set_paths() {
    Diff::new(entry!(0x0040_37f0, effect_processing::bs_string_set(Ptr, Ptr, u32) -> bool))
        .goes_by_address(&[0x0040_39c0, 0x0040_3a00])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_3940, &[Zero]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_3a00, &[Sample(13)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0044_a670, &[Sample(3)]),
                    Answer(0x0040_3940, &[Zero]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_3a00, &[Sample(13)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2), Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0044_a670, &[Sample(3)]),
                    Answer(0x0040_3940, &[Bits(4)]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0040_1460, &[Sample(8)]),
                    Answer(0x0040_3a00, &[Sample(11)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_3940, &[Bits(4)]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_1000, &[At(7)]),
                    Answer(0x0040_3a00, &[Sample(11)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), Bits(8)),
                    Answer(0x0040_3940, &[Bits(4)]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_1000, &[At(7)]),
                    Answer(0x0040_1030, &[Sample(10)]),
                    Answer(0x0040_3a00, &[Sample(11)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x80), Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x3437_0000)),
                    Answer(0x0044_a670, &[Sample(3)]),
                    Answer(0x0040_3940, &[Bits(4)]),
                    Answer(0x0040_39a0, &[Bits(0x8000_0000)]),
                    Answer(0x0040_1460, &[Sample(14)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x80), Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x3437_0000)),
                    Answer(0x0044_a670, &[Sample(3)]),
                    Answer(0x0040_3940, &[Zero]),
                    Answer(0x0040_39a0, &[Zero]),
                    Answer(0x0040_1030, &[Sample(12)]),
                    Answer(0x0040_3a00, &[Sample(13)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(6, 4),
                    Set32(Member(0, 0), At(6)),
                    Answer(0x0040_3940, &[Bits(0x8000_0000)]),
                    Answer(0x0040_39a0, &[Bits(0x8000_0000)]),
                    Answer(0x0040_39c0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn effect_item_list_query_flags_at_a0_have_paths() {
    Diff::new(
        entry!(0x0040_a0a0, effect_processing::effect_item_list_query_flags_at_a0_have(Ptr, u32) -> f64),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_9a30, &[Bits(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_9a30, &[Zero]),
                Answer(0x0040_63e0, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magicitem_query_setting_value_paths() {
    Diff::new(
        entry!(0x0040_bef0, effect_processing::magicitem_query_setting_value(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(3)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(4)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(5)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(6)]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_c0e0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_formulas_get_magic_effect_cost_paths() {
    Diff::new(entry!(0x0064_90b0, effect_processing::magic_formulas_get_magic_effect_cost(f32, i32, i32, i32, u8) -> f64)).family(&MAGIC).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, Zero, Zero]), Region(5,4), Region(8,4), Answer(0x0040_3e20, &[At(5), At(8)]), Answer(0x0040_4010, &[Sample(7)])], &[Arguments(&[Sample(0), Sample(1), Bits(1), Zero, Zero]), Region(5,4), Region(8,4), Answer(0x0040_3e20, &[At(5), At(8)]), Answer(0x0040_4010, &[Sample(7)])], &[Arguments(&[Sample(0), Sample(1), Bits(3), Zero, Zero]), Region(5,4), Region(8,4), Answer(0x0040_3e20, &[At(5), At(8)]), Answer(0x0040_4010, &[Sample(7)])], &[Arguments(&[Sample(0), Sample(1), Zero, Bits(0x8000_0000), Zero]), Region(5,4), Region(8,4), Region(10,4), Answer(0x0040_3e20, &[At(5), At(8), At(10)]), Answer(0x0040_4010, &[Sample(7)]), Answer(0x004d_d130, &[Sample(12)])], &[Arguments(&[Sample(0), Sample(1), Zero, Bits(0x8000_0000), Bits(0x80)]), Region(5,4), Region(8,4), Region(10,4), Region(13,4), Answer(0x0040_3e20, &[At(5), At(8), At(10), At(13)]), Answer(0x0040_4010, &[Sample(7)]), Answer(0x004d_d130, &[Sample(12)])]], true).run().assert_same();
}

#[test]
fn magicformulas_get_hundred_double_paths() {
    Diff::new(
        entry!(0x0064_92a0, effect_processing::magicformulas_get_hundred_double(f32, f32) -> f64),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x7f80_c104), Zero]),
                Set32(Global(0x0101_7a40), Zero),
                Set32(Global(0x0101_7a44), Bits(0x4400_8400)),
            ],
            &[
                Arguments(&[Bits(0x4f80_0001), Sample(1)]),
                Set32(Global(0x0101_7a40), Bits(8)),
                Set32(Global(0x0101_7a44), Bits(0x4000_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magicformulas_query_setting_paths() {
    Diff::new(entry!(0x0064_9300, effect_processing::magicformulas_query_setting(i32, i32, f32, i32) -> f64))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                    Region(4, 4),
                    Region(6, 4),
                    Region(8, 4),
                    Answer(0x0040_3e20, &[At(4), At(6), At(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x8000_0001), Sample(2), Sample(3)]),
                    Region(4, 4),
                    Region(6, 4),
                    Region(8, 4),
                    Answer(0x0040_3e20, &[At(4), At(6), At(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2), Sample(3)]),
                    Region(4, 4),
                    Region(6, 4),
                    Region(8, 4),
                    Answer(0x0040_3e20, &[At(4), At(6), At(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_skin_partition_partition_vector_deleting_destructor_paths() {
    Diff::new(entry!(0x0068_5e80, effect_processing::ni_skin_partition_partition_vector_deleting_destructor(Ptr, u32) -> u32)).family(&MAGIC).with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0,4), Prefix(0,4), Answer(0x00ec_5fce, &[Sample(3)])], &[Arguments(&[Bits(0x3430_0000), Zero]), Answer(0x00a8_1bd0, &[Sample(5)])], &[Arguments(&[At(0), Bits(3)]), Region(0,4), Prefix(0,4), Answer(0x00ec_5fce, &[Sample(3)]), Answer(0x0040_1030, &[Sample(4)])], &[Arguments(&[Bits(0x3430_0000), Bits(1)]), Answer(0x00a8_1bd0, &[Sample(5)]), Answer(0x0040_1030, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn bstempeffectgeometrydecal_get_paths() {
    Diff::new(
        entry!(0x0068_8f10, effect_processing::bstempeffectgeometrydecal_get(f32, i32) -> f32),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(2)])],
            &[Arguments(&[Sample(0), Bits(0xffff_fffd)])],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_model_hit_effect_magic_model_hit_effect_ov2_paths() {
    Diff::new(entry!(0x0081_c720, effect_processing::magic_model_hit_effect_magic_model_hit_effect_ov2(Ptr, u32, u32, f32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Bits(0x0007_2028)]), Region(0,0x30), Set32(Global(0x0101_2060),Bits(0x0800_0106)), Set32(Global(0x0101_2064),Bits(0x400b_0800)), Set32(Global(0x0101_6970),Sample(16)), Answer(0x0081_b700, &[Sample(4)]), Answer(0x0063_3c90, &[Sample(6), Sample(7)]), Answer(0x0044_dee0, &[Sample(8)]), Answer(0x0066_b0d0, &[Sample(9), Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2), Bits(0xffc0_2029)]), Region(0,0x30), Set32(Global(0x0101_2060),Bits(0x9140_8048)), Set32(Global(0x0101_2064),Bits(1)), Answer(0x0081_b700, &[Sample(4)]), Answer(0x0063_3c90, &[Sample(6), Sample(7)]), Answer(0x0044_dee0, &[Sample(8)]), Answer(0x0066_b0d0, &[Sample(9), Sample(10)])]], true).run().assert_same();
}

#[test]
fn value_and_conditions_effect_modify_actor_value_paths() {
    Diff::new(entry!(
        0x0082_b970,
        effect_processing::value_and_conditions_effect_modify_actor_value(Ptr, u32, f32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x50),
                Region(5, 4),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0040_3e20, &[At(5)]),
                Answer(0x0082_ca50, &[Sample(7), Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x50),
                Region(10, 4),
                Set32(Member(0, 0x4c), Bits(u32::MAX)),
                Answer(
                    0x0082_ca50,
                    &[
                        Sample(9),
                        Sample(12),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
                        Sample(17),
                        Sample(18),
                    ],
                ),
                Answer(0x0040_3e20, &[At(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn effectitem_query_paths() {
    Diff::new(entry!(0x0040_4090, effect_processing::effectitem_query(f32) -> f64))
        .family(&MAGIC)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_62c0, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn float_floor_paths() {
    Diff::new(entry!(0x0040_4040, draw_f::helpers::float_floor(f32) -> f32))
        .family(&MAGIC)
        .family(&draw_f::DRAW_F)
        .with_paths(
            &[
                // Truncated to zero: only the NaNs fall below the double zero.
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_62c0, &[Zero]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                ],
                // Truncated to two: the finite values fall below it too.
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_62c0, &[Bits(2)]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_62c0, &[Sample(1)]),
                    Set32(Global(0x0101_2060), Sample(2)),
                    Set32(Global(0x0101_2064), Sample(3)),
                    Set32(Global(0x0101_2070), Sample(4)),
                    Set32(Global(0x0101_2074), Sample(5)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn magic_formulas_adjust_magic_spell_cost_paths() {
    Diff::new(
        entry!(0x0064_9180, effect_processing::magic_formulas_adjust_magic_spell_cost(f32, i32, u32) -> f64),
    )
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(6, 4),
            Region(5, 4),
            Set32(Global(0x0101_7a40), Sample(3)),
            Set32(Global(0x0101_7a44), Sample(4)),
            Answer(0x0040_3e20, &[At(5), At(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magicformulas_query_duration_term_paths() {
    Diff::new(
        entry!(0x0064_94b0, effect_processing::magicformulas_query_duration_term(f32, f32) -> f64),
    )
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004d_d130, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_save_game_ov3_paths() {
    Diff::new(entry!(
        0x0082_2250,
        effect_processing::magic_shader_hit_effect_save_game_ov3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x34),
            Answer(0x0081_be80, &[Sample(2)]),
            Answer(
                0x0086_5e50,
                &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
            ),
            Answer(0x0086_5df0, &[Sample(9), Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn reanimate_effect_save_game_paths() {
    Diff::new(entry!(
        0x0082_74a0,
        effect_processing::reanimate_effect_save_game(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_e45c), Sample(3)),
            Answer(0x0080_50d0, &[Sample(2)]),
            Answer(0x0085_79b0, &[Sample(4), Sample(5), Sample(6), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn reanimate_effect_load_game_paths() {
    Diff::new(entry!(
        0x0082_7510,
        effect_processing::reanimate_effect_load_game(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_e45c), Sample(3)),
            Answer(0x0080_5330, &[Sample(2)]),
            Answer(0x0085_79e0, &[Sample(4), Sample(5), Sample(6), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_item_update_set_word_at_34_paths() {
    Diff::new(entry!(
        0x0040_e470,
        effect_processing::magic_item_update_set_word_at_34(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x41),
                Region(0, 0x29),
                Answer(0x00ec_43fb, &[At(2)]),
                SlotAt(Member(2, 0x18), 128, 0x18, &[Sample(3)]),
                Answer(0x008d_7dc0, &[Sample(4)]),
                Answer(0x009e_32d0, &[Sample(5)]),
                Answer(0x0040_e500, &[Sample(6)]),
                Answer(0x0063_9b40, &[Sample(7)]),
                Answer(0x0040_9480, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn spell_item_get_cost_paths() {
    Diff::new(entry!(0x0040_e520, effect_processing::spell_item_get_cost(Ptr, u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Prefix(0, 0xc),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(2)]),
                    Answer(0x0040_e210, &[Zero]),
                    Answer(0x0040_63e0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Prefix(0, 0xc),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Zero, Zero]),
                    Answer(0x0040_e210, &[Zero]),
                    Answer(0x0040_63e0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Prefix(0, 0xc),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Zero, Zero]),
                    Answer(0x0040_e210, &[Bits(1)]),
                    Answer(0x009e_32d0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Prefix(0, 0xc),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Zero, Zero]),
                    Answer(0x0040_e210, &[Bits(1)]),
                    Answer(0x009e_32d0, &[Sample(5)]),
                    Answer(0x0066_ef20, &[Sample(6), Sample(8)]),
                    Answer(0x0040_65e0, &[Sample(7)]),
                    Answer(0x0064_9180, &[Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_2_paths() {
    Diff::new(entry!(0x0068_2740, effect_processing::destruct_2(u32)))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Set32(Before(0, 4), Bits(1)),
                    Slot(0, 0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Set32(Before(0, 4), Zero),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_temp_effect_geometry_decal_update_paths() {
    Diff::new(entry!(0x0068_88a0, effect_processing::bs_temp_effect_geometry_decal_update(Ptr, f32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x29),
                    Set8(Member(0, 0x28), Bits(4)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x29),
                    Region(5, 0xc0),
                    Set8(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x10), Bits(0xff82_800d)),
                    Set32(Member(0, 8), Bits(0xff94_0001)),
                    Answer(0x0068_28a0, &[Sample(3)]),
                    Slot(0, 0x98, &[Sample(4)]),
                    Answer(0x00a5_9d30, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x38),
                    Region(5, 0xc0),
                    Region(9, 4),
                    Set8(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x10), Bits(0x000a_8026)),
                    Set32(Member(0, 8), Bits(0x8014_0080)),
                    Set32(Member(0, 0x34), At(9)),
                    Answer(0x0068_28a0, &[Sample(3)]),
                    Slot(0, 0x98, &[Sample(4)]),
                    Answer(0x00a5_9d30, &[At(5)]),
                    Slot(9, 0xe8, &[Sample(11)]),
                    Answer(0x0096_11e0, &[Bits(1), Bits(1)]),
                    Answer(0x004e_e4f0, &[Sample(14)]),
                    Answer(0x0045_3470, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x38),
                    Region(5, 0xc0),
                    Set8(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x10), Bits(0x000a_8026)),
                    Set32(Member(0, 8), Bits(0x8014_0080)),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x0068_28a0, &[Sample(3)]),
                    Slot(0, 0x98, &[Sample(4)]),
                    Answer(0x00a5_9d30, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x38),
                    Region(5, 0xc0),
                    Region(9, 4),
                    Set8(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x10), Bits(0x000a_8026)),
                    Set32(Member(0, 8), Bits(0x8014_0080)),
                    Set32(Member(0, 0x34), At(9)),
                    Answer(0x0068_28a0, &[Sample(3)]),
                    Slot(0, 0x98, &[Sample(4)]),
                    Answer(0x00a5_9d30, &[At(5)]),
                    Slot(9, 0xe8, &[Sample(11)]),
                    Answer(0x0096_11e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x38),
                    Region(5, 0xc0),
                    Region(9, 4),
                    Region(16, 4),
                    Set8(Member(0, 0x28), Zero),
                    Set32(Member(0, 0x10), Bits(0x000a_8026)),
                    Set32(Member(0, 8), Bits(0x8014_0080)),
                    Set32(Member(0, 0x34), At(9)),
                    Set32(Global(0x011c_57f0), Sample(18)),
                    Answer(0x0068_28a0, &[Sample(3)]),
                    Slot(0, 0x98, &[Sample(4)]),
                    Answer(0x00a5_9d30, &[At(5)]),
                    Slot(9, 0xe8, &[Sample(11)]),
                    Answer(0x0096_11e0, &[Bits(0x4000_0000), Bits(1), At(16)]),
                    Answer(0x004e_e4f0, &[Sample(14)]),
                    Answer(0x0045_3470, &[Zero]),
                    Slot(16, 0xe8, &[Sample(17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn open_effect_check_target_paths() {
    Diff::new(entry!(0x0080_f580, effect_processing::open_effect_check_target(Ptr, u32) -> u8))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x10),
                    Answer(0x00ec_43fb, &[At(2)]),
                    SlotAt(Member(2, 0xc), 128, 4, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x10),
                    Region(4, 0x24),
                    Region(7, 0x24),
                    Answer(0x00ec_43fb, &[At(2), Zero, Sample(9)]),
                    SlotAt(Member(2, 0xc), 128, 4, &[Bits(0x8000_0000), At(4), At(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x10),
                    Region(4, 0x24),
                    Region(7, 0x24),
                    Answer(0x00ec_43fb, &[At(2), Bits(1), Sample(9)]),
                    SlotAt(Member(2, 0xc), 128, 4, &[Bits(0x8000_0000), At(4), At(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn magic_model_hit_effect_constructor_paths() {
    Diff::new(
        entry!(0x0081_c630, effect_processing::magic_model_hit_effect_constructor(Ptr, u32, u32) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0x30),
            Region(2, 0xc),
            Region(13, 0x1c),
            Answer(0x0081_b700, &[Sample(3)]),
            Answer(0x0063_3c90, &[Sample(5), Sample(6)]),
            Answer(0x0044_dee0, &[Sample(7)]),
            Answer(0x0066_b0d0, &[Sample(8), Sample(9)]),
            Answer(0x0040_a300, &[At(13)]),
            SlotAt(Member(13, 0x18), 128, 0x14, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_model_hit_effect_load_game_ov2_paths() {
    Diff::new(
        entry!(0x0081_d6c0, effect_processing::magic_model_hit_effect_load_game_ov2(Ptr) -> u8),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x29),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0085_79e0, &[Sample(9), Sample(12)]),
                Answer(0x0040_1000, &[Sample(10)]),
                Answer(0x0040_3d30, &[Sample(11)]),
                Slot(0, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x29),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0085_79e0, &[Sample(9), Sample(12)]),
                Answer(0x0040_1000, &[Sample(10)]),
                Answer(0x0040_3d30, &[Sample(11)]),
                Slot(0, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x29),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0045_0ff0, &[Zero]),
                Answer(0x0085_79e0, &[Sample(9), Sample(12)]),
                Answer(0x0040_1000, &[Sample(10)]),
                Answer(0x0040_3d30, &[Sample(11)]),
                Slot(0, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x29),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0045_0ff0, &[Bits(1)]),
                Answer(0x0085_79e0, &[Sample(9), Sample(12)]),
                Answer(0x0040_1000, &[Sample(10)]),
                Answer(0x0040_3d30, &[Sample(11)]),
                Slot(0, 0xd8, &[Sample(14)]),
                Slot(0, 0xdc, &[Sample(15)]),
                Slot(0, 0xe0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_destructor_paths() {
    Diff::new(entry!(
        0x0081_de70,
        effect_processing::magic_projectile_destructor(Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Region(3, 0x2c),
                Set32(Member(0, 0x68), At(3)),
                Set32(Member(0, 0xa0), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0096_d470, &[Sample(5)]),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0092_ed60, &[Sample(13)]),
                Answer(0x0092_ec40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0xa0), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0092_ed60, &[Sample(13)]),
                Answer(0x0092_ec40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0xa0), Zero),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0092_ed60, &[Sample(13)]),
                Answer(0x0092_ec40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Region(6, 0x1c),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0xa0), At(6)),
                Set32(Global(0x011c_3b3c), Sample(9)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0048_cee0, &[Bits(0x1000_0000)]),
                SlotAt(Member(6, 0x18), 128, 0x14, &[Sample(8)]),
                Answer(0x0044_5300, &[Sample(10)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0092_ed60, &[Sample(13)]),
                Answer(0x0092_ec40, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Set32(Member(0, 0x68), Zero),
                Set32(Member(0, 0xa0), Bits(0x3436_0000)),
                Set32(Global(0x011c_3f2c), Sample(11)),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0092_ec40, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_projectile_clone3_d_paths() {
    Diff::new(entry!(0x0081_e440, effect_processing::magic_projectile_clone3_d(u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                SlotAt(Member(0, 0x18), 128, 0x14, &[Sample(1)]),
                Answer(0x0081_e460, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn magicprojectile_invoke_fixed_string_construct_paths() {
    Diff::new(entry!(
        0x0081_e730,
        effect_processing::magicprojectile_invoke_fixed_string_construct(Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x1d0, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 4),
                Slot(0, 0x1d0, &[Bits(0x8000_0000), At(2)]),
                Answer(0x0043_8170, &[Sample(3)]),
                Slot(2, 0x9c, &[Zero]),
                Answer(0x0043_81b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 4),
                Slot(0, 0x1d0, &[Bits(0x8000_0000), At(2)]),
                Answer(0x0043_8170, &[Sample(3)]),
                Slot(2, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(5)]),
                Answer(0x0096_11e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 4),
                Region(7, 4),
                Slot(0, 0x1d0, &[Bits(0x8000_0000), At(2)]),
                Answer(0x0043_8170, &[Sample(3)]),
                Slot(2, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(5)]),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(7)]),
                Slot(7, 0xe8, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_clear_target_paths() {
    Diff::new(entry!(
        0x0082_1bd0,
        effect_processing::magic_shader_hit_effect_clear_target(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x1c), Bits(0x1000_0000)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 0x10),
                Set32(Member(0, 0x1c), Bits(0x0200_0000)),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 0x10),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(2, 0xc), Bits(0x0008_52fe)),
                Set32(Member(0, 0x68), Zero),
                Slot(1, 0x1d0, &[Sample(4)]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_8570, &[Sample(6)]),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 0x10),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(2, 0xc), Bits(0x0008_52fe)),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x0110_0000)),
                Slot(1, 0x1d0, &[Sample(4), Zero]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_8570, &[Sample(6)]),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 0x10),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(2, 0xc), Bits(0x0008_52fe)),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Slot(1, 0x1d0, &[Sample(4)]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_8570, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Bits(1), Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(10), Sample(12)]),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 0x10),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(2, 0xc), Bits(0x0008_52fe)),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Slot(1, 0x1d0, &[Sample(4)]),
                Answer(0x0045_3a70, &[Sample(5)]),
                Answer(0x00ad_8570, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Zero, Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(12)]),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3421_0000)),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(14)]),
                Answer(0x0052_aa80, &[Zero, Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Region(17, 4),
                Region(21, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3421_0000)),
                Set32(Member(0, 0x40), Bits(2)),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(14)]),
                Answer(0x0052_aa80, &[Bits(0x80), Zero]),
                Answer(0x006a_7ad0, &[At(17), At(21)]),
                Answer(0x0050_7810, &[Sample(20), Sample(23)]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3421_0000)),
                Set32(Member(0, 0x40), Zero),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(14)]),
                Answer(0x0052_aa80, &[Bits(0x80), Zero]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x68), Bits(0x0200_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x3421_0000)),
                Set32(Member(0, 0x40), Zero),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0050_7c90, &[Sample(14)]),
                Answer(0x0052_aa80, &[Bits(0x80), Bits(0x80)]),
                Answer(0x006c_6200, &[Sample(24)]),
                Answer(0x00a5_9d00, &[Sample(26)]),
                Answer(0x0066_b0d0, &[Sample(27), Sample(28)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn magic_shader_hit_effect_load_game_ov2_paths() {
    Diff::new(
        entry!(0x0082_2130, effect_processing::magic_shader_hit_effect_load_game_ov2(Ptr) -> u8),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x008d_6f30, &[Zero]),
                Slot(0, 0xd8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
                Slot(0, 0xd8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0045_0ff0, &[Zero]),
                Slot(0, 0xd8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0045_0ff0, &[Bits(1)]),
                Slot(0, 0xd8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1)]),
                Slot(0, 0xd8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(1)),
                Answer(0x0085_7aa0, &[Sample(2), Sample(9)]),
                Answer(0x0048_39c0, &[Sample(3), Sample(10)]),
                Answer(0x00ec_43fb, &[Bits(1), Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(7)]),
                Answer(0x0045_0ff0, &[Bits(1)]),
                Slot(0, 0xd8, &[Sample(12)]),
                Slot(0, 0xdc, &[Sample(13)]),
                Slot(0, 0xe0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn night_eye_effect_apply_visual_effect_paths() {
    Diff::new(entry!(
        0x0082_5990,
        effect_processing::night_eye_effect_apply_visual_effect()
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(2, 0xa8),
                Region(4, 4),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011f_947c), Sample(6)),
                Answer(0x004e_3270, &[Sample(0)]),
                Answer(0x004e_bbc0, &[At(1)]),
                SlotAt(Member(2, 0xa4), 128, 8, &[Bits(1)]),
                Answer(0x0040_3e20, &[At(4)]),
                Slot(1, 0x2c, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 0xa8),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011f_947c), Sample(6)),
                Answer(0x004e_3270, &[Sample(0)]),
                Answer(0x004e_bbc0, &[At(1)]),
                SlotAt(Member(2, 0xa4), 128, 8, &[Bits(0x8000_0001)]),
                Slot(1, 0x2c, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_shift_paths() {
    Diff::new(entry!(0x0040_3a70, effect_processing::get_shift(u32, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x0118_3334), Zero),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x0118_3334), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_flag_table_paths() {
    Diff::new(entry!(0x0040_3c80, effect_processing::get_flag_table(u32, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[Bits(1), Sample(1)]),
                Set32(Global(0x0118_3338), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn value_modifier_effect_check_target_paths() {
    Diff::new(entry!(0x0082_bcb0, effect_processing::value_modifier_effect_check_target(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(4)]),
                    Region(2, 4),
                    Answer(0x0082_2b40, &[At(2)]),
                    Slot(2, 0x22c, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn effect_item_get_raw_cost_paths() {
    Diff::new(entry!(0x0040_3f00, effect_processing::effect_item_get_raw_cost(Ptr) -> f32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Bits(0x8035_14d0)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3ffa_bc28)),
                    Answer(0x0040_4390, &[Sample(5)]),
                    Answer(0x0040_44d0, &[Sample(6)]),
                    Answer(0x0040_4420, &[Sample(7)]),
                    Answer(0x0082_5c00, &[Sample(8)]),
                    Answer(0x0063_9b20, &[Sample(9)]),
                    Answer(0x0064_90b0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Bits(0x0010_0002)),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0xcfd0_0002)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn effect_item_get_cost_paths() {
    Diff::new(entry!(0x0040_3f80, effect_processing::effect_item_get_cost(Ptr, Ptr) -> f32))
        .goes_by_address(&[0x0040_4090, 0x0040_4040, 0x0040_4010])
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0040_3f00, &[Sample(2)]),
                    Answer(0x0066_ef20, &[Sample(3), Sample(5)]),
                    Answer(0x0040_4650, &[Sample(4)]),
                    Answer(0x0064_9180, &[Sample(6)]),
                    Answer(0x00ec_62c0, &[Zero]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_3f00, &[Sample(2)]),
                    Answer(0x00ec_62c0, &[Zero]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_3f00, &[Sample(2)]),
                    Answer(0x00ec_62c0, &[Bits(2)]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x3ff0_0000)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_test_p_effect_setting_paths() {
    Diff::new(
        entry!(0x0040_43d0, effect_processing::effectitem_test_p_effect_setting(Ptr, i32) -> bool),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0040_3e60, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0040_3e60, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn effectitem_test_p_effect_setting_2_paths() {
    Diff::new(entry!(0x0040_4470, effect_processing::effectitem_test_p_effect_setting_2(Ptr, i32) -> bool))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0040_3e60, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set32(Global(0x0101_2054), Sample(6)),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_test_p_effect_setting_3_paths() {
    Diff::new(entry!(0x0040_4510, effect_processing::effectitem_test_p_effect_setting_3(Ptr, i32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_test_paths() {
    Diff::new(entry!(0x0040_4560, effect_processing::effectitem_test(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x1c),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0x1c),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[Arguments(&[Bits(0x3430_0000), Bits(0x8000_0002)])],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn effectitem_destruct_paths() {
    Diff::new(entry!(
        0x0040_4950,
        effect_processing::effectitem_destruct(Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set8(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set8(Member(2, 0), Bits(0x53)),
                Answer(0x0040_1030, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn effectitem_update_p_effect_setting_paths() {
    Diff::new(entry!(
        0x0040_4210,
        effect_processing::effectitem_update_p_effect_setting(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x18),
            Region(0, 0x1c),
            Set32(Global(0x0101_2054), Sample(16)),
            Answer(0x0040_4560, &[Sample(5)]),
            Answer(0x0040_4390, &[Sample(6)]),
            Answer(0x0040_43d0, &[Sample(7)]),
            Answer(0x0040_4420, &[Sample(8)]),
            Answer(0x0040_4470, &[Sample(9)]),
            Answer(0x0040_44d0, &[Sample(10)]),
            Answer(0x0040_4510, &[Sample(11)]),
            Answer(0x0040_3ea0, &[Sample(12)]),
            Answer(0x0043_7730, &[Sample(13)]),
            Answer(0x0040_9140, &[Sample(14)]),
            Answer(0x0040_4760, &[Sample(15)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}
