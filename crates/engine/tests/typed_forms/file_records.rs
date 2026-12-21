//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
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

use engine_typed::forms::{file_records, FORMS};

#[test]
fn init_item_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0040_1350,
        file_records::init_item_update_frame_bytes(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0044_1110, &[Zero]),
                Answer(0x0048_4ab0, &[Sample(8)]),
                Answer(0x0040_16a0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0044_1110, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Sample(6)]),
                Answer(0x0050_f9a0, &[Sample(7)]),
                Answer(0x0048_4ab0, &[Sample(8)]),
                Answer(0x0040_16a0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_placement_new_paths() {
    Diff::new(entry!(
        0x0043_0000,
        file_records::invoke_placement_new(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0043_00a0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_remove_id_from_data_handler_paths() {
    Diff::new(entry!(
        0x0046_96f0,
        file_records::tes_data_handler_remove_id_from_data_handler(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(2)])],
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0xff00_0000)]),
                Region(0, 0x622),
                Set8(Member(0, 0x621), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(0xff00_0000)]),
                Region(0, 0x622),
                Set8(Member(0, 0x621), Zero),
                Set32(Member(0, 0x208), Bits(0xff00_0003)),
            ],
            &[
                Arguments(&[At(0), Bits(0xff80_0000)]),
                Region(0, 0x622),
                Set8(Member(0, 0x621), Zero),
                Set32(Member(0, 0x208), Bits(0xff80_0003)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_get_next_id_paths() {
    Diff::new(entry!(0x0046_9800, file_records::tes_data_handler_get_next_id(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20c),
                    Answer(0x0040_fbf0, &[Sample(1)]),
                    Answer(0x0046_9760, &[Zero]),
                    Answer(0x0046_97a0, &[Sample(8)]),
                    Answer(0x0040_fba0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20c),
                    Answer(0x0040_fbf0, &[Sample(1)]),
                    Answer(0x0046_9760, &[Bits(1), Bits(1), Zero]),
                    Answer(0x0046_97a0, &[Sample(4), Sample(6), Sample(8)]),
                    Answer(0x0040_fba0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesfile_update_operator_new_paths() {
    Diff::new(entry!(
        0x0047_3440,
        file_records::tesfile_update_operator_new(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_1000, &[Sample(2)]),
                Answer(0x005a_e3d0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_file_close_all_open_groups_paths() {
    Diff::new(entry!(
        0x0047_3830,
        file_records::tes_file_close_all_open_groups(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0047_32d0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0047_32d0, &[Bits(0x8000_0000), Bits(1), Zero]),
                Answer(0x0045_16b0, &[Bits(1), Bits(1)]),
                Answer(0x0047_33a0, &[Sample(4), Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0047_32d0, &[Bits(0x8000_0000), Bits(1), Zero]),
                Answer(0x0045_16b0, &[Bits(1), Zero]),
                Answer(0x0047_33a0, &[Sample(4)]),
                Answer(0x0047_3490, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_file_get_thread_safe_file_paths() {
    const PARENT: u32 = 4;
    Diff::new(entry!(0x0047_39b0, file_records::tes_file_get_thread_safe_file(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, PARENT + WORD),
                    Region(1, PARENT + WORD),
                    Region(2, PARENT + WORD),
                    Set32(Member(0, PARENT), At(1)),
                    Set32(Member(1, PARENT), At(2)),
                    Set32(Member(2, PARENT), Zero),
                    Set32(Global(0x011d_ea0c), Sample(7)),
                    Answer(0x0040_fc90, &[Bits(1)]),
                    Answer(0x0044_edb0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Answer(0x0047_3c70, &[Zero]),
                    Answer(0x0040_fc90, &[Sample(9)]),
                    Answer(0x0047_3ae0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0047_3c70, &[Bits(1), Sample(2), Bits(1), Zero, Zero]),
                    Answer(0x0040_fc90, &[Sample(9)]),
                    Answer(0x0047_3ae0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_ea0c), Sample(7)),
                    Answer(0x0047_3c70, &[Zero]),
                    Answer(0x0040_fc90, &[Zero]),
                    Answer(0x0044_edb0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_ea0c), Sample(7)),
                    Answer(0x0047_3c70, &[Zero]),
                    Answer(0x0040_fc90, &[Bits(1), Sample(9)]),
                    Answer(0x0044_edb0, &[Zero]),
                    Answer(0x0047_3ae0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_form_list_paths() {
    Diff::new(entry!(0x0047_ba80, file_records::test_form_list(Ptr, u32) -> bool))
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
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0050_0940, &[Sample(3)]),
                    Answer(0x005f_65d0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_model_list_add_nif_file_paths() {
    Diff::new(entry!(
        0x0048_9fa0,
        file_records::tes_model_list_add_nif_file(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9f20, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9f20, &[Zero]),
                Answer(0x0044_a670, &[Sample(3)]),
                Answer(0x0040_1000, &[Sample(4)]),
                Answer(0x0040_6d30, &[Sample(5)]),
                Answer(0x0090_5820, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_texture_swap_save_paths() {
    Diff::new(entry!(
        0x0048_a520,
        file_records::tes_model_texture_swap_save(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0048_91d0, &[Sample(4)]),
                Answer(0x0048_a590, &[Bits(1)]),
                Answer(0x0048_5990, &[Sample(6)]),
                Answer(0x0040_1030, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0048_91d0, &[Sample(4)]),
                Answer(0x0048_a590, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_reaction_form_load_game_ov2_paths() {
    Diff::new(entry!(
        0x0048_ca90,
        file_records::tes_reaction_form_load_game_ov2(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0048_bb10, &[Sample(4)]),
                Answer(0x0086_4a60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0048_bb10, &[Sample(4)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0040_1000, &[Sample(6), Sample(11)]),
                Answer(0x0086_48e0, &[Sample(7), Sample(12)]),
                Answer(0x0086_4980, &[Sample(8), Sample(9), Sample(13), Sample(14)]),
                Answer(0x005a_e3d0, &[Sample(10), Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_spell_list_add_spell_ov3_paths() {
    Diff::new(entry!(0x0048_d290, file_records::tes_spell_list_add_spell_ov3(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Answer(0x0045_16b0, &[Bits(1)]),
                    Answer(0x0048_d170, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Answer(0x0045_16b0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Answer(0x0045_16b0, &[Zero]),
                    Answer(0x00ec_43fb, &[Bits(1), Zero]),
                    Answer(0x0048_d170, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Answer(0x0045_16b0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero, Bits(1)]),
                    Answer(0x0048_d210, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x0049_f8f0, file_records::construct(Ptr, u32, u32)))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Zero])],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(2)]),
                    Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(2)]),
                    Answer(0x006e_6da0, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_placement_new_2_paths() {
    Diff::new(entry!(
        0x0049_fb50,
        file_records::invoke_placement_new_2(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0049_f1c0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_paths() {
    Diff::new(entry!(0x004a_4500, file_records::initialize(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Region(0, 4),
                    Region(3, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(0, 0), Bits(0x3433_0000)),
                    Set32(Member(3, 0), Bits(1)),
                    Answer(0x004a_4860, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Region(0, 8),
                    Set32(Member(2, 0), Bits(0x3433_0000)),
                    Set32(Member(0, 0), Bits(0x2433_0000)),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Answer(0x0057_cc40, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Region(0, 0xc),
                    Region(3, 8),
                    Region(9, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(0, 0), Bits(0x2433_0000)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0002)),
                    Set32(Member(3, 4), At(9)),
                    Answer(0x0055_9a40, &[Sample(12), Sample(15)]),
                    Answer(0x004a_4930, &[Sample(13)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Region(0, 0xc),
                    Region(3, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(0, 0), Bits(0x2433_0000)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0002)),
                    Set32(Member(3, 4), Zero),
                    Answer(0x0055_9a40, &[Sample(12), Sample(15)]),
                    Answer(0x004a_4930, &[Sample(13)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Region(0, 0xc),
                    Region(3, 8),
                    Region(5, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(0, 0), Bits(0x2433_0000)),
                    Set32(Member(3, 0), At(5)),
                    Set32(Member(0, 4), Bits(0x3433_0002)),
                    Set32(Member(3, 4), Zero),
                    Answer(0x0055_9a40, &[Sample(12), Sample(15)]),
                    Answer(0x004a_4930, &[Sample(13)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_initialize_paths() {
    Diff::new(entry!(0x004a_4860, file_records::ni_pointer_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 0), At(2)),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0055_9a40, &[Sample(6), Sample(9)]),
                    Answer(0x004a_4930, &[Sample(7)]),
                    Answer(0x0045_cec0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 4),
                    Region(3, 8),
                    Set32(Member(0, 0), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Answer(0x0055_9a40, &[Sample(6), Sample(9)]),
                    Answer(0x004a_4930, &[Sample(7)]),
                    Answer(0x0045_cec0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgssceneinfo_construct_paths() {
    Diff::new(entry!(
        0x004a_9ab0,
        file_records::bgssceneinfo_construct(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x004a_7c80, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x004a_7c80, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_array_get_m_us_size_paths() {
    Diff::new(entry!(0x004b_07e0, file_records::ni_t_array_get_m_us_size(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set16(Member(0, 0xa), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 0x14),
                    Set16(Member(0, 0xa), Bits(5)),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe),
                    Region(2, 0x14),
                    Set16(Member(0, 0xa), Bits(5)),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0x10), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_2_paths() {
    Diff::new(entry!(0x004b_0cf0, file_records::destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004a_4460, &[Zero, Bits(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x004b_0f70, &[Sample(4)]),
                Answer(0x0045_cec0, &[Sample(5)]),
                Answer(0x004e_e8a0, &[Sample(6)]),
                Answer(0x004e_e840, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn globalfunc_query_point_count_paths() {
    Diff::new(entry!(0x004b_4910, file_records::globalfunc_query_point_count(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Answer(0x0045_6650, &[Bits(1), Zero, Sample(7)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0046_1130, &[Sample(5)]),
                    Answer(0x0049_ec60, &[Sample(6)]),
                    Answer(0x004b_4a10, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Answer(0x0045_6650, &[Bits(1), Zero, Sample(7)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0040_1050, &[Sample(4)]),
                    Answer(0x0046_1130, &[Sample(5)]),
                    Answer(0x0049_ec60, &[Sample(6)]),
                    Answer(0x004b_4a10, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_av_object_for_collidable_paths() {
    Diff::new(entry!(0x004b_5820, file_records::get_av_object_for_collidable(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x20)]),
                    Answer(0x004b_59f0, &[Bits(1)]),
                    Answer(0x004b_5a20, &[Zero]),
                    Answer(0x0043_b540, &[Sample(5)]),
                    Answer(0x008c_71b0, &[Sample(6)]),
                    Answer(0x004a_3a20, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Answer(0x004b_59f0, &[Zero]),
                    Answer(0x004b_5950, &[Sample(2)]),
                    Answer(0x004b_5ad0, &[Zero]),
                    Answer(0x004b_5a80, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Region(3, 0xc),
                    Answer(0x004b_59f0, &[Bits(0x40)]),
                    Answer(0x004b_5a20, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Set32(Global(0x011d_ea10), Sample(10)),
                    Answer(0x004b_59f0, &[Bits(0x40)]),
                    Answer(0x004b_5a20, &[Zero]),
                    Answer(0x0043_b540, &[Sample(5)]),
                    Answer(0x008c_71b0, &[Sample(6)]),
                    Answer(0x004a_3a20, &[Bits(1)]),
                    Answer(0x004b_4ec0, &[Sample(8)]),
                    Answer(0x0045_8620, &[Sample(9)]),
                    Answer(0x0045_7620, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Set32(Global(0x011d_ea10), Sample(10)),
                    Answer(0x004b_59f0, &[Bits(0x40)]),
                    Answer(0x004b_5a20, &[Zero]),
                    Answer(0x0043_b540, &[Sample(5)]),
                    Answer(0x008c_71b0, &[Sample(6)]),
                    Answer(0x004a_3a20, &[Bits(1)]),
                    Answer(0x004b_4ec0, &[Sample(8)]),
                    Answer(0x0045_8620, &[Sample(9)]),
                    Answer(0x0045_7620, &[Bits(1)]),
                    Answer(0x0096_11e0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Set32(Global(0x011d_ea10), Sample(10)),
                    Answer(0x004b_59f0, &[Bits(0x40)]),
                    Answer(0x004b_5a20, &[Zero]),
                    Answer(0x0043_b540, &[Sample(5)]),
                    Answer(0x008c_71b0, &[Sample(6)]),
                    Answer(0x004a_3a20, &[Bits(1)]),
                    Answer(0x004b_4ec0, &[Sample(8)]),
                    Answer(0x0045_8620, &[Sample(9)]),
                    Answer(0x0045_7620, &[Bits(1)]),
                    Answer(0x0096_11e0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Region(14, 0xc),
                    Set32(Member(14, 8), Zero),
                    Answer(0x004b_59f0, &[Zero]),
                    Answer(0x004b_5950, &[Sample(2)]),
                    Answer(0x004b_5ad0, &[At(14)]),
                    Answer(0x004b_5a80, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Region(14, 0xc),
                    Set32(Member(14, 8), Bits(1)),
                    Answer(0x004b_59f0, &[Zero]),
                    Answer(0x004b_5950, &[Sample(2)]),
                    Answer(0x004b_5ad0, &[At(14)]),
                ],
                &[
                    Arguments(&[Bits(0x20)]),
                    Answer(0x004b_59f0, &[Zero]),
                    Answer(0x004b_5950, &[Sample(2)]),
                    Answer(0x004b_5ad0, &[Zero]),
                    Answer(0x004b_5a80, &[Bits(0x4000_0000)]),
                    Answer(0x00c8_5c80, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tvm_setimagelist_update_item_text_paths() {
    Diff::new(entry!(
        0x004d_64c0,
        file_records::tvm_setimagelist_update_item_text(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x18),
                Answer(0x0043_8af0, &[Sample(3)]),
                Answer(0x00fd_f28c, &[Sample(6), Sample(9)]),
                Answer(0x0046_4f30, &[Sample(7)]),
                Answer(0x004d_66d0, &[Sample(11)]),
                Answer(0x00fd_f288, &[Sample(13)]),
                Answer(0x00fd_f284, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x30),
                Answer(0x0043_8af0, &[Sample(3)]),
                Answer(0x00fd_f28c, &[Sample(6), Sample(9)]),
                Answer(0x004d_66d0, &[Sample(11)]),
                Answer(0x00fd_f288, &[Sample(13)]),
                Answer(0x00fd_f284, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_paths() {
    Diff::new(entry!(0x004e_0800, file_records::initialize_globals()))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_7834), Bits(1)),
                    Set32(Global(0x011c_786c), Sample(1)),
                    Answer(0x004d_ef90, &[Sample(2)]),
                    Answer(
                        0x0066_b0d0,
                        &[Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)],
                    ),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_7834), Zero),
                    Answer(0x0066_b0d0, &[Sample(5), Sample(6), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_string_compare_paths() {
    Diff::new(entry!(0x004f_a4b0, file_records::query_string_compare(Ptr, Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Bits(0x40)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set8(Member(0, 0), Bits(0x64)),
                    Set8(Member(1, 0), Bits(0x64)),
                    Answer(0x0040_8b20, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsplaceablewater_update_form_flag_8_paths() {
    Diff::new(entry!(
        0x004f_c4b0,
        file_records::bgsplaceablewater_update_form_flag_8(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Set32(Global(0x011c_a53c), Sample(7)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4ab0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x0200_0000)]),
                Answer(0x0048_4ab0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_placeable_water_save_paths() {
    Diff::new(entry!(
        0x004f_c7b0,
        file_records::bgs_placeable_water_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_19f0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(5, 0x10),
                Set32(Member(0, 0x4c), At(5)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_19f0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(5, 0x10),
                Set32(Member(0, 0x4c), At(5)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_19f0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0046_2230, &[Sample(8)]),
                Answer(0x0048_5990, &[Sample(9)]),
                Answer(0x0048_5680, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(5, 0x10),
                Set32(Member(0, 0x4c), At(5)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0040_19f0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(4)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(9)]),
                Answer(0x0046_2230, &[Sample(11)]),
                Answer(0x0048_5680, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgstalkingactivator_update_list_add_paths() {
    Diff::new(entry!(
        0x004f_f150,
        file_records::bgstalkingactivator_update_list_add(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x004f_ede0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x004f_ede0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_save_game_buffer_invoke_change_flags_paths() {
    Diff::new(entry!(
        0x004f_f800,
        file_records::bgs_save_game_buffer_invoke_change_flags(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x94),
                Answer(0x0051_1860, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_5df0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0051_1860, &[Sample(2)]),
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
fn bgs_load_game_buffer_invoke_change_flags_paths() {
    Diff::new(entry!(
        0x004f_f850,
        file_records::bgs_load_game_buffer_invoke_change_flags(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0051_18c0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_48e0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0051_18c0, &[Sample(2)]),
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
fn update_change_flags_paths() {
    Diff::new(entry!(
        0x004f_f8a0,
        file_records::update_change_flags(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x94),
                Set32(Member(0, 0x90), Bits(1)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x94),
                Set32(Member(0, 0x90), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_has_flags_paths() {
    Diff::new(entry!(
        0x004f_f930,
        file_records::update_has_flags(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x94),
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
fn query_string_data_paths() {
    Diff::new(entry!(0x0051_03d0, file_records::query_string_data(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(u32::MAX), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Global(0x0101_73f0), Sample(12)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(u32::MAX), Bits(0x8000_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Global(0x0101_73f0), Sample(12)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7fff_ffff), Zero]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7fff_ffff), Bits(0x4000_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Set32(Global(0x0101_73f0), Sample(12)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7fff_ffff), Bits(0x0800_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x9000_0000)),
                    Answer(0x0044_a970, &[Sample(5), Sample(8)]),
                    Answer(0x0051_04d0, &[Bits(1)]),
                    Answer(0x0051_04b0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7fff_ffff), Bits(0x0800_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x9000_0000)),
                    Set32(Global(0x0101_73f0), Sample(12)),
                    Answer(0x0044_a970, &[Sample(5)]),
                    Answer(0x0051_04d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7fff_ffff), Bits(0x0800_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x9000_0000)),
                    Set32(Global(0x0101_73f0), Sample(12)),
                    Answer(0x0044_a970, &[Sample(5)]),
                    Answer(0x0051_04d0, &[Bits(0x80), Zero]),
                    Answer(0x0051_04b0, &[Bits(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_set_form_flags_paths() {
    Diff::new(entry!(
        0x0051_1370,
        file_records::invoke_set_form_flags(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Answer(0x0040_3550, &[Sample(3)]),
                Answer(0x0048_4b60, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Answer(0x0040_3550, &[Sample(3)]),
                Answer(0x0048_4b60, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_buffer_paths() {
    Diff::new(entry!(0x0051_1860, file_records::invoke_buffer(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4d60, &[Sample(2)]),
                    Answer(0x0042_8110, &[Sample(3)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                    Answer(0x0040_8da0, &[Sample(5)]),
                    Answer(0x0086_5e70, &[Sample(6)]),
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
fn bgs_load_game_buffer_invoke_buffer_paths() {
    Diff::new(entry!(
        0x0051_18c0,
        file_records::bgs_load_game_buffer_invoke_buffer(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4da0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0086_49a0, &[Sample(5)]),
                Answer(0x0048_9100, &[Sample(6)]),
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
fn tes_object_anio_init_item_paths() {
    Diff::new(entry!(
        0x0051_1a90,
        file_records::tes_object_anio_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Sample(7)]),
                Answer(0x0048_4ab0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_in_order_paths() {
    Diff::new(entry!(0x0051_4410, file_records::query_in_order(Ptr) -> u8))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004c_0bd0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004c_0bd0, &[Zero]),
                    Answer(0x0051_4450, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004c_0bd0, &[Zero]),
                    Answer(0x0051_4450, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_buffer_2_paths() {
    Diff::new(entry!(0x0051_5340, file_records::invoke_buffer_2(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4d60, &[Sample(2)]),
                    Answer(0x0048_ea40, &[Sample(3)]),
                    Answer(0x0042_8110, &[Sample(4)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                    Answer(0x0086_5e50, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4d60, &[Sample(2)]),
                    Answer(0x0048_ea40, &[Sample(3)]),
                    Answer(0x0042_8110, &[Sample(4)]),
                    Answer(0x0042_80f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_buffer_3_paths() {
    Diff::new(entry!(0x0051_53a0, file_records::invoke_buffer_3(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4da0, &[Sample(2)]),
                    Answer(0x0048_ea80, &[Sample(3)]),
                    Answer(0x0042_8110, &[Sample(4)]),
                    Answer(0x0042_80f0, &[Bits(1)]),
                    Answer(0x0086_4980, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_4da0, &[Sample(2)]),
                    Answer(0x0048_ea80, &[Sample(3)]),
                    Answer(0x0042_8110, &[Sample(4)]),
                    Answer(0x0042_80f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_member_paths() {
    Diff::new(entry!(0x0051_9500, file_records::test_member(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0051_9570, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0051_9570, &[Bits(1)]),
                    Answer(0x005f_65d0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_float_interpolator_replace_keys_paths() {
    Diff::new(entry!(
        0x0052_ce40,
        file_records::ni_float_interpolator_replace_keys(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a3_cdc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00a3_cdc0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x10), Sample(3)]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0052_cf30, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x00a3_cdc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x10), Sample(3)]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x00a3_cdc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_color_interpolator_replace_keys_paths() {
    Diff::new(entry!(
        0x0052_cff0,
        file_records::ni_color_interpolator_replace_keys(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x24),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0052_d0e0, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x00a3_d210, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x24),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x00a3_d210, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x24),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x00a3_d210, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00a3_d210, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_guard_begin_paths() {
    Diff::new(entry!(0x0044_9dc0, file_records::query_guard_begin(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0044_a670, &[Sample(3)]),
                Answer(0x0040_1000, &[Sample(4)]),
                Answer(0x0040_6d30, &[Sample(5)]),
                Answer(0x0040_4ee0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn form_endian_paths() {
    Diff::new(entry!(0x0047_0650, file_records::form_endian(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(
                    0x0040_1080,
                    &[Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)],
                ),
                Answer(0x0040_7a90, &[Sample(6), Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsdestructibleobjectform_invoke_offset_paths() {
    Diff::new(entry!(
        0x0047_8130,
        file_records::bgsdestructibleobjectform_invoke_offset(Ptr)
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
fn tes_biped_model_form_init_item_paths() {
    Diff::new(entry!(
        0x0048_0750,
        file_records::tes_biped_model_form_init_item(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0048_aa80, &[Sample(2), Sample(3), Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x004a_4810, file_records::destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004a_4840, &[Sample(1)]),
                Answer(0x004a_4990, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_invoke_ni_pointer_assign_paths() {
    Diff::new(entry!(
        0x004a_4c50,
        file_records::ni_pointer_invoke_ni_pointer_assign(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0066_b0d0, &[Sample(1), Sample(2), Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_query_world_object_get_property_paths() {
    Diff::new(
        entry!(0x004b_5a50, file_records::globalfunc_query_world_object_get_property(Ptr) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(1, 4),
            Answer(0x00c8_5ef0, &[At(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x004d_8a20, file_records::get_offset(Ptr, u16) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x3c),
                Region(2, 0x14),
                Set32(Member(0, 0x38), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn casino_data_endian_paths() {
    Diff::new(entry!(0x004f_aaa0, file_records::casino_data_endian(Ptr)))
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
fn bgs_projectile_data_endian_paths() {
    Diff::new(entry!(
        0x004f_ccf0,
        file_records::bgs_projectile_data_endian(Ptr)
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
                    Sample(14),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_offset_paths() {
    Diff::new(entry!(0x0050_a120, file_records::invoke_offset(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0040_7a90, &[Sample(1)]),
                Answer(
                    0x0040_1080,
                    &[Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectweap_query_matrix_multiply_vector_paths() {
    Diff::new(entry!(0x0052_4c40, file_records::tesobjectweap_query_matrix_multiply_vector(Ptr, Ptr, u32) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x34), Answer(0x004b_4500, &[Sample(4)]), Answer(0x0045_bb20, &[Sample(5)]), Answer(0x0043_9e90, &[Sample(6)])]], true).run().assert_same();
}

#[test]
fn transform_point_with_native_vector_helpers() {
    const POINT_BYTES: u32 = 3 * WORD;
    const SCALE: u32 = 4 * POINT_BYTES;
    Diff::new(entry!(0x0052_4c40, file_records::tesobjectweap_query_matrix_multiply_vector(Ptr, Ptr, u32) -> Ptr))
        .family(&FORMS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .family(&LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x3f80_0001, 0xbf00_0001])])
        .setup(|e, case| {
            let transform = e.mem.alloc(SCALE + WORD);
            let point = e.mem.alloc(POINT_BYTES);
            let result = e.mem.alloc(POINT_BYTES);
            for (i, value) in [1.0, 0.25, -1.0, 0.0, 1.0, 0.5, -2.0, 1.0, 0.0, 3.0, -7.0, 9.0].into_iter().enumerate() {
                e.mem.set_f32(transform + i as u32 * WORD, value);
            }
            e.mem.set_u32(transform + SCALE, case.word(0));
            e.mem.set_f32(point, 1.0);
            e.mem.set_f32(point + WORD, f32::EPSILON);
            e.mem.set_f32(point + 2 * WORD, 1.0);
            vec![transform, result, point]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_climate_save_paths() {
    Diff::new(entry!(0x0052_ae80, file_records::tes_climate_save(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0058_2380, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3), Sample(4)]),
                Answer(0x0048_91d0, &[Sample(5)]),
                Answer(0x0048_56f0, &[Sample(6)]),
                Answer(0x0048_5680, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_data_handler_add_addon_node_paths() {
    Diff::new(entry!(
        0x0046_1820,
        file_records::tes_data_handler_add_addon_node(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x0068_a830, &[Bits(0xc000_0000), Sample(14)]),
                Answer(0x0065_8930, &[Bits(0x8000_0001)]),
                Answer(0x0047_0000, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1f4),
                Region(4, 0x14),
                Set32(Member(0, 0x1f0), At(4)),
                Set32(Member(4, 0x10), Zero),
                Answer(0x0068_a830, &[Bits(0x4000_0004), Sample(14)]),
                Answer(0x0065_8930, &[Bits(0x8000_0005)]),
                Answer(0x0047_0000, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1f4),
                Region(4, 0x14),
                Set32(Member(0, 0x1f0), At(4)),
                Set32(Member(4, 0x10), Bits(0x8000_0000)),
                Answer(0x0068_a830, &[Bits(0x4000_0004), Sample(14)]),
                Answer(0x0065_8930, &[Bits(0x8000_0005)]),
                Answer(0x0047_0000, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1f4),
                Region(4, 0x14),
                Region(1, 0x10),
                Region(5, 0x10),
                Set32(Member(0, 0x1f0), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x0068_a830, &[Bits(0x4000_0004)]),
                Answer(0x0065_8930, &[Bits(0x8000_0005)]),
                Slot(1, 0x130, &[Sample(6), Sample(10)]),
                Slot(5, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(11)]),
                Answer(0x0099_38d0, &[Sample(12)]),
                Answer(0x0058_e430, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_open_close_form_get_open_state_paths() {
    Diff::new(entry!(0x0047_b250, file_records::bgs_open_close_form_get_open_state(u32) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Zero]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0065_3270, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0065_3270, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Sample(5)]),
                    Answer(0x0065_3270, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Sample(5)]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x0047_a500, &[Sample(7)]),
                    Answer(0x0047_a520, &[Zero, Sample(10)]),
                    Answer(0x0047_a510, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x0047_a500, &[Sample(7)]),
                    Answer(0x0047_a520, &[Bits(1), Zero]),
                    Answer(0x0047_a510, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Sample(5)]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x0047_a500, &[Sample(7)]),
                    Answer(0x0047_a520, &[Bits(1), Bits(1)]),
                    Answer(0x0047_a510, &[Sample(9)]),
                    Answer(0x0080_41a0, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Sample(5)]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x0047_a500, &[Sample(7)]),
                    Answer(0x0047_a520, &[Bits(1), Bits(1)]),
                    Answer(0x0047_a510, &[Sample(9)]),
                    Answer(0x0080_41a0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0047_a490, &[Bits(0x80)]),
                    Answer(0x0057_2d30, &[Bits(0x80)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Sample(5)]),
                    Answer(0x0065_3270, &[Bits(1)]),
                    Answer(0x0047_a500, &[Sample(7)]),
                    Answer(0x0047_a520, &[Bits(1), Bits(1)]),
                    Answer(0x0047_a510, &[Sample(9)]),
                    Answer(0x0080_41a0, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_repair_item_list_init_item_paths() {
    Diff::new(entry!(
        0x0047_b8e0,
        file_records::bgs_repair_item_list_init_item(Ptr, Ptr)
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
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x10),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn container_object_init_item_paths() {
    Diff::new(entry!(
        0x0048_1390,
        file_records::container_object_init_item(Ptr, Ptr)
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
                Answer(0x005b_5e40, &[Sample(7)]),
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
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), Bits(0x4000_0000)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Answer(0x0040_e7f0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_description_save_description_data_paths() {
    Diff::new(entry!(
        0x0048_2cd0,
        file_records::tes_description_save_description_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0048_2d30, &[Bits(1), Sample(3)]),
                Slot(0, 0x10, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0048_2d30, &[Zero]),
                Answer(0x0048_56f0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_image_space_modifiable_form_init_item_paths() {
    Diff::new(entry!(
        0x0048_7490,
        file_records::tes_image_space_modifiable_form_init_item(Ptr, Ptr)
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
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x10),
                Set32(Member(0, 4), Bits(0x40)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_race_form_init_item_paths() {
    Diff::new(entry!(
        0x0048_b920,
        file_records::tes_race_form_init_item(Ptr, Ptr)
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
                Set32(Member(0, 4), Bits(0x10)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Bits(0x10)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x10)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x10),
                Set32(Member(0, 4), Bits(0x10)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_talking_activator_init_item_paths() {
    Diff::new(entry!(
        0x004f_e7c0,
        file_records::bgs_talking_activator_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0051_0770, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0051_0770, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(5)]),
                Answer(0x0048_5d50, &[Sample(6)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(0x0200_0000)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0051_0770, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(5)]),
                Answer(0x0048_5d50, &[Sample(6)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(10)]),
                Answer(0x005b_5e40, &[Sample(11)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_ligh_init_item_paths() {
    Diff::new(entry!(
        0x0050_ca00,
        file_records::tes_object_ligh_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0048_4e60, &[Sample(6)]),
                Answer(0x0048_5d50, &[Sample(7)]),
                Answer(0x0048_39c0, &[Sample(8)]),
                Answer(0x00ec_43fb, &[Bits(0x0200_0000)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0048_4e60, &[Sample(6)]),
                Answer(0x0048_5d50, &[Sample(7)]),
                Answer(0x0048_39c0, &[Sample(8)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(10)]),
                Answer(0x005b_5e40, &[Sample(11)]),
                Answer(0x0048_4ab0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_av_object_test_slot_paths() {
    Diff::new(entry!(0x0051_0080, file_records::ni_av_object_test_slot(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x174, &[Sample(1)]),
                Answer(0x00a5_a040, &[Sample(2)]),
                Answer(0x0043_d410, &[Sample(3)]),
                Answer(0x00a5_9c60, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_acti_invoke_form_paths() {
    Diff::new(entry!(
        0x0051_1120,
        file_records::tes_object_acti_invoke_form(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x004f_d3a0, &[Sample(3)]),
                Answer(0x004f_ebb0, &[Sample(4)]),
                Answer(0x0040_7840, &[Sample(5)]),
                Answer(0x004f_ebd0, &[Sample(6)]),
                Answer(0x0040_7820, &[Sample(7)]),
                Answer(0x0044_2a80, &[Sample(8)]),
                Slot(2, 0x140, &[Sample(9)]),
                Answer(0x008a_c890, &[Sample(10)]),
                Answer(0x004f_d3c0, &[Sample(11)]),
                Answer(0x004f_b090, &[Sample(12)]),
                Answer(0x0051_10e0, &[Sample(13)]),
                Answer(0x0051_0ea0, &[Sample(14)]),
                Answer(0x0048_51b0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectdoor_invoke_audio_paths() {
    Diff::new(entry!(
        0x0051_8cf0,
        file_records::tesobjectdoor_invoke_audio(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0051_9290])
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(12, 4),
                Region(13, 4),
                Region(15, 0x10),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), At(13)),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(4), Sample(6), Bits(1)]),
                Answer(0x0042_5fd0, &[Bits(1), Bits(1)]),
                Answer(0x0054_af80, &[Sample(7)]),
                Answer(0x0040_7840, &[Bits(1), At(15)]),
                Answer(0x0056_8e50, &[At(10), At(12)]),
                Slot(13, 0x1d0, &[Bits(1)]),
                Answer(0x0045_3a70, &[Sample(17)]),
                Answer(0x00ad_73b0, &[Sample(18)]),
                Answer(0x00ad_8830, &[Sample(19)]),
                Answer(0x0048_3710, &[Sample(20)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set8(Member(24, 0), Zero),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(12, 4),
                Region(13, 4),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), At(13)),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Zero, Bits(1)]),
                Answer(0x0040_7840, &[Bits(1)]),
                Answer(0x0056_8e50, &[At(10), At(12)]),
                Slot(13, 0x1d0, &[Zero]),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(12, 4),
                Region(13, 4),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), At(13)),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Bits(1)]),
                Answer(0x0042_5fd0, &[Zero, Bits(1)]),
                Answer(0x0040_7840, &[Bits(1)]),
                Answer(0x0056_8e50, &[At(10), At(12)]),
                Slot(13, 0x1d0, &[Zero]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Bits(1)]),
                Answer(0x0042_5fd0, &[Zero, Bits(1)]),
                Answer(0x0040_7840, &[Zero]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Zero),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Bits(1)]),
                Answer(0x0042_5fd0, &[Zero, Bits(1)]),
                Answer(0x0040_7840, &[Bits(4)]),
                Answer(0x0056_8e50, &[At(10)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Zero),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Zero]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0040_7840, &[Bits(4)]),
                Answer(0x0056_8e50, &[At(10)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(10, 4),
                Region(12, 4),
                Region(13, 4),
                Region(15, 0x10),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), At(13)),
                Set8(Member(24, 0), Zero),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Bits(0x8000_0000)]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0040_7840, &[Bits(4), At(15)]),
                Answer(0x0056_8e50, &[At(10), At(12)]),
                Slot(13, 0x1d0, &[Bits(0x4000_0000)]),
                Answer(0x0045_3a70, &[Sample(17)]),
                Answer(0x00ad_73b0, &[Sample(18)]),
                Answer(0x00ad_8830, &[Sample(19)]),
                Answer(0x0048_3710, &[Sample(20)]),
                Answer(0x0055_7be0, &[Sample(23)]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set8(Member(24, 0), Bits(1)),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Zero]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0040_7840, &[Zero]),
                Answer(0x0040_8d60, &[At(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(24, 1),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Set8(Member(24, 0), Bits(1)),
                Set32(Global(0x011d_e134), Sample(26)),
                Answer(0x0051_9290, &[Sample(1)]),
                Answer(0x008d_6f30, &[Bits(0x10), Sample(4), Bits(0x8000_0000)]),
                Answer(0x0042_5fd0, &[Zero, Bits(0x20)]),
                Answer(0x0040_7840, &[Zero]),
                Answer(0x0040_8d60, &[At(24)]),
                Answer(0x0085_1d30, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_misc_init_item_paths() {
    Diff::new(entry!(
        0x0051_a9a0,
        file_records::tes_object_misc_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0047_b6a0, &[Sample(5)]),
                Answer(0x0048_4ab0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0047_b6a0, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7)]),
                Answer(0x0048_5d50, &[Sample(8)]),
                Answer(0x0048_39c0, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Bits(0x0200_0000)]),
                Answer(0x0048_4ab0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set32(Member(0, 0xa8), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0047_b6a0, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7)]),
                Answer(0x0048_5d50, &[Sample(8)]),
                Answer(0x0048_39c0, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(12)]),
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
fn tes_object_stat_init_item_paths() {
    Diff::new(entry!(
        0x0051_b530,
        file_records::tes_object_stat_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Bits(0x0200_0000)]),
                Answer(0x0048_4ab0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x58),
                Set32(Member(0, 0x54), Bits(0x0200_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
                Answer(0x0048_4ab0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_update_frame_bytes_paths() {
    Diff::new(
        entry!(0x0046_2d80, file_records::tesdatahandler_update_frame_bytes(Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0046_2dc0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_destruct_paths() {
    Diff::new(entry!(0x0046_9500, file_records::tesdatahandler_destruct(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0042_f850, &[Sample(2)]),
                Answer(0x0042_fa40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_file_update_bsfile_write_paths() {
    Diff::new(entry!(0x0047_3180, file_records::bs_file_update_bsfile_write(Ptr, u32, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0044_e120, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesspelllist_update_spell_list_paths() {
    Diff::new(entry!(
        0x0048_d8d0,
        file_records::tesspelllist_update_spell_list(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0071_7e50, &[Sample(2)]),
            Answer(0x0090_5330, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(0x0049_f8b0, file_records::initialize_offset(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_collision_object_count_in_scene_graph_paths() {
    Diff::new(entry!(0x004b_66d0, file_records::get_collision_object_count_in_scene_graph(Ptr, bool, bool, bool) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x00c6_8900, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn globalfunc_update_walk_scene_graph_paths() {
    Diff::new(entry!(0x004b_6810, file_records::globalfunc_update_walk_scene_graph(Ptr, u32, bool, bool, bool) -> i32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x00c6_8900, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn globalfunc_update_walk_scene_graph_2_paths() {
    Diff::new(entry!(0x004b_6980, file_records::globalfunc_update_walk_scene_graph_2(Ptr, u32, bool, bool, bool) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x00c6_8900, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn get_havok_world_object_count_in_scene_graph_paths() {
    Diff::new(
        entry!(0x004b_6ae0, file_records::get_havok_world_object_count_in_scene_graph(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00c6_8900, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_update_walk_scene_graph_3_paths() {
    Diff::new(
        entry!(0x004b_6b60, file_records::globalfunc_update_walk_scene_graph_3(Ptr, u32) -> i32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c6_8900, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_update_walk_scene_graph_4_paths() {
    Diff::new(
        entry!(0x004b_6c20, file_records::globalfunc_update_walk_scene_graph_4(Ptr, u32) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00c6_8900, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_update_hot_key_table_set_paths() {
    Diff::new(entry!(
        0x004b_fb70,
        file_records::inventorychanges_update_hot_key_table_set(u32, i32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0047_a110, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn init_common_controls_ex_update_init_common_controls_ex_paths() {
    Diff::new(entry!(
        0x004d_6340,
        file_records::init_common_controls_ex_update_init_common_controls_ex(
            Ptr, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x30),
            Answer(0x00fd_f024, &[Sample(5)]),
            Answer(0x00fd_f280, &[Sample(7)]),
            Answer(0x00fd_f2a0, &[Sample(8)]),
            Answer(0x00fd_f03c, &[Sample(9)]),
            Answer(0x0046_4f30, &[Sample(10), Sample(13)]),
            Answer(0x00fd_f2b4, &[Sample(11)]),
            Answer(0x00fd_f2b8, &[Sample(14), Sample(17)]),
            Answer(0x00fd_f2bc, &[Sample(16)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_custom_splatter_extra_data_construct_paths() {
    Diff::new(
        entry!(0x004d_ea80, file_records::bs_custom_splatter_extra_data_construct(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x1c),
            Region(1, 0x10),
            Answer(0x004d_e890, &[Sample(2)]),
            Answer(0x00a7_b440, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn construct_2_paths() {
    Diff::new(entry!(0x004e_e9f0, file_records::construct_2(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x64),
                Answer(0x0041_3f40, &[Sample(3)]),
                Answer(0x00a3_2a10, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7), Sample(9)]),
                Answer(0x0070_0300, &[Sample(8)]),
                Answer(0x005f_5f80, &[Sample(10)]),
                Answer(0x006c_9900, &[Sample(12)]),
                Answer(0x004e_eae0, &[Sample(13)]),
                Answer(0x004a_d0c0, &[Sample(14)]),
                Answer(0x00a3_43c0, &[Sample(15)]),
                Answer(0x004a_d1d0, &[Sample(16)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_after_change_paths() {
    Diff::new(entry!(
        0x0050_dd50,
        file_records::update_after_change(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0xc),
            Region(0, 0xec),
            Answer(0x004b_c2c0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_offset_paths() {
    Diff::new(entry!(0x0051_00d0, file_records::clear_offset(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
}

#[test]
fn xato_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0051_0ea0,
        file_records::xato_update_frame_bytes(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0043_8470, &[Sample(3)]),
            Answer(0x0040_37d0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectweap_clear_offset_paths() {
    Diff::new(entry!(
        0x0052_4d70,
        file_records::tesobjectweap_clear_offset(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xd3c),
            Set32(Global(0x011f_426c), Sample(2)),
            Set32(Global(0x011f_4270), Sample(4)),
            Set32(Global(0x011f_4274), Sample(6)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesimagespacemodifier_initialize_count_paths() {
    Diff::new(entry!(
        0x0052_cfc0,
        file_records::tesimagespacemodifier_initialize_count(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x14)]],
        false,
    )
    .run()
    .assert_same();
}
