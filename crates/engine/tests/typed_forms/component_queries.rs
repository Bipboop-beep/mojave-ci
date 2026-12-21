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
            Region(..) => {}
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

use engine_typed::forms::{component_queries, FORMS};

#[test]
fn update_allocate_pointer_array_paths() {
    Diff::new(entry!(
        0x0040_16a0,
        component_queries::update_allocate_pointer_array(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(4, 4),
                Region(3, 4),
                Region(6, 4),
                Region(2, 8),
                Set32(Global(0x011c_3180), Bits(1)),
                Set32(Global(0x011c_3184), At(4)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(6, 0), Zero),
                Answer(0x0040_24e0, &[At(2)]),
                Answer(0x0050_0940, &[At(3), At(6)]),
                Answer(0x0040_1030, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 8),
                Region(3, 4),
                Region(6, 4),
                Region(2, 0xc),
                Region(10, 4),
                Region(12, 4),
                Set32(Global(0x011c_3180), Bits(2)),
                Set32(Global(0x011c_3184), At(4)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(6, 0), Bits(0x8000_0000)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), Zero),
                Answer(0x0040_24e0, &[At(2)]),
                Answer(0x0050_0940, &[At(3), At(6), At(10), At(12)]),
                Answer(0x0040_1030, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 8),
                Region(3, 4),
                Region(6, 4),
                Region(2, 0xc),
                Region(10, 4),
                Region(12, 4),
                Set32(Global(0x011c_3180), Bits(2)),
                Set32(Global(0x011c_3184), At(4)),
                Set32(Member(3, 0), Bits(0xc000_0001)),
                Set32(Member(6, 0), Bits(0xe000_0000)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(12, 0), Bits(0x8000_0000)),
                Answer(0x0040_24e0, &[At(2)]),
                Answer(0x0050_0940, &[At(3), At(6), At(10), At(12)]),
                Answer(0x0040_1030, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Set32(Global(0x011c_3180), Zero),
                Set32(Global(0x011c_3184), Zero),
                Answer(0x0040_24e0, &[At(2)]),
                Answer(0x0040_1030, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_get_compiled_file_paths() {
    Diff::new(
        entry!(0x0046_5010, component_queries::tes_data_handler_get_compiled_file(Ptr, i32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xefff_ffc4), Bits(0x23ff_ff80)])],
            &[Arguments(&[Bits(0xefff_ffc4), Bits(0xa3ff_ff80)])],
            &[Arguments(&[At(0), Bits(4)]), Region(0, 0x230)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_file_next_form_paths() {
    Diff::new(entry!(0x0047_2150, component_queries::tes_file_next_form(Ptr, u8) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x0047_3960, &[Sample(2)]),
                    Answer(0x0047_21d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x80)]),
                    Region(0, 0x24c),
                    Set32(Member(0, 0x240), Bits(2)),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Global(0x0118_73c8), Zero),
                    Set32(Member(0, 0x248), Bits(0x1000)),
                    Answer(0x0047_3960, &[Sample(2)]),
                    Answer(0x0047_21d0, &[Bits(1), Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_argument_paths() {
    Diff::new(entry!(0x0047_4a00, component_queries::query_argument(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(2)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x29)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_argument_2_paths() {
    Diff::new(entry!(0x0047_4a40, component_queries::query_argument_2(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x55)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x0047_5220, component_queries::destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set8(Member(0, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0040_1030, &[Sample(7)]),
                    Answer(0x0044_cbf0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 8),
                    Set8(Member(0, 4), Bits(2)),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x0047_52e0, &[Sample(4), Sample(6)]),
                    Answer(0x0040_1030, &[Sample(7)]),
                    Answer(0x0044_cbf0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 8),
                    Set8(Member(0, 4), Bits(2)),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x0047_52e0, &[Sample(6)]),
                    Answer(0x0040_1030, &[Sample(7)]),
                    Answer(0x0044_cbf0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_destructible_object_form_has_valid_stages_paths() {
    Diff::new(entry!(0x0047_5a00, component_queries::bgs_destructible_object_form_has_valid_stages(Ptr) -> bool)).with_paths(&[&[Arguments(&[At(0)]), Region(0,8), Set32(Member(0,4),Zero)], &[Arguments(&[At(0)]), Region(0,8), Region(1,5), Set32(Member(0,4),At(1)), Set8(Member(1,4),Zero)], &[Arguments(&[At(0)]), Region(0,8), Region(1,0xc), Region(3,8), Region(4,0x18), Region(9,0x18), Set32(Member(0,4),At(1)), Set8(Member(1,4),Bits(0x80)), Set32(Member(1,8),At(3)), Set32(Member(3,0),At(4)), Set32(Member(4,0x14),Zero), Set32(Member(4,8),Zero), Set32(Member(4,0xc),Zero), Set32(Member(3,4),At(9)), Set32(Member(9,0x14),Bits(0x0080_0000)), Answer(0x0047_5a90, &[Zero])], &[Arguments(&[At(0)]), Region(0,8), Region(1,0xc), Region(3,8), Region(4,0x18), Set32(Member(0,4),At(1)), Set8(Member(1,4),Bits(2)), Set32(Member(1,8),At(3)), Set32(Member(3,0),At(4)), Set32(Member(4,0x14),Zero), Set32(Member(4,8),Zero), Set32(Member(4,0xc),Zero), Set32(Member(3,4),Zero), Answer(0x0047_5a90, &[Zero])]], false).run().assert_same();
}

#[test]
fn tescontainer_update_in_order_paths() {
    Diff::new(entry!(
        0x0048_1a90,
        component_queries::tescontainer_update_in_order(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0048_1540, &[Sample(4)]),
                Answer(0x0071_7e50, &[Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0048_18b0, &[Sample(3)]),
                Answer(0x0048_1540, &[Sample(4)]),
                Answer(0x0071_7e50, &[Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_get_model_length_paths() {
    Diff::new(entry!(0x0048_9540, component_queries::tes_model_get_model_length(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Zero, Sample(2)]),
                    Answer(0x0048_1010, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Zero, Sample(2)]),
                    Answer(0x0048_1010, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesmodel_get_primary_table_paths() {
    Diff::new(entry!(0x0048_98f0, component_queries::tesmodel_get_primary_table(u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011f_8194), Zero),
                    Set32(Global(0x011f_81b8), Sample(2)),
                ],
                &[Arguments(&[Bits(1)]), Set32(Global(0x011f_8194), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_spell_list_save_paths() {
    Diff::new(entry!(
        0x0048_d330,
        component_queries::tes_spell_list_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0071_7e50, &[Zero]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0xc),
                Region(6, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Bits(0x20)),
                Set32(Member(1, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Answer(0x0071_7e50, &[At(1)]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x10),
                Region(6, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Zero),
                Set32(Member(1, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Answer(0x0071_7e50, &[At(1)]),
                Answer(0x0048_5910, &[Sample(5)]),
                Answer(0x0048_d150, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x10),
                Region(6, 4),
                Region(12, 8),
                Region(13, 0xc),
                Region(17, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Zero),
                Set32(Member(1, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(12, 0), At(13)),
                Set32(Member(13, 8), Bits(0x20)),
                Set32(Member(12, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Answer(0x0071_7e50, &[At(1)]),
                Answer(0x0048_5910, &[Sample(5)]),
                Answer(0x0048_d150, &[At(12)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x10),
                Region(6, 4),
                Region(12, 8),
                Region(13, 0x10),
                Region(17, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(2, 8), Zero),
                Set32(Member(1, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(12, 0), At(13)),
                Set32(Member(13, 8), Zero),
                Set32(Member(12, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Answer(0x0071_7e50, &[At(1)]),
                Answer(0x0048_5910, &[Sample(5), Sample(16)]),
                Answer(0x0048_d150, &[At(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_spell_list_copy_component_paths() {
    Diff::new(entry!(
        0x0048_d630,
        component_queries::tes_spell_list_copy_component(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(2)]),
                Answer(0x0048_d0f0, &[Sample(3)]),
                Answer(0x0071_7e50, &[Zero, Sample(5)]),
                Answer(0x0048_d150, &[Zero, Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(8, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(8, 0), Bits(1)),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(2)]),
                Answer(0x0048_d0f0, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(10)]),
                Answer(0x0048_d150, &[Zero, Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(8, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(2)]),
                Answer(0x0048_d0f0, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(7)]),
                Answer(0x0048_d150, &[Zero, Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(8, 8),
                Region(12, 8),
                Region(16, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), At(16)),
                Set32(Member(16, 0), Bits(1)),
                Set32(Member(16, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(2)]),
                Answer(0x0048_d0f0, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(15), Sample(18)]),
                Answer(0x0048_d150, &[At(12), Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(8, 8),
                Region(12, 8),
                Region(16, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), At(16)),
                Set32(Member(16, 0), Zero),
                Set32(Member(16, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(2)]),
                Answer(0x0048_d0f0, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), Sample(5)]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(15)]),
                Answer(0x0048_d150, &[At(12), Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesspelllist_test_spell_list_paths() {
    Diff::new(
        entry!(0x0048_d830, component_queries::tesspelllist_test_spell_list(Ptr, u32) -> bool),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(2, 8),
                Region(4, 4),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(1)),
                Answer(0x0071_7e50, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesspelllist_test_paths() {
    Diff::new(entry!(0x0048_d880, component_queries::tesspelllist_test(Ptr, u32) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0048_d150, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(4, 8),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(4, 4), Zero),
                    Answer(0x0048_d150, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(4, 4),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), Zero),
                    Answer(0x0048_d150, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgssceneinfo_get_limit_paths() {
    Diff::new(entry!(0x004a_7cf0, component_queries::bgssceneinfo_get_limit(Ptr, i32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0xffff_fff4), Bits(0x6000_0000)])],
                &[Arguments(&[Bits(0xffff_fff4), Bits(0xe000_0000)])],
                &[Arguments(&[At(0), Bits(4)]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_scene_info_query_scene_info_counter_paths() {
    Diff::new(entry!(0x004a_8f70, component_queries::bgs_scene_info_query_scene_info_counter(Ptr, i32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Bits(0x4cbe_c612)])], &[Arguments(&[Sample(0), Bits(0xccbe_c612)])], &[Arguments(&[Sample(0), Bits(1)]), Set32(Global(0x0118_86b0),Zero)], &[Arguments(&[Sample(0), Bits(1)]), Region(4,4), Set32(Global(0x0118_86b0),Bits(0x0002_0000)), Answer(0x004a_7cf0, &[Sample(3)]), Answer(0x0040_3e20, &[At(4)])]], true).run().assert_same();
}

#[test]
fn get_unclamped_z_angle_from_vector_paths() {
    Diff::new(
        entry!(0x004b_1550, component_queries::get_unclamped_z_angle_from_vector(Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(0x0400_0001)),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Global(0x0101_ff38), Sample(3)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(0x0400_0001)),
                Set32(Member(0, 4), Bits(0xa000_0000)),
                Set32(Global(0x0101_ff40), Sample(5)),
                Set32(Global(0x0101_ff44), Sample(6)),
                Answer(0x004b_1460, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(0x0400_0001)),
                Set32(Member(0, 4), Bits(0x2000_0000)),
                Answer(0x004b_1460, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(0xff80_0002)),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Global(0x0101_ff34), Sample(3)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_get_half_turn_paths() {
    Diff::new(
        entry!(0x004b_15e0, component_queries::globalfunc_get_half_turn(f32, f32, Ptr) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, At(2)]),
                Region(2, 4),
                Set32(Global(0x0101_ff40), Zero),
                Set32(Global(0x0101_ff44), Zero),
                Set32(Global(0x0101_ff48), Zero),
                Set32(Global(0x0101_ff4c), Zero),
                Set32(Global(0x0101_ff58), Zero),
                Set32(Global(0x0101_ff5c), Zero),
                Set32(Global(0x0101_2054), Sample(9)),
            ],
            &[
                Arguments(&[Bits(0x3f80_0000), Zero, At(2)]),
                Region(2, 4),
                Set32(Global(0x0101_ff40), Zero),
                Set32(Global(0x0101_ff44), Zero),
                Set32(Global(0x0101_ff48), Zero),
                Set32(Global(0x0101_ff4c), Zero),
                Set32(Global(0x0101_ff58), Zero),
                Set32(Global(0x0101_ff5c), Zero),
                Set32(Global(0x0101_2054), Sample(9)),
            ],
            &[
                Arguments(&[Bits(0xbf80_0000), Zero, At(2)]),
                Region(2, 4),
                Set32(Global(0x0101_ff40), Zero),
                Set32(Global(0x0101_ff44), Zero),
                Set32(Global(0x0101_ff48), Zero),
                Set32(Global(0x0101_ff4c), Zero),
                Set32(Global(0x0101_ff58), Zero),
                Set32(Global(0x0101_ff5c), Zero),
                Set32(Global(0x0101_2054), Sample(9)),
            ],
            &[
                Arguments(&[Bits(0xbf80_0000), Zero, At(2)]),
                Region(2, 4),
                Set32(Global(0x0101_ff40), Zero),
                Set32(Global(0x0101_ff44), Bits(0x4008_0000)),
                Set32(Global(0x0101_ff48), Zero),
                Set32(Global(0x0101_ff4c), Bits(0xbff0_0000)),
                Set32(Global(0x0101_ff58), Zero),
                Set32(Global(0x0101_ff5c), Zero),
                Set32(Global(0x0101_2054), Sample(9)),
            ],
            &[
                Arguments(&[Bits(0x4000_0000), Bits(0x3f00_0000), At(2)]),
                Region(2, 4),
                Set32(Global(0x0101_ff40), Zero),
                Set32(Global(0x0101_ff44), Bits(0x3fd0_0000)),
                Set32(Global(0x0101_ff48), Zero),
                Set32(Global(0x0101_ff4c), Bits(0x3fd0_0000)),
                Set32(Global(0x0101_ff58), Zero),
                Set32(Global(0x0101_ff5c), Bits(0xc000_0000)),
                Set32(Global(0x0101_2054), Sample(9)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_update_offset_paths() {
    Diff::new(entry!(
        0x004b_6b20,
        component_queries::globalfunc_update_offset(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x006f_a820, &[Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x006f_a820, &[Bits(1)]),
                Answer(0x0062_0b80, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_0000)]),
                Answer(0x006f_a820, &[Bits(1)]),
                Answer(0x0062_0b80, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_update_offset_2_paths() {
    Diff::new(entry!(
        0x004b_6bc0,
        component_queries::globalfunc_update_offset_2(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x006f_a820, &[Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_0000)]),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn globalfunc_update_offset_3_paths() {
    Diff::new(entry!(
        0x004b_6c70,
        component_queries::globalfunc_update_offset_3(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x006f_a820, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set32(Member(1, 0xc), Bits(1)),
                Set32(Member(1, 0x14), Bits(1)),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Set32(Member(1, 0xc), Bits(1)),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x18),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(1, 0x14), Bits(1)),
                Answer(0x006f_a820, &[Bits(0x2000_0000)]),
                Answer(0x0062_0b80, &[Bits(0x0200_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_stristr_paths() {
    Diff::new(entry!(0x004b_75a0, component_queries::bs_stristr(Ptr, Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x00ec_6130, &[Bits(0x2814_eeb9), Bits(0x2814_eebb)]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x00ec_6130, &[Bits(0x8080_0001), Bits(0x8080_0000)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x00ec_6130, &[Bits(0x0480_0000), Bits(0x0480_0000)]),
                    Answer(0x00ec_67aa, &[Zero, Zero, Bits(1), Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x00ec_6130, &[Bits(0x0010_0001), Bits(2)]),
                    Answer(0x00ec_67aa, &[Zero, Zero, Zero, Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_item_change_paths() {
    Diff::new(
        entry!(0x004b_c550, component_queries::item_change_item_change(Ptr, Ptr, i32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0096_a2d0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_get_charge_paths() {
    Diff::new(entry!(0x004b_d350, component_queries::item_change_get_charge(Ptr) -> f32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Global(0x0101_2054), Sample(3)),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(4, 4),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(2)]),
                    Answer(0x004a_8ae0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(2)]),
                    Answer(0x004a_8ae0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(4, 4),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0), Bits(0x4000_0000)),
                    Set32(Global(0x0101_a6b0), Zero),
                    Set32(Global(0x0101_a6b4), Zero),
                    Answer(0x00ec_43fb, &[Bits(2)]),
                    Answer(0x0041_87a0, &[Zero]),
                    Answer(0x004a_8ae0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(4, 4),
                    Set32(Member(0, 0), At(4)),
                    Set32(Member(4, 0), Bits(0x0200_0000)),
                    Set32(Global(0x0101_a6b0), Zero),
                    Set32(Global(0x0101_a6b4), Bits(0x8010_0100)),
                    Answer(0x00ec_43fb, &[Bits(2)]),
                    Answer(0x0041_87a0, &[Bits(0x5f80_4310), Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_item_ownership_paths() {
    Diff::new(entry!(0x004b_d740, component_queries::item_change_get_item_ownership(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0041_8660, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0041_8660, &[Bits(1), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_hot_key_paths() {
    Diff::new(entry!(0x004b_d7a0, component_queries::item_change_get_hot_key(Ptr) -> i32))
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
                    Answer(0x0042_de90, &[Zero, Bits(0xff)]),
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
                    Answer(0x0042_de90, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 8),
                    Region(5, 8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 4), At(5)),
                    Set32(Member(5, 0), Bits(0x8000_0000)),
                    Set32(Member(5, 4), Bits(0x3435_0000)),
                    Answer(0x0042_de90, &[Bits(0x80), Zero, Bits(0x7f)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_has_mod_effect_active_paths() {
    Diff::new(entry!(0x004b_d8d0, component_queries::item_change_has_mod_effect_active(Ptr, u8, Ptr) -> bool)).family(&LEAVES)
    .with_paths(&[&[Arguments(&[At(0), Bits(1), Zero]), Region(0,4), Set32(Member(0,0),Zero)], &[Arguments(&[At(0), Bits(1), Zero]), Region(0,4), Region(3,4), Set32(Member(0,0),At(3)), Set32(Member(3,0),Zero)], &[Arguments(&[At(0), Bits(1), At(2)]), Region(0,0xc), Region(3,4), Region(2,4), Set32(Member(0,0),At(3)), Set32(Member(3,0),Bits(0x0010_0000)), Answer(0x0041_8c00, &[Bits(1)]), Answer(0x004b_d880, &[Bits(1)]), Answer(0x004b_d9d0, &[Sample(8)])], &[Arguments(&[At(0), Bits(1), Bits(0x3432_0000)]), Region(0,0xc), Region(3,4), Set32(Member(0,0),At(3)), Set32(Member(3,0),Bits(0x0010_0000)), Answer(0x0041_8c00, &[Bits(1), Bits(1), Zero]), Answer(0x004b_d880, &[Bits(3), Zero])]], true).run().assert_same();
}

#[test]
fn inventorychanges_get_case_paths() {
    Diff::new(
        entry!(0x004b_d9d0, component_queries::inventorychanges_get_case(Ptr, u32, u8) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_fd24), Bits(1), Bits(2)])],
            &[Arguments(&[Bits(0xffff_fd24), Bits(2), Bits(2)])],
            &[Arguments(&[Bits(0xffff_fd2c), Bits(4), Bits(2)])],
            &[Arguments(&[Bits(0xffff_fd2c), Bits(0x8000_0004), Bits(2)])],
            &[Arguments(&[At(0), Bits(1), Zero]), Region(0, 0x190)],
            &[Arguments(&[At(0), Bits(1), Bits(1)]), Region(0, 0x1b0)],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_remove_is_modding_paths() {
    Diff::new(entry!(
        0x004b_dc70,
        component_queries::item_change_remove_is_modding(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0042_e6f0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_get_poison_paths() {
    Diff::new(entry!(0x004b_dcc0, component_queries::item_change_get_poison(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0041_87d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0041_87d0, &[Bits(1), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn inventorychanges_set_rank_paths() {
    Diff::new(entry!(
        0x004b_dd20,
        component_queries::inventorychanges_set_rank(Ptr, u32)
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
                Region(0, 4),
                Region(2, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0041_87d0, &[Zero]),
                Answer(0x0041_9d10, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_invoke_extra_get_poison_paths() {
    Diff::new(entry!(
        0x004b_dd80,
        component_queries::inventorychanges_invoke_extra_get_poison(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0041_87d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0041_87d0, &[Bits(1)]),
                Answer(0x0041_af30, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_get_icon_one_paths() {
    Diff::new(entry!(0x004b_e200, component_queries::item_change_get_icon_one(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set8(Member(9, 0), Zero),
                    Answer(0x004b_d740, &[Bits(0x0100_0000)]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0048_e730, &[At(9)]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set8(Member(9, 0), Zero),
                    Answer(0x004b_d740, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0048_e730, &[At(9)]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set8(Member(9, 0), Zero),
                    Answer(0x004b_d740, &[Bits(0x10)]),
                    Answer(0x00ec_43fb, &[Bits(8), Zero]),
                    Answer(0x0048_e730, &[At(9)]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set8(Member(9, 0), Zero),
                    Answer(0x004b_d740, &[Bits(0x10)]),
                    Answer(0x00ec_43fb, &[Bits(8), Bits(1)]),
                    Answer(0x005f_0cc0, &[Sample(6)]),
                    Answer(0x0048_1230, &[Zero]),
                    Answer(0x0048_e730, &[At(9)]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(7, 4),
                    Region(9, 4),
                    Set8(Member(7, 0), Zero),
                    Set8(Member(9, 0), Zero),
                    Answer(0x004b_d740, &[Bits(0x10)]),
                    Answer(0x00ec_43fb, &[Bits(8), Bits(1)]),
                    Answer(0x005f_0cc0, &[Sample(6)]),
                    Answer(0x0048_1230, &[At(7)]),
                    Answer(0x0048_e730, &[At(9)]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Answer(0x004b_d740, &[Bits(0x10)]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0048_e730, &[Zero]),
                    Answer(0x0040_3df0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(9, 4),
                    Set8(Member(9, 0), Bits(1)),
                    Answer(0x004b_d740, &[Bits(0x10)]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0048_e730, &[At(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(7, 4),
                    Set8(Member(7, 0), Bits(1)),
                    Answer(0x004b_d740, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1), Bits(1)]),
                    Answer(0x005f_0cc0, &[Sample(6)]),
                    Answer(0x0048_1230, &[At(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn inventorychanges_query_hot_key_table_entry_paths() {
    Diff::new(entry!(0x004b_fb30, component_queries::inventorychanges_query_hot_key_table_entry(u32, i32) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Bits(9)])], &[Arguments(&[Sample(0), Bits(0x8000_0009)])], &[Arguments(&[Sample(0), Bits(1)]), Region(2,4), Answer(0x006a_7ad0, &[At(2)])]], false).run().assert_same();
}

#[test]
fn inventorychanges_get_weapon_type_paths() {
    Diff::new(
        entry!(0x004c_0c30, component_queries::inventorychanges_get_weapon_type(Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Bits(0x40)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Bits(6)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_get_weapon_type_2_paths() {
    Diff::new(
        entry!(0x004c_0c60, component_queries::inventorychanges_get_weapon_type_2(Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Bits(0x40)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Bits(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn inventory_changes_remove_gold_paths() {
    Diff::new(entry!(
        0x004c_b4b0,
        component_queries::inventory_changes_remove_gold(Ptr, u32, i32, u32)
    ))
    .family(&LEAVES)
    .family(&engine_typed::dispatch::DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(19, 8),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(0, 0), At(19)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Answer(0x0055_d310, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(6, 8),
                Region(19, 8),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Zero),
                Set32(Member(0, 0), At(19)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Answer(0x0055_d310, &[Bits(0x200)]),
                Answer(0x0071_7e50, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(6, 8),
                Region(8, 8),
                Region(7, 8),
                Region(13, 8),
                Region(12, 8),
                Region(19, 8),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), At(8)),
                Set32(Member(8, 4), Bits(0x4000_0000)),
                Set32(Member(7, 4), At(12)),
                Set32(Member(7, 0), At(13)),
                Set32(Member(13, 4), Zero),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Member(0, 0), At(19)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Answer(0x0055_d310, &[Bits(0x200)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x0048_1f10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(6, 8),
                Region(8, 8),
                Region(7, 8),
                Region(13, 8),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), At(8)),
                Set32(Member(8, 4), Zero),
                Set32(Member(7, 4), Bits(0x343c_0000)),
                Set32(Member(7, 0), At(13)),
                Set32(Member(13, 4), Bits(0x8000_0000)),
                Answer(0x0055_d310, &[Bits(0x200)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x0048_1f10, &[Bits(1)]),
                Answer(0x004c_37d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(6, 8),
                Region(8, 8),
                Region(7, 8),
                Region(13, 8),
                Region(12, 8),
                Region(19, 8),
                Region(21, 0xc),
                Region(20, 8),
                Region(26, 0xc),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), At(8)),
                Set32(Member(8, 4), Zero),
                Set32(Member(7, 4), At(12)),
                Set32(Member(7, 0), At(13)),
                Set32(Member(13, 4), Bits(0x8000_0000)),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Member(0, 0), At(19)),
                Set32(Member(19, 4), At(20)),
                Set32(Member(19, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(20, 4), Zero),
                Set32(Member(20, 0), At(26)),
                Set32(Member(26, 8), Bits(0x800)),
                Answer(0x0055_d310, &[Bits(0x200)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x0048_1f10, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(6, 8),
                Region(8, 8),
                Region(7, 8),
                Region(13, 8),
                Region(12, 8),
                Region(19, 8),
                Region(21, 0xc),
                Region(20, 8),
                Region(26, 0xc),
                Set32(Member(0, 4), Bits(0x2000)),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), At(8)),
                Set32(Member(8, 4), Zero),
                Set32(Member(7, 4), At(12)),
                Set32(Member(7, 0), At(13)),
                Set32(Member(13, 4), Bits(0x8000_0000)),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Member(0, 0), At(19)),
                Set32(Member(19, 4), At(20)),
                Set32(Member(19, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(20, 4), Bits(0x8000_0000)),
                Set32(Member(20, 0), At(26)),
                Set32(Member(26, 8), Bits(0x800)),
                Answer(0x0055_d310, &[Bits(0x200)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x0048_1f10, &[Zero, Bits(0x80)]),
                Answer(0x004c_37d0, &[Sample(29)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_tree_callback_paths() {
    Diff::new(
        entry!(0x004d_7890, component_queries::query_tree_callback(u32, u32, u32, u32) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Set32(Global(0x011c_6f18), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Set32(Global(0x011c_6f18), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_item_text_paths() {
    Diff::new(entry!(
        0x004d_8690,
        component_queries::update_item_text(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Zero])],
            &[
                Arguments(&[At(0), Sample(1), Bits(2)]),
                Region(0, 0x10),
                Answer(0x0053_7bd0, &[Bits(1), Sample(7)]),
                Answer(0x0046_4f30, &[Sample(4), Sample(9), Sample(20)]),
                Answer(0x00fd_f28c, &[Sample(6), Sample(10), Sample(21)]),
                Answer(0x004d_8a40, &[Sample(8)]),
                Answer(0x0049_5d00, &[Bits(1), Bits(3), Bits(2), Zero]),
                Answer(0x0049_5d20, &[Bits(0x4000_0000), Bits(0x1000_0000)]),
                Answer(0x0080_41a0, &[Zero, Bits(1)]),
                Answer(0x004d_8b90, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2)]),
                Region(0, 0x10),
                Answer(0x0053_7bd0, &[Zero]),
                Answer(0x0046_4f30, &[Sample(9), Sample(20)]),
                Answer(0x00fd_f28c, &[Sample(10), Sample(21)]),
                Answer(0x0049_5d00, &[Bits(1), Bits(3), Bits(2), Zero]),
                Answer(0x0049_5d20, &[Bits(0x4000_0000), Bits(0x1000_0000)]),
                Answer(0x0080_41a0, &[Zero, Bits(1)]),
                Answer(0x004d_8b90, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2)]),
                Region(0, 0x10),
                Answer(0x0053_7bd0, &[Zero]),
                Answer(0x0046_4f30, &[Sample(9), Sample(20)]),
                Answer(0x00fd_f28c, &[Sample(10), Sample(21)]),
                Answer(0x0049_5d00, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2)]),
                Region(0, 0x10),
                Answer(0x0053_7bd0, &[Zero]),
                Answer(0x0046_4f30, &[Sample(9), Sample(20)]),
                Answer(0x00fd_f28c, &[Sample(10), Sample(21)]),
                Answer(0x0049_5d00, &[Bits(0x8000), Bits(2), Bits(1), Zero]),
                Answer(0x0049_5d20, &[Bits(0x4000_0000), Zero]),
                Answer(0x0080_41a0, &[Bits(0x400)]),
                Answer(0x004d_8b90, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(2)]),
                Region(0, 0x10),
                Answer(0x0053_7bd0, &[Zero]),
                Answer(0x0046_4f30, &[Sample(9), Sample(20)]),
                Answer(0x00fd_f28c, &[Sample(10), Sample(21)]),
                Answer(
                    0x0049_5d00,
                    &[
                        Bits(0x8000),
                        Bits(2),
                        Bits(1),
                        Bits(0x0400_0000),
                        Bits(3),
                        Bits(1),
                    ],
                ),
                Answer(0x0049_5d20, &[Bits(0x4000_0000), Zero, Bits(1), Zero]),
                Answer(0x0080_41a0, &[Bits(0x400), Zero]),
                Answer(0x004d_8b90, &[Sample(14), Sample(25)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_ammo_save_paths() {
    Diff::new(entry!(0x0050_3280, component_queries::tes_ammo_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Set32(Member(0, 0xb4), Zero),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Bits(1), Zero, Zero, Zero]),
                    Answer(0x0050_3210, &[Sample(10)]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Set32(Member(0, 0xb4), Zero),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Set32(Member(0, 0xb4), Zero),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Bits(1), Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0050_3210, &[Sample(13)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Region(14, 0x10),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Region(14, 0x10),
                    Region(15, 0x10),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), At(15)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Region(14, 0x10),
                    Region(15, 0x10),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), At(15)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Bits(1), Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0050_3240, &[Sample(19)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Region(14, 0x10),
                    Region(15, 0x10),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), At(15)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0050_3240, &[Sample(22)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd0),
                    Region(14, 0x10),
                    Region(15, 0x10),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), At(15)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Bits(1), Sample(24), Bits(1), Sample(28)]),
                    Answer(0x0048_56f0, &[Sample(26), Sample(30)]),
                    Answer(0x0092_3000, &[Zero]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc0),
                    Region(14, 0x10),
                    Region(15, 0x10),
                    Region(31, 8),
                    Region(32, 0x10),
                    Region(33, 4),
                    Set32(Member(0, 0xb4), At(14)),
                    Set32(Member(0, 0xbc), At(15)),
                    Set32(Member(31, 0), At(32)),
                    Set32(Member(31, 4), At(33)),
                    Set32(Member(33, 0), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0048_cca0, &[Sample(6)]),
                    Answer(0x0047_7f20, &[Sample(7)]),
                    Answer(0x0047_b560, &[Sample(8)]),
                    Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(11)]),
                    Answer(0x0048_5990, &[Sample(20)]),
                    Answer(0x0040_48e0, &[Zero, Zero]),
                    Answer(0x0092_3000, &[At(31)]),
                    Answer(0x0048_5910, &[Sample(35)]),
                    Answer(0x0048_5680, &[Sample(40)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_casino_save_paths() {
    Diff::new(entry!(0x0050_4710, component_queries::tes_casino_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x004f_aaa0, &[Sample(4)]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(
                        0x0048_cee0,
                        &[
                            Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero,
                        ],
                    ),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(30),
                            Sample(31),
                            Sample(32),
                            Sample(33),
                            Sample(34),
                            Sample(35),
                            Sample(36),
                            Sample(37),
                            Sample(38),
                            Sample(39),
                            Sample(40),
                        ],
                    ),
                    Answer(0x0048_5680, &[Sample(41)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(
                        0x0048_cee0,
                        &[
                            Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero,
                        ],
                    ),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(30),
                            Sample(31),
                            Sample(32),
                            Sample(33),
                            Sample(34),
                            Sample(35),
                            Sample(36),
                            Sample(37),
                            Sample(38),
                            Sample(39),
                            Sample(40),
                        ],
                    ),
                    Answer(0x0048_5680, &[Sample(41)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(0x004f_aaa0, &[Sample(7)]),
                    Answer(
                        0x0048_cee0,
                        &[
                            Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero, Zero,
                        ],
                    ),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(30),
                            Sample(31),
                            Sample(32),
                            Sample(33),
                            Sample(34),
                            Sample(35),
                            Sample(36),
                            Sample(37),
                            Sample(38),
                            Sample(39),
                            Sample(40),
                        ],
                    ),
                    Answer(0x0048_5680, &[Sample(41)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(
                        0x0048_cee0,
                        &[
                            Zero,
                            Zero,
                            Zero,
                            Bits(1),
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                        ],
                    ),
                    Answer(0x0048_a520, &[Sample(15)]),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(30),
                            Sample(31),
                            Sample(32),
                            Sample(33),
                            Sample(34),
                            Sample(35),
                            Sample(36),
                            Sample(37),
                            Sample(38),
                            Sample(39),
                            Sample(40),
                        ],
                    ),
                    Answer(0x0048_5680, &[Sample(41)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5e20, &[Sample(5)]),
                    Answer(
                        0x0048_cee0,
                        &[
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Zero,
                            Bits(1),
                            Zero,
                        ],
                    ),
                    Answer(0x0048_a520, &[Sample(27)]),
                    Answer(
                        0x0048_e370,
                        &[
                            Sample(30),
                            Sample(31),
                            Sample(32),
                            Sample(33),
                            Sample(34),
                            Sample(35),
                            Sample(36),
                            Sample(37),
                            Sample(38),
                            Sample(39),
                            Sample(40),
                        ],
                    ),
                    Answer(0x0048_5680, &[Sample(41)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_furniture_is_sit_marker_paths() {
    Diff::new(entry!(0x0050_9510, component_queries::tes_furniture_is_sit_marker(u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x10)])],
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(0x39)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_zero_double_paths() {
    Diff::new(entry!(0x0050_9de0, component_queries::get_zero_double(Ptr, f32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0xffa5_8c8b)]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x1fd0_0000)),
                ],
                &[
                    Arguments(&[Zero, Bits(0xdf06_4003)]),
                    Set32(Global(0x0101_2060), Bits(0xc800_0000)),
                    Set32(Global(0x0101_2064), Bits(0xc910_5000)),
                    Set32(Global(0x0102_8338), Bits(0x4000_0000)),
                    Set32(Global(0x0102_833c), Bits(0xfff2_5800)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xbf84_1020)]),
                    Region(0, 0x58),
                    Set32(Global(0x0101_2060), Bits(0x4800_0000)),
                    Set32(Global(0x0101_2064), Bits(0xf910_1204)),
                    Set32(Global(0x0102_8338), Zero),
                    Set32(Global(0x0102_833c), Bits(0xbff0_8204)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_zero_double_2_paths() {
    Diff::new(entry!(0x0050_9e20, component_queries::get_zero_double_2(Ptr, f32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0x8008_6220)]),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0x7750_e040)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8008_6220)]),
                    Region(0, 0x5c),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0xf750_e040)),
                    Set32(Global(0x0101_2070), Bits(0x0800_0000)),
                    Set32(Global(0x0101_2074), Bits(0x34a0_0000)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_zero_double_3_paths() {
    Diff::new(entry!(0x0050_9e60, component_queries::get_zero_double_3(Ptr, f32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0xffa0_9045)]),
                    Set32(Global(0x0101_2060), Bits(2)),
                    Set32(Global(0x0101_2064), Bits(0x0012_0400)),
                ],
                &[
                    Arguments(&[Zero, Bits(0x3fa0_3000)]),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0x0004_0a00)),
                    Set32(Global(0x0101_2070), Bits(2)),
                    Set32(Global(0x0101_2074), Bits(0x1200)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3fa2_9000)]),
                    Region(0, 0x60),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0x0004_5a00)),
                    Set32(Global(0x0101_2070), Bits(2)),
                    Set32(Global(0x0101_2074), Bits(0x4001_0000)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_zero_double_4_paths() {
    Diff::new(entry!(0x0050_9ea0, component_queries::get_zero_double_4(Ptr, f32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0x8180_4182)]),
                    Set32(Global(0x0101_2060), Bits(0x4000_0001)),
                    Set32(Global(0x0101_2064), Bits(0x6060_8e20)),
                ],
                &[
                    Arguments(&[Zero, Bits(0x8180_4182)]),
                    Set32(Global(0x0101_2060), Bits(0x4000_0001)),
                    Set32(Global(0x0101_2064), Bits(0xe060_8e20)),
                    Set32(Global(0x0101_7a40), Bits(0x4000_0000)),
                    Set32(Global(0x0101_7a44), Bits(0xeb00_0838)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8180_4182)]),
                    Region(0, 0x64),
                    Set32(Global(0x0101_2060), Bits(0x4000_0001)),
                    Set32(Global(0x0101_2064), Bits(0xe060_8e20)),
                    Set32(Global(0x0101_7a40), Bits(0x4000_0000)),
                    Set32(Global(0x0101_7a44), Bits(0x6b00_0838)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_form_test_record_paths() {
    Diff::new(entry!(0x0050_b320, component_queries::tes_form_test_record(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_form_test_record_2_paths() {
    Diff::new(entry!(0x0050_b840, component_queries::tes_form_test_record_2(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_form_test_record_3_paths() {
    Diff::new(entry!(0x0050_bd10, component_queries::tes_form_test_record_3(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_book_init_item_paths() {
    Diff::new(entry!(
        0x0051_4870,
        component_queries::tes_object_book_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc2),
                Set8(Member(0, 0xc1), Bits(0xff)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_3210, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0047_b6a0, &[Sample(6)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc2),
                Set8(Member(0, 0xc1), Bits(0xbf)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_3210, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0047_b6a0, &[Sample(6)]),
                Answer(0x0066_ec10, &[Bits(0x27)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc2),
                Set8(Member(0, 0xc1), Bits(0xbf)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_3210, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0047_b6a0, &[Sample(6)]),
                Answer(0x0066_ec10, &[Bits(0x8000_0027)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc2),
                Set8(Member(0, 0xc1), Bits(0xbf)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_3210, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0047_b6a0, &[Sample(6)]),
                Answer(0x0066_ec10, &[Bits(0x4000_0027)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_book_save_paths() {
    Diff::new(entry!(
        0x0051_4de0,
        component_queries::tes_object_book_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_a520, &[Sample(3)]),
                Answer(0x0048_e370, &[Sample(4)]),
                Answer(0x0047_a240, &[Sample(5)]),
                Answer(0x0048_cca0, &[Sample(6)]),
                Answer(0x0047_bd70, &[Sample(7)]),
                Answer(0x0048_2cb0, &[Sample(8)]),
                Answer(0x0047_7f20, &[Sample(9)]),
                Answer(0x0047_b560, &[Sample(10)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_3710, &[Sample(12)]),
                Answer(0x0048_5e20, &[Sample(13)]),
                Answer(0x0048_5680, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_a520, &[Sample(3)]),
                Answer(0x0048_e370, &[Sample(4)]),
                Answer(0x0047_a240, &[Sample(5)]),
                Answer(0x0048_cca0, &[Sample(6)]),
                Answer(0x0047_bd70, &[Sample(7)]),
                Answer(0x0048_2cb0, &[Sample(8)]),
                Answer(0x0047_7f20, &[Sample(9)]),
                Answer(0x0047_b560, &[Sample(10)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(13)]),
                Answer(0x0048_5680, &[Sample(16)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_a520, &[Sample(3)]),
                Answer(0x0048_e370, &[Sample(4)]),
                Answer(0x0047_a240, &[Sample(5)]),
                Answer(0x0048_cca0, &[Sample(6)]),
                Answer(0x0047_bd70, &[Sample(7)]),
                Answer(0x0048_2cb0, &[Sample(8)]),
                Answer(0x0047_7f20, &[Sample(9)]),
                Answer(0x0047_b560, &[Sample(10)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5e20, &[Sample(13)]),
                Answer(0x0048_3710, &[Sample(15)]),
                Answer(0x0048_5680, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_weap_get_combat_weapon_type_paths() {
    Diff::new(
        entry!(0x0052_2c80, component_queries::tes_object_weap_get_combat_weapon_type(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_6390, &[Bits(4)]),
                Answer(0x0052_5a90, &[Bits(1)]),
                Answer(0x004f_d3c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_6390, &[Bits(4)]),
                Answer(0x0052_5a90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(6, 4),
                Set32(Member(6, 0), Zero),
                Answer(0x0044_6390, &[Bits(4)]),
                Answer(0x0052_5a90, &[Bits(0x4000)]),
                Answer(0x004f_d3c0, &[Bits(0x8000_0000), Sample(4)]),
                Answer(0x006a_78f0, &[Zero]),
                Answer(0x0040_3e20, &[At(6)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0044_6390, &[Zero])],
            &[Arguments(&[Sample(0)]), Answer(0x0044_6390, &[Bits(0xa)])],
            &[Arguments(&[Sample(0)]), Answer(0x0044_6390, &[Bits(0xb)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_6390, &[Bits(0x100b), Sample(12)]),
                Answer(0x005b_5e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(6, 4),
                Region(10, 4),
                Set32(Member(6, 0), Zero),
                Set32(Member(10, 0), Zero),
                Answer(0x0044_6390, &[Bits(4)]),
                Answer(0x0052_5a90, &[Bits(1)]),
                Answer(0x004f_d3c0, &[Bits(1), Sample(4), Sample(8)]),
                Answer(0x006a_78f0, &[Bits(0x3f80_0000)]),
                Answer(0x0040_3e20, &[At(6), At(10)]),
                Answer(0x0047_7900, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(6, 4),
                Region(10, 4),
                Set32(Member(6, 0), Bits(0xc000_0000)),
                Set32(Member(10, 0), Zero),
                Answer(0x0044_6390, &[Bits(4)]),
                Answer(0x0052_5a90, &[Bits(1)]),
                Answer(0x004f_d3c0, &[Bits(1), Sample(4), Sample(8)]),
                Answer(0x006a_78f0, &[Zero]),
                Answer(0x0040_3e20, &[At(6), At(10)]),
                Answer(0x0047_7900, &[Bits(0x4000_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectweap_query_data_paths() {
    Diff::new(entry!(0x0052_4b80, component_queries::tesobjectweap_query_data(Ptr, bool) -> f32))
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x108)],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x108),
                    Answer(0x004b_cf60, &[Sample(3)]),
                    Answer(0x0040_4010, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectweap_query_data_2_paths() {
    Diff::new(entry!(0x0052_4be0, component_queries::tesobjectweap_query_data_2(Ptr, bool) -> f32))
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10c)],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10c),
                    Answer(0x004b_cf60, &[Sample(3)]),
                    Answer(0x0040_4010, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_pointer_set_paths() {
    Diff::new(entry!(
        0x0058_cbc0,
        component_queries::update_pointer_set(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Set8(Global(0x011e_07c3), Sample(13)),
                Answer(0x0058_ccd0, &[Bits(1)]),
                Answer(0x0066_b0d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Zero, Zero]),
                Set8(Global(0x011e_07c3), Sample(13)),
                Answer(0x0058_ccd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Set8(Global(0x011e_07c3), Sample(13)),
                Answer(0x0058_ccd0, &[Zero]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0045_bb80, &[Sample(11)]),
                Answer(0x004f_00e0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Bits(1)),
                Set8(Global(0x011e_07c3), Sample(13)),
                Answer(0x0058_ccd0, &[Zero]),
                Answer(0x00aa_13e0, &[Bits(0x8000_0000)]),
                Answer(0x00a5_ecb0, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0056_fa00, &[Sample(8)]),
                Answer(0x0043_fa80, &[Sample(10)]),
                Answer(0x0045_bb80, &[Sample(11)]),
                Answer(0x004f_00e0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Set8(Global(0x011e_07c3), Sample(13)),
                Answer(0x0058_ccd0, &[Zero]),
                Answer(0x00aa_13e0, &[Bits(0x8000_0000)]),
                Answer(0x00a5_ecb0, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0045_bb80, &[Sample(11)]),
                Answer(0x004f_00e0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_radiation_stage_find_stage_for_rad_level_paths() {
    Diff::new(entry!(0x0059_2220, component_queries::bgs_radiation_stage_find_stage_for_rad_level(f32) -> u32)).with_paths(&[&[Arguments(&[Bits(0xdf87_8803)]), Set32(Global(0x011c_a87c),Zero)], &[Arguments(&[Bits(0x5f87_8803)]), Set32(Global(0x011c_a87c),Bits(0x4000_0000)), Answer(0x0059_22a0, &[Zero, Bits(1)]), Answer(0x0096_11e0, &[Zero])], &[Arguments(&[Bits(0x3f87_8803)]), Set32(Global(0x011c_a87c),Bits(0x4000_0000)), Answer(0x0059_22a0, &[Bits(0x0200_0000), Bits(1)]), Answer(0x0096_11e0, &[Bits(0x8300_0000), Zero])]], true).run().assert_same();
}

#[test]
fn tescaravan_test_form_compare_all_components_paths() {
    Diff::new(entry!(0x0059_acd0, component_queries::tescaravan_test_form_compare_all_components(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x0050_d100, &[Sample(4)]), Answer(0x0040_8da0, &[Sample(5), Sample(6), Sample(9), Sample(10)]), Answer(0x0040_8b20, &[Zero, Zero]), Answer(0x0050_3650, &[Sample(8)]), Answer(0x006a_b360, &[Sample(12)]), Answer(0x00ec_4835, &[Sample(13)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x0050_d100, &[Sample(4)]), Answer(0x0040_8da0, &[Sample(5), Sample(6)]), Answer(0x0040_8b20, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x0050_d100, &[Sample(4)]), Answer(0x0040_8da0, &[Sample(5), Sample(6), Sample(9), Sample(10)]), Answer(0x0040_8b20, &[Zero, Bits(1)]), Answer(0x0050_3650, &[Sample(8)])]], false).run().assert_same();
}

#[test]
fn tesloadscreen_update_tes_form_get_file_paths() {
    Diff::new(entry!(
        0x005a_6b70,
        component_queries::tesloadscreen_update_tes_form_get_file(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffd0)]),
                Answer(0x0040_13e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(23)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(21)]),
                Answer(0x0048_5d50, &[Sample(22)]),
                Answer(0x0046_1660, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(2, 8),
                Region(11, 8),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Set32(Member(11, 4), Zero),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(23)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(5), Sample(13), Sample(21)]),
                Answer(0x0048_5d50, &[Sample(6), Sample(14), Sample(22)]),
                Answer(0x0046_1660, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(2, 8),
                Region(11, 8),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Set32(Member(11, 4), Zero),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(23)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(13), Sample(21)]),
                Answer(0x0048_5d50, &[Sample(14), Sample(22)]),
                Answer(0x0046_1660, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(2, 8),
                Region(11, 8),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Set32(Member(11, 4), Bits(0x2000)),
                Set32(Member(0, 0x34), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(23)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(13), Sample(16), Sample(21)]),
                Answer(0x0048_5d50, &[Sample(14), Sample(17), Sample(22)]),
                Answer(0x0046_1660, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(3, 8),
                Region(2, 8),
                Region(11, 8),
                Set32(Member(0, 0x30), At(2)),
                Set32(Member(0, 0x2c), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Set32(Member(11, 4), Bits(0x2000)),
                Set32(Member(0, 0x34), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(13), Sample(16)]),
                Answer(0x0048_5d50, &[Sample(14), Sample(17)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessound_get_limit_paths() {
    Diff::new(entry!(0x005e_2b50, component_queries::tessound_get_limit(i32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x0119_6d44), Sample(1))],
                &[Arguments(&[Bits(0x8000_0001)])],
                &[Arguments(&[Bits(0x2000_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsperk_query_entry_rank_paths() {
    Diff::new(entry!(0x005e_b900, component_queries::bgsperk_query_entry_rank(Ptr, u8) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Bits(0xffff_ffb8), Zero])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x50),
                    Region(4, 8),
                    Set32(Member(0, 0x48), Bits(1)),
                    Set32(Member(0, 0x4c), At(4)),
                    Set32(Member(4, 0), Bits(1)),
                    Set32(Member(4, 4), Zero),
                    Answer(0x004f_1540, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x50),
                    Region(4, 4),
                    Set32(Member(0, 0x48), Bits(1)),
                    Set32(Member(0, 0x4c), At(4)),
                    Set32(Member(4, 0), Zero),
                    Answer(0x004f_1540, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(8)]),
                    Region(0, 0x50),
                    Region(4, 8),
                    Set32(Member(0, 0x48), Bits(1)),
                    Set32(Member(0, 0x4c), At(4)),
                    Set32(Member(4, 0), Bits(1)),
                    Set32(Member(4, 4), Bits(0x3434_0000)),
                    Answer(0x004f_1540, &[Zero, Bits(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_offset_paths() {
    Diff::new(entry!(0x005e_d4f0, component_queries::test_offset(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x0050_1c90, &[Bits(1)])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set8(Member(0, 0), Bits(1)),
                    Set8(Member(1, 0), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xe),
                    Region(1, 0xe),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Set16(Member(0, 0xc), Bits(0x8000)),
                    Set16(Member(1, 0xc), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x20),
                    Region(1, 0x20),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(1, 0xe), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Set16(Member(1, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(1, 0x14), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(1, 0x1c), Zero),
                    Set8(Member(0, 0x12), Bits(2)),
                    Set8(Member(1, 0x12), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x24),
                    Region(1, 0x24),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(1, 0xe), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Set16(Member(1, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(1, 0x14), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(1, 0x1c), Zero),
                    Set8(Member(0, 0x12), Zero),
                    Set8(Member(1, 0x12), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(1, 0x20), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x18),
                    Region(1, 0x18),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(1, 0xe), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Set16(Member(1, 0x10), Zero),
                    Set32(Member(0, 0x14), Bits(0x3f80_0000)),
                    Set32(Member(1, 0x14), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x24),
                    Region(1, 0x24),
                    Set8(Member(0, 0), Zero),
                    Set8(Member(1, 0), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(1, 0xe), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Set16(Member(1, 0x10), Zero),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(1, 0x14), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(1, 0x1c), Zero),
                    Set8(Member(0, 0x12), Zero),
                    Set8(Member(1, 0x12), Zero),
                    Set32(Member(0, 0x20), Bits(0x3f80_0000)),
                    Set32(Member(1, 0x20), Zero),
                    Answer(0x0050_1c90, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_globals_paths() {
    Diff::new(entry!(0x005f_5880, component_queries::initialize_globals()))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Answer(0x005f_5840, &[Sample(0)]),
                    Answer(0x0046_1150, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 8),
                    Region(11, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(11)),
                    Set32(Member(11, 0), Bits(1)),
                    Set32(Member(11, 4), Zero),
                    Answer(0x005f_5840, &[Sample(0)]),
                    Answer(0x0046_1150, &[At(2)]),
                    Answer(0x005a_6150, &[Zero]),
                    Answer(0x005f_5930, &[Bits(1)]),
                    Answer(0x005a_60d0, &[Zero]),
                    Answer(0x006a_1b60, &[Sample(18)]),
                    Answer(0x005a_e3d0, &[Sample(19)]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 8),
                    Region(11, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 0), Bits(0x800)),
                    Set32(Member(2, 4), At(11)),
                    Set32(Member(11, 0), Bits(1)),
                    Set32(Member(11, 4), Zero),
                    Answer(0x005f_5840, &[Sample(0)]),
                    Answer(0x0046_1150, &[At(2)]),
                    Answer(0x005a_6150, &[Zero, Zero]),
                    Answer(0x005f_5930, &[Zero, Bits(1)]),
                    Answer(0x006a_1b60, &[Sample(7), Sample(18)]),
                    Answer(0x005a_e3d0, &[Sample(8), Sample(19)]),
                    Answer(0x005a_60d0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_form_invoke_rank_list_paths() {
    Diff::new(entry!(
        0x005f_c9d0,
        component_queries::tes_form_invoke_rank_list(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(0, 0x3c),
                Region(42, 0x10),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Set32(Member(0, 0x38), At(42)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0050_3210, &[Sample(5)]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(44)]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(0, 0x3c),
                Region(42, 0x10),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Set32(Member(0, 0x38), At(42)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(44)]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(0, 0x3c),
                Region(42, 0x10),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Set32(Member(0, 0x38), At(42)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x0050_3210, &[Sample(8)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(44)]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(11, 0xc),
                Region(10, 8),
                Region(26, 0xc),
                Region(0, 0x3c),
                Region(42, 0x10),
                Set32(Member(9, 4), At(10)),
                Set32(Member(9, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Set32(Member(10, 0), At(26)),
                Set32(Member(0, 0x38), At(42)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(12), Sample(27), Sample(44)]),
                Answer(
                    0x0040_48e0,
                    &[
                        Zero,
                        Bits(0x8000_0000),
                        Sample(18),
                        Zero,
                        Bits(0x8000),
                        Sample(33),
                    ],
                ),
                Answer(0x0048_56f0, &[Sample(20), Sample(35)]),
                Answer(0x0048_cee0, &[Zero, Zero]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(11, 0xc),
                Region(10, 8),
                Region(26, 0xc),
                Region(0, 0x3c),
                Region(42, 0x10),
                Set32(Member(9, 4), At(10)),
                Set32(Member(9, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Set32(Member(10, 0), At(26)),
                Set32(Member(0, 0x38), At(42)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(12), Sample(27), Sample(44)]),
                Answer(
                    0x0040_48e0,
                    &[
                        Zero,
                        Bits(0x8000_0000),
                        Sample(18),
                        Zero,
                        Bits(0x8000),
                        Sample(33),
                    ],
                ),
                Answer(0x0048_56f0, &[Sample(20), Sample(35), Sample(39)]),
                Answer(0x0048_cee0, &[Zero, Bits(0x0004_0000), Sample(37)]),
                Answer(0x0040_8da0, &[Sample(38)]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(9, 8),
                Region(11, 0xc),
                Region(10, 8),
                Region(26, 0xc),
                Region(0, 0x3c),
                Set32(Member(9, 4), At(10)),
                Set32(Member(9, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Set32(Member(10, 0), At(26)),
                Set32(Member(0, 0x38), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_bb70, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(6)]),
                Answer(0x005a_8080, &[At(9)]),
                Answer(0x0048_5910, &[Sample(12), Sample(27)]),
                Answer(
                    0x0040_48e0,
                    &[
                        Zero,
                        Bits(0x8000_0000),
                        Sample(18),
                        Zero,
                        Bits(0x8000),
                        Sample(33),
                    ],
                ),
                Answer(0x0048_56f0, &[Sample(20), Sample(35), Sample(39)]),
                Answer(0x0048_cee0, &[Zero, Bits(0x0004_0000), Sample(37)]),
                Answer(0x0040_8da0, &[Sample(38)]),
                Answer(0x0048_5680, &[Sample(45)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_simple_array_update_get_form_type_paths() {
    Diff::new(entry!(
        0x0060_3280,
        component_queries::bs_simple_array_update_get_form_type(Ptr, i32, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[Zero, Zero, Bits(0x10)]),
                Region(3, 8),
                Region(4, 8),
                Region(5, 0x24),
                Region(13, 0x24),
                Set32(Global(0x011c_3f2c), At(3)),
                Set32(Member(3, 4), At(4)),
                Set32(Member(4, 4), At(5)),
                Set32(Member(5, 0x20), At(13)),
                Set32(Member(13, 0x20), Zero),
                Answer(0x0040_1170, &[Zero, Bits(0x2a), Bits(0x2a), Bits(0x2a)]),
                Answer(0x004a_c110, &[Zero, Zero, Bits(2)]),
                Answer(0x005f_0cc0, &[Zero, Bits(0x1000_0000)]),
                Answer(0x0046_1580, &[Zero]),
                Answer(0x0076_b610, &[Bits(1), Zero]),
                Answer(0x0072_9970, &[Sample(32)]),
            ],
            &[
                Arguments(&[Zero, Zero, Bits(0x10)]),
                Region(3, 8),
                Region(4, 8),
                Set32(Global(0x011c_3f2c), At(3)),
                Set32(Member(3, 4), At(4)),
                Set32(Member(4, 4), Zero),
                Answer(0x0076_b610, &[Bits(1), Zero]),
                Answer(0x0072_9970, &[Sample(32)]),
            ],
            &[
                Arguments(&[Zero, Zero, Bits(0x10)]),
                Region(3, 8),
                Region(4, 8),
                Region(5, 0x24),
                Region(13, 0x24),
                Region(10, 0x24),
                Set32(Global(0x011c_3f2c), At(3)),
                Set32(Member(3, 4), At(4)),
                Set32(Member(4, 4), At(5)),
                Set32(Global(0x011d_ea3c), At(10)),
                Set32(Member(10, 0x20), Bits(0x0200_0000)),
                Set32(Member(5, 0x20), At(13)),
                Set32(Member(13, 0x20), Zero),
                Answer(
                    0x0040_1170,
                    &[Zero, Bits(0x0400_002a), Bits(0x2a), Bits(0x2a)],
                ),
                Answer(0x0076_b610, &[Bits(1), Zero]),
                Answer(0x004a_c110, &[Zero, Zero]),
                Answer(0x005f_0cc0, &[Zero, Zero]),
                Answer(0x007c_b2e0, &[Sample(25), Sample(30)]),
                Answer(0x0072_9970, &[Sample(32)]),
            ],
            &[
                Arguments(&[Zero, Zero, Bits(0x10)]),
                Region(3, 8),
                Region(4, 8),
                Region(5, 0x24),
                Region(10, 0x24),
                Region(13, 0x24),
                Set32(Global(0x011c_3f2c), At(3)),
                Set32(Member(3, 4), At(4)),
                Set32(Member(4, 4), At(5)),
                Set32(Global(0x011d_ea3c), At(10)),
                Set32(Member(10, 0x20), Bits(0x343d_0000)),
                Set32(Member(5, 0x20), At(13)),
                Set32(Member(13, 0x20), Zero),
                Answer(0x0040_1170, &[Zero, Bits(0x2a), Bits(0x2a), Bits(0x2a)]),
                Answer(0x004a_c110, &[Zero, Zero, Zero]),
                Answer(0x005f_0cc0, &[Zero, Zero, Zero]),
                Answer(0x0046_1580, &[Bits(0x80)]),
                Answer(0x0076_b610, &[Bits(1), Zero]),
                Answer(0x007c_b2e0, &[Sample(25)]),
                Answer(0x0072_9970, &[Sample(32)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_mask_paths() {
    Diff::new(entry!(
        0x0060_e6a0,
        component_queries::update_mask(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x61),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(3, 8),
                Region(17, 8),
                Region(0, 0x61),
                Set32(Member(3, 0), Bits(0x1000_0000)),
                Set32(Member(3, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Set32(Member(17, 4), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[At(3)]),
                Answer(0x0067_fdb0, &[Sample(5)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(3, 8),
                Region(6, 8),
                Region(7, 0x6c),
                Region(11, 8),
                Region(12, 0x6c),
                Region(17, 8),
                Region(0, 0x61),
                Set32(Member(3, 0), Bits(0x1000_0000)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0x68), Zero),
                Set32(Member(6, 4), At(11)),
                Set32(Member(11, 0), At(12)),
                Set32(Member(12, 0x68), Bits(1)),
                Set32(Member(11, 4), Zero),
                Set32(Member(3, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Set32(Member(17, 4), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[At(3)]),
                Answer(0x0067_fdb0, &[Sample(5)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x0040_7800, &[Sample(14)]),
                Answer(0x007b_3fa0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(3, 8),
                Region(6, 8),
                Region(7, 0x6c),
                Region(11, 8),
                Region(17, 8),
                Region(0, 0x61),
                Set32(Member(3, 0), Bits(0x1000_0000)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0x68), Zero),
                Set32(Member(6, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Set32(Member(11, 4), Zero),
                Set32(Member(3, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Set32(Member(17, 4), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[At(3)]),
                Answer(0x0067_fdb0, &[Sample(5)]),
                Answer(0x0071_7e50, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_0000)]),
                Region(3, 8),
                Region(6, 8),
                Region(7, 0x6c),
                Region(11, 8),
                Region(17, 8),
                Region(0, 0x61),
                Set32(Member(3, 0), Bits(0x1000_0000)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0x68), Zero),
                Set32(Member(6, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Set32(Member(11, 4), Zero),
                Set32(Member(3, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Set32(Member(17, 4), Zero),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[At(3)]),
                Answer(0x0067_fdb0, &[Sample(5)]),
                Answer(0x0071_7e50, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_0000)]),
                Region(3, 8),
                Region(6, 8),
                Region(7, 0x6c),
                Region(11, 8),
                Region(17, 8),
                Region(0, 0x61),
                Set32(Member(3, 0), Bits(0x1000_0000)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0x68), Zero),
                Set32(Member(6, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Set32(Member(11, 4), Zero),
                Set32(Member(3, 4), At(17)),
                Set32(Member(17, 0), Zero),
                Set32(Member(17, 4), Zero),
                Set32(Member(0, 0x5c), Bits(0x8000)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x005d_43c0, &[At(3)]),
                Answer(0x0067_fdb0, &[Sample(5)]),
                Answer(0x0071_7e50, &[At(6)]),
                Answer(0x005a_9d00, &[Sample(34)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_buffer_call_paths() {
    Diff::new(entry!(
        0x0060_e7c0,
        component_queries::invoke_buffer_call(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0056_21f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_initialize_paths() {
    Diff::new(entry!(
        0x0061_0c70,
        component_queries::tesrace_initialize(Ptr, i32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(2), Zero])],
            &[Arguments(&[At(0), Bits(4), Bits(0x2000)]), Region(0, 0x510)],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x500),
                Set32(Global(0x011c_b298), Sample(3)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x504),
                Set32(Global(0x011c_b29c), Sample(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_query_hair_list_paths() {
    Diff::new(entry!(0x0061_37b0, component_queries::tesrace_query_hair_list(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0045_bb80, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 0x10),
                    Region(5, 4),
                    Region(6, 0x10),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), At(6)),
                    Set32(Member(6, 0xc), Zero),
                    Answer(0x0045_bb80, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 4),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0045_bb80, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_update_hair_list_paths() {
    Diff::new(entry!(
        0x0061_3810,
        component_queries::tesrace_update_hair_list(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0061_37b0, &[Zero]),
                Answer(0x0045_bb80, &[Sample(4)]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0061_37b0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_query_eye_list_paths() {
    Diff::new(entry!(0x0061_38b0, component_queries::tesrace_query_eye_list(Ptr, u32) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0050_3650, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 0x10),
                    Region(5, 4),
                    Region(6, 0x10),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), At(6)),
                    Set32(Member(6, 0xc), Zero),
                    Answer(0x0050_3650, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 0x10),
                    Region(5, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0050_3650, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_update_eye_list_paths() {
    Diff::new(entry!(
        0x0061_3910,
        component_queries::tesrace_update_eye_list(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0061_38b0, &[Zero]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0090_5820, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0061_38b0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_get_ptr_paths() {
    Diff::new(entry!(0x0061_3970, component_queries::tesrace_get_ptr(Ptr, i32, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)])],
                &[Arguments(&[Sample(0), Sample(1), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_get_ptr_2_paths() {
    Diff::new(entry!(0x0061_3a20, component_queries::tesrace_get_ptr_2(Ptr, i32, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)])],
                &[Arguments(&[Sample(0), Sample(1), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_get_ptr_3_paths() {
    Diff::new(entry!(0x0061_3b20, component_queries::tesrace_get_ptr_3(Ptr, i32, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)])],
                &[Arguments(&[Sample(0), Sample(1), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_set_sound_file_paths() {
    Diff::new(entry!(
        0x0061_3b60,
        component_queries::tesrace_set_sound_file(Ptr, i32, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Zero, Sample(3)]),
                Answer(0x0048_9100, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Zero, Bits(0x8000_0000), Sample(3)])],
            &[Arguments(&[Sample(0), Zero, Bits(0x4000_0000), Sample(3)])],
            &[Arguments(&[Sample(0), Bits(0x8000_0000), Zero, Sample(3)])],
            &[Arguments(&[Sample(0), Bits(3), Zero, Sample(3)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_get_limit_paths() {
    Diff::new(entry!(0x0061_3bb0, component_queries::tesrace_get_limit(Ptr, i32, i32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero, Zero])],
                &[Arguments(&[Sample(0), Bits(0x8000_0000), Zero])],
                &[Arguments(&[Sample(0), Bits(0x4000_0000), Zero])],
                &[Arguments(&[Sample(0), Zero, Bits(0x8000_0000)])],
                &[Arguments(&[Sample(0), Zero, Bits(0x4000_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesrace_invoke_set_texture_name_paths() {
    Diff::new(entry!(
        0x0061_3c00,
        component_queries::tesrace_invoke_set_texture_name(Ptr, i32, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Zero, Sample(3)]),
                Answer(0x0048_9100, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Bits(0x8000_0000), Zero, Sample(3)])],
            &[Arguments(&[Sample(0), Bits(0x4000_0000), Zero, Sample(3)])],
            &[Arguments(&[Sample(0), Zero, Bits(0x8000_0000), Sample(3)])],
            &[Arguments(&[Sample(0), Zero, Bits(0x4000_0000), Sample(3)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesrace_test_get_sex_paths() {
    Diff::new(
        entry!(0x0061_4640, component_queries::tesrace_test_get_sex(Ptr, u32, u32, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Bits(0x4000_0000)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Bits(0xc000_0000)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Zero]),
                Answer(0x0048_cee0, &[Zero, Bits(1)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9)]),
                Answer(0x0040_6d50, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Zero]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Bits(0x8000_0000), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Region(11, 0x24),
                Set32(Global(0x011d_ea3c), At(11)),
                Set32(Member(11, 0x20), Bits(0x10)),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Zero, Bits(0x4000_0000)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9)]),
                Answer(0x0040_6d50, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1000_0000), Sample(2), Sample(3)]),
                Region(11, 0x24),
                Set32(Global(0x011d_ea3c), At(11)),
                Set32(Member(11, 0x20), Bits(0x1000_0000)),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Zero, Bits(0x4000_0000)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(13)]),
                Answer(0x0040_6d50, &[Sample(10)]),
                Answer(0x00ec_6e30, &[Bits(1)]),
                Answer(0x0040_ab30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1000_0000), Sample(2), Sample(3)]),
                Region(11, 0x24),
                Set32(Global(0x011d_ea3c), At(11)),
                Set32(Member(11, 0x20), Bits(0x1000_0000)),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Bits(0x8000_0000), Bits(0x4000_0000)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(13)]),
                Answer(0x0040_6d50, &[Sample(10)]),
                Answer(0x00ec_6e30, &[Bits(1)]),
                Answer(0x0040_ab30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1000_0000), Sample(2), Sample(3)]),
                Region(11, 0x24),
                Set32(Global(0x011d_ea3c), At(11)),
                Set32(Member(11, 0x20), Bits(0x1000_0000)),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Bits(0x8000_0000), Bits(0x4000_0000)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(13)]),
                Answer(0x0040_6d50, &[Sample(10)]),
                Answer(0x00ec_6e30, &[Zero]),
                Answer(0x0040_ab30, &[Bits(0x8000)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1000_0000), Sample(2), Sample(3)]),
                Region(11, 0x24),
                Region(15, 4),
                Set32(Global(0x011d_ea3c), At(11)),
                Set32(Member(11, 0x20), Bits(0x1000_0000)),
                Answer(0x0061_5300, &[Bits(2)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_cee0, &[Bits(0x8000_0000), Bits(0x4000_0000)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(13)]),
                Answer(0x0040_6d50, &[Sample(10), Sample(17), Sample(18)]),
                Answer(0x00ec_6e30, &[Bits(0x8000_0000)]),
                Answer(0x0040_ab30, &[At(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_race_get_body_mod_texture_file_name_paths() {
    Diff::new(entry!(0x0061_48f0, component_queries::tes_race_get_body_mod_texture_file_name(Ptr, u32, Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]), Answer(0x0060_44c0, &[Bits(1), Zero]), Answer(0x0048_4ee0, &[Zero])], &[Arguments(&[Sample(0), Zero, Sample(2), Sample(3)]), Answer(0x0060_44c0, &[Zero]), Answer(0x0048_4ee0, &[Zero])], &[Arguments(&[Sample(0), Bits(0x0020_0000), Sample(2), Sample(3)]), Answer(0x0060_44c0, &[Bits(0x0004_0000), Bits(0x0020_0000), Bits(1), Bits(0x0020_0000), Bits(1), Zero]), Answer(0x0048_4ee0, &[Zero])], &[Arguments(&[Sample(0), Bits(0x0020_0000), Sample(2), Sample(3)]), Answer(0x0060_44c0, &[Bits(0x0004_0000), Bits(0x0020_0000), Bits(1), Bits(0x0020_0000), Bits(1), Bits(0x8000_0000), Zero]), Answer(0x0048_4ee0, &[Bits(1)]), Answer(0x0089_1170, &[Sample(12)]), Answer(0x0045_64f0, &[Zero]), Answer(0x0040_6d00, &[Sample(15)])], &[Arguments(&[Sample(0), Bits(0x0020_0000), Sample(2), Sample(3)]), Answer(0x0060_44c0, &[Bits(0x0004_0000), Bits(0x0020_0000), Bits(1), Bits(0x0020_0000), Bits(1), Bits(0x8000_0000), Zero]), Answer(0x0048_4ee0, &[Bits(1)]), Answer(0x0089_1170, &[Sample(12), Sample(14)]), Answer(0x0045_64f0, &[Bits(0x4000_0000)]), Answer(0x0040_6d00, &[Sample(15)])]], false).run().assert_same();
}

#[test]
fn get_step_paths() {
    Diff::new(entry!(0x0061_5300, component_queries::get_step(i32) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x8000_0000)])],
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(4)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_f64_paths() {
    Diff::new(entry!(0x0061_55c0, component_queries::get_f64(Ptr, i32) -> f64))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x48)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x4c)],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_reputation_query_in_order_paths() {
    Diff::new(
        entry!(0x0061_6950, component_queries::tes_reputation_query_in_order(Ptr, i32) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(4, 4),
                Region(8, 4),
                Region(12, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(8, 0), Zero),
                Set32(Member(12, 0), Zero),
                Answer(0x0061_6a20, &[Bits(0x8000_4802)]),
                Answer(0x0040_3e20, &[At(4), At(8), At(12)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x81)]),
                Region(4, 4),
                Region(8, 4),
                Region(12, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(8, 0), Zero),
                Set32(Member(12, 0), Zero),
                Answer(0x0061_6a40, &[Bits(0x8000_4802)]),
                Answer(0x0040_3e20, &[At(4), At(8), At(12)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x81)]),
                Region(4, 4),
                Region(6, 4),
                Region(8, 4),
                Region(10, 4),
                Region(12, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(6, 0), Zero),
                Set32(Member(8, 0), Zero),
                Set32(Member(10, 0), Zero),
                Set32(Member(12, 0), Zero),
                Answer(0x0061_6a40, &[Bits(0x4802)]),
                Answer(0x0040_3e20, &[At(4), At(6), At(8), At(10), At(12)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(4, 4),
                Region(6, 4),
                Set32(Member(4, 0), Bits(0xbf80_0000)),
                Set32(Member(6, 0), Zero),
                Answer(0x0061_6a40, &[Bits(0x80be_0300)]),
                Answer(0x0040_3e20, &[At(4), At(6)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(4, 4),
                Region(8, 4),
                Region(10, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(8, 0), Bits(0xbf80_0000)),
                Set32(Member(10, 0), Zero),
                Answer(0x0061_6a40, &[Bits(0x8000_0001)]),
                Answer(0x0040_3e20, &[At(4), At(8), At(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn gameplayformulas_update_float_pair_paths() {
    Diff::new(entry!(
        0x0064_82f0,
        component_queries::gameplayformulas_update_float_pair(
            Ptr, Ptr, f32, f32, u32, bool, f32, f32, f32, bool
        )
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Bits(1),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(1),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(0x0040_3e20, &[At(12), At(14), At(18), At(20)]),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(2),
                    Bits(1),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(1),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(0x0040_3e20, &[At(12), At(14), At(18), At(20)]),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Zero,
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(1),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(0x0040_3e20, &[At(12), At(14), At(18), At(20)]),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Zero,
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(23, 4),
                Region(25, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[At(12), At(14), At(18), At(20), At(23), At(25)],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(27, 4),
                Region(29, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[At(12), At(14), At(18), At(20), At(27), At(29)],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(4),
                    Zero,
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(0x20),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(39, 4),
                Region(41, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[At(12), At(14), At(18), At(20), At(39), At(41)],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(4),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(0x20),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(39, 4),
                Region(41, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[At(12), At(14), At(18), At(20), At(39), At(41)],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(4),
                    Zero,
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(31, 4),
                Region(33, 4),
                Region(35, 4),
                Region(37, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[
                        At(12),
                        At(14),
                        At(18),
                        At(20),
                        At(31),
                        At(33),
                        At(35),
                        At(37),
                    ],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(5),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(0x80),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(51, 4),
                Region(53, 4),
                Region(55, 4),
                Region(57, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[
                        At(12),
                        At(14),
                        At(18),
                        At(20),
                        At(51),
                        At(53),
                        At(55),
                        At(57),
                    ],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(5),
                    Zero,
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Bits(0x80),
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(51, 4),
                Region(53, 4),
                Region(55, 4),
                Region(57, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[
                        At(12),
                        At(14),
                        At(18),
                        At(20),
                        At(51),
                        At(53),
                        At(55),
                        At(57),
                    ],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(5),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(43, 4),
                Region(45, 4),
                Region(47, 4),
                Region(49, 4),
                Region(55, 4),
                Region(57, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[
                        At(12),
                        At(14),
                        At(18),
                        At(20),
                        At(43),
                        At(45),
                        At(47),
                        At(49),
                        At(55),
                        At(57),
                    ],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(3),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Region(55, 4),
                Region(57, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(
                    0x0040_3e20,
                    &[At(12), At(14), At(18), At(20), At(55), At(57)],
                ),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    At(1),
                    Sample(2),
                    Sample(3),
                    Bits(0x8000_0003),
                    Bits(0x80),
                    Sample(6),
                    Sample(7),
                    Sample(8),
                    Zero,
                ]),
                Region(12, 4),
                Region(14, 4),
                Region(0, 4),
                Region(18, 4),
                Region(20, 4),
                Region(1, 4),
                Set32(Global(0x0101_2070), Sample(10)),
                Set32(Global(0x0101_2074), Sample(11)),
                Answer(0x0040_3e20, &[At(12), At(14), At(18), At(20)]),
                Answer(0x004d_d130, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_first_paths() {
    Diff::new(entry!(0x0066_de80, component_queries::get_first(i32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x4000_0000)])],
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(7)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn actor_value_info_by_index_paths() {
    Diff::new(entry!(0x0066_e920, component_queries::actor_value_info_by_index(i32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x7ff8_a78c)])],
                &[Arguments(&[Bits(0xfff8_a78c)])],
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_61cc), Sample(1))],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn experiencepoints_query_stride_paths() {
    Diff::new(
        entry!(0x0067_0670, component_queries::experiencepoints_query_stride(i32, u32, i32) -> i32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero, Zero])],
            &[
                Arguments(&[Bits(1), At(1), Bits(3)]),
                Region(1, 0x10),
                Region(4, 4),
                Region(7, 4),
                Region(12, 4),
                Region(17, 4),
                Set32(Member(4, 0), Zero),
                Set32(Member(12, 0), Bits(0x4000_0000)),
                Set32(Member(17, 0), Zero),
                Answer(0x0043_d4d0, &[At(4), At(7), At(12), At(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_release_paths() {
    Diff::new(entry!(
        0x0086_3db0,
        component_queries::tessaveloadgame_release(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 8),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 0xc), Bits(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_update_offset_paths() {
    Diff::new(entry!(0x0046_2dc0, component_queries::tesdatahandler_update_offset(Ptr, Ptr, u32, Ptr, u32) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0xc), Set32(Member(0,8),Bits(0x00ff_3d00)), Answer(0x00ff_3d00, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn bgs_constructible_object_construct_paths() {
    Diff::new(
        entry!(0x004f_93b0, component_queries::bgs_constructible_object_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa0),
            Answer(0x0051_a6a0, &[Sample(1)]),
            Answer(0x004f_15a0, &[Sample(12)]),
            Answer(0x004f_9570, &[Sample(13)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_constructible_object_destruct_paths() {
    Diff::new(entry!(
        0x004f_94b0,
        component_queries::bgs_constructible_object_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa0),
            Answer(0x0048_3710, &[Sample(11)]),
            Answer(0x0051_a840, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_2_paths() {
    Diff::new(entry!(0x004f_e310, component_queries::destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Answer(0x0052_d240, &[Sample(3)]),
                Answer(0x0048_a490, &[Sample(4)]),
                Answer(0x0050_e9f0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn component_destructors_destruct_paths() {
    Diff::new(entry!(
        0x0050_c870,
        component_queries::component_destructors_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x98),
            Answer(0x0047_5380, &[Sample(10)]),
            Answer(0x0048_e7d0, &[Sample(11)]),
            Answer(0x0048_eaf0, &[Sample(12)]),
            Answer(0x0047_a1a0, &[Sample(13)]),
            Answer(0x0040_2c40, &[Sample(14)]),
            Answer(0x0048_a490, &[Sample(15)]),
            Answer(0x0059_1300, &[Sample(16)]),
            Answer(0x0050_f740, &[Sample(17)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_arma_construct_paths() {
    Diff::new(entry!(0x0051_1e40, component_queries::tes_object_arma_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x170),
                Answer(0x0051_29f0, &[Sample(1)]),
                Answer(0x004f_15a0, &[Sample(15)]),
                Answer(0x0051_2010, &[Sample(16)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_arma_destruct_paths() {
    Diff::new(entry!(
        0x0051_1f60,
        component_queries::tes_object_arma_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x170),
            Answer(0x0051_2bd0, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn component_destructors_destruct_2_paths() {
    Diff::new(entry!(
        0x0051_2bd0,
        component_queries::component_destructors_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x170),
            Answer(0x0047_b520, &[Sample(14)]),
            Answer(0x0047_4d40, &[Sample(15)]),
            Answer(0x0047_b880, &[Sample(16)]),
            Answer(0x0047_5380, &[Sample(17)]),
            Answer(0x0048_0400, &[Sample(18)]),
            Answer(0x0048_7200, &[Sample(19)]),
            Answer(0x0048_eaf0, &[Sample(20)]),
            Answer(0x0048_e7d0, &[Sample(21)]),
            Answer(0x0059_1300, &[Sample(22)]),
            Answer(0x0050_e9f0, &[Sample(23)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn component_destructors_destruct_3_paths() {
    Diff::new(entry!(
        0x0051_46d0,
        component_queries::component_destructors_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xb8),
            Answer(0x0047_b520, &[Sample(13)]),
            Answer(0x0047_a1a0, &[Sample(14)]),
            Answer(0x0047_5380, &[Sample(15)]),
            Answer(0x0048_eaf0, &[Sample(16)]),
            Answer(0x0048_e7d0, &[Sample(17)]),
            Answer(0x0040_2c40, &[Sample(18)]),
            Answer(0x0048_a490, &[Sample(19)]),
            Answer(0x0059_1300, &[Sample(20)]),
            Answer(0x0050_e9f0, &[Sample(21)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destructor_vtables_destruct_paths() {
    Diff::new(entry!(
        0x0051_55b0,
        component_queries::destructor_vtables_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x150),
            Answer(0x0047_5380, &[Sample(10)]),
            Answer(0x0048_0400, &[Sample(11)]),
            Answer(0x0048_eaf0, &[Sample(12)]),
            Answer(0x0048_e7d0, &[Sample(13)]),
            Answer(0x0059_1300, &[Sample(14)]),
            Answer(0x0050_e9f0, &[Sample(15)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destructor_vtables_00519_e70_destruct_paths() {
    Diff::new(entry!(
        0x0051_9e70,
        component_queries::destructor_vtables_00519_e70_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa8),
            Answer(0x0048_3710, &[Sample(12)]),
            Answer(0x0047_b520, &[Sample(13)]),
            Answer(0x0047_a1a0, &[Sample(14)]),
            Answer(0x0047_5380, &[Sample(15)]),
            Answer(0x0048_eaf0, &[Sample(16)]),
            Answer(0x0048_e7d0, &[Sample(17)]),
            Answer(0x0040_2c40, &[Sample(18)]),
            Answer(0x0048_a490, &[Sample(19)]),
            Answer(0x0059_1300, &[Sample(20)]),
            Answer(0x0050_e9f0, &[Sample(21)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destructor_vtables_0051_a840_destruct_paths() {
    Diff::new(entry!(
        0x0051_a840,
        component_queries::destructor_vtables_0051_a840_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa0),
            Answer(0x0048_3710, &[Sample(11)]),
            Answer(0x0047_b520, &[Sample(12)]),
            Answer(0x0047_a1a0, &[Sample(13)]),
            Answer(0x0047_5380, &[Sample(14)]),
            Answer(0x0048_eaf0, &[Sample(15)]),
            Answer(0x0048_e7d0, &[Sample(16)]),
            Answer(0x0040_2c40, &[Sample(17)]),
            Answer(0x0048_a490, &[Sample(18)]),
            Answer(0x0059_1300, &[Sample(19)]),
            Answer(0x0050_e9f0, &[Sample(20)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_3_paths() {
    Diff::new(entry!(0x0051_b200, component_queries::destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Answer(0x0048_3710, &[Sample(3)]),
                Answer(0x0048_a490, &[Sample(4)]),
                Answer(0x0050_e9f0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_destructible_object_form_queue_files_paths() {
    Diff::new(entry!(
        0x0047_7640,
        component_queries::bgs_destructible_object_form_queue_files(Ptr, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(4, 5),
                Set32(Member(0, 4), At(4)),
                Set8(Member(4, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(4, 0xc),
                Region(6, 8),
                Region(7, 0x18),
                Region(12, 0x68),
                Region(14, 0x1c),
                Region(16, 0x18),
                Set32(Member(0, 4), At(4)),
                Set8(Member(4, 4), Bits(2)),
                Set32(Member(4, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0x14), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(10)),
                Set32(Member(7, 8), At(12)),
                Set32(Member(7, 0xc), At(14)),
                Set32(Member(6, 4), At(16)),
                Set32(Member(16, 0x14), Zero),
                Set32(Member(16, 8), Zero),
                Set32(Member(16, 0xc), Zero),
                Answer(0x0045_c6b0, &[Sample(9)]),
                Answer(0x0044_3d30, &[Sample(11)]),
                SlotAt(Member(12, 0x64), 128, 0x10, &[Sample(13)]),
                SlotAt(Member(14, 0x18), 129, 0x10, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdestructibleobjectform_invoke_get_extra_list_paths() {
    Diff::new(entry!(
        0x0047_7d10,
        component_queries::bgsdestructibleobjectform_invoke_get_extra_list(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0045_2370, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Bits(1)),
                Set32(Global(0x0101_a6b4), Bits(0x8010_0000)),
                Set32(Global(0x011d_df38), Sample(17)),
                Set32(Global(0x011d_ea10), Sample(22)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x7f80_4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Bits(1)]),
                Answer(0x0048_4650, &[Sample(11)]),
                Answer(0x0042_e250, &[Bits(1)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Bits(1), Zero]),
                Answer(0x0046_23f0, &[Sample(18), Sample(20)]),
                Slot(0, 0x1cc, &[Sample(19)]),
                Answer(0x008d_6f30, &[Sample(21)]),
                Answer(0x0045_1ef0, &[Sample(23)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x3780_9200)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Global(0x011d_df38), Sample(17)),
                Set32(Global(0x011d_ea10), Sample(22)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Bits(1)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Bits(1), Zero]),
                Answer(0x0046_23f0, &[Sample(18), Sample(20)]),
                Slot(0, 0x1cc, &[Sample(19)]),
                Answer(0x008d_6f30, &[Sample(21)]),
                Answer(0x0045_1ef0, &[Sample(23)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Zero]),
                Slot(0, 0x1d0, &[Bits(1)]),
                Answer(0x0043_fcd0, &[Sample(31)]),
                Answer(0x0047_6ec0, &[Sample(32)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Bits(0x2000)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Global(0x011d_df38), Sample(17)),
                Set32(Global(0x011d_ea10), Sample(22)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Bits(0x2000)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Bits(0x8000), Bits(0x8000_0000), Zero]),
                Answer(0x0046_23f0, &[Sample(18), Sample(20)]),
                Slot(0, 0x1cc, &[Sample(19)]),
                Answer(0x008d_6f30, &[Sample(21)]),
                Answer(0x0045_1ef0, &[Sample(23)]),
                Answer(0x00c6_a270, &[Sample(29)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(25, 4),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Global(0x011d_df38), Sample(17)),
                Set32(Global(0x011d_ea10), Sample(22)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Bits(0x2000)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Bits(0x8000), Bits(0x8000_0000), At(25)]),
                Answer(0x0046_23f0, &[Sample(18), Sample(20)]),
                Slot(0, 0x1cc, &[Sample(19)]),
                Answer(0x008d_6f30, &[Sample(21)]),
                Answer(0x0045_1ef0, &[Sample(23)]),
                Slot(25, 0xc, &[Zero]),
                Answer(0x00c6_a270, &[Sample(29)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(25, 4),
                Region(26, 4),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Global(0x011d_df38), Sample(17)),
                Set32(Global(0x011d_ea10), Sample(22)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12), Sample(14)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Bits(0x2000)]),
                Answer(0x0042_e280, &[Sample(15)]),
                Slot(0, 0x1d0, &[Bits(0x8000), Bits(0x8000_0000), At(25)]),
                Answer(0x0046_23f0, &[Sample(18), Sample(20)]),
                Slot(0, 0x1cc, &[Sample(19)]),
                Answer(0x008d_6f30, &[Sample(21)]),
                Answer(0x0045_1ef0, &[Sample(23)]),
                Slot(25, 0xc, &[At(26)]),
                Slot(26, 0x10, &[Bits(1)]),
                Answer(0x0047_6ab0, &[Sample(28)]),
                Answer(0x00c6_a270, &[Sample(29)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Zero]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0xb780_9200)),
                Set32(Member(0, 8), Bits(0x800)),
                Set32(Global(0x011f_1958), Sample(36)),
                Answer(0x0045_2370, &[Bits(4)]),
                Answer(0x0047_5400, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8), Sample(12)]),
                Answer(0x0041_b6b0, &[Bits(0x4248)]),
                Answer(0x0041_b7c0, &[Sample(9)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0042_e250, &[Zero]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0057_3f40, &[Sample(34)]),
                Answer(0x0040_5430, &[Sample(35)]),
                Answer(0x0082_5c00, &[Sample(37)]),
                Answer(0x009a_51e0, &[Sample(38)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_get_icon_ov2_paths() {
    Diff::new(
        entry!(0x0048_1190, component_queries::tes_biped_model_form_get_icon_ov2(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x50),
                Answer(0x0048_cee0, &[Zero]),
                SlotAt(Member(0, 0x4c), 128, 0x14, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x50),
                Answer(0x0048_cee0, &[Bits(8)]),
                SlotAt(Member(0, 0x4c), 128, 0x14, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x50),
                Answer(0x0048_cee0, &[Zero]),
                SlotAt(Member(0, 0x4c), 128, 0x14, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_get_biped_model_paths() {
    Diff::new(entry!(0x0048_11e0, component_queries::tes_biped_model_form_get_biped_model(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x10), Answer(0x0048_cee0, &[Zero]), SlotAt(Member(0,0xc),128,0x14, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,0x10), Answer(0x0048_cee0, &[Bits(0x8000_0000)]), SlotAt(Member(0,0xc),128,0x14, &[Sample(3)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x10), Answer(0x0048_cee0, &[Zero]), SlotAt(Member(0,0xc),128,0x14, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn tes_leveled_list_load_game_paths() {
    Diff::new(entry!(
        0x0048_8d70,
        component_queries::tes_leveled_list_load_game(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(0x2000_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x10)]),
                Answer(0x0048_7980, &[Sample(6)]),
                Answer(0x0086_4a60, &[Bits(1)]),
                Answer(0x0086_48a0, &[Sample(8)]),
                Answer(0x0048_39c0, &[Zero]),
                Answer(0x0086_4980, &[Sample(10), Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x10)]),
                Answer(0x0086_4a60, &[Bits(1)]),
                Answer(0x0086_48a0, &[Sample(8)]),
                Answer(0x0048_39c0, &[Zero]),
                Answer(0x0086_4980, &[Sample(10), Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x10)]),
                Answer(0x0086_4a60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x8000_0000)),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x10)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_48a0, &[Sample(8), Sample(20)]),
                Answer(0x0048_39c0, &[Bits(0x8000_0000), Bits(1)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(22),
                        Sample(23),
                        Sample(24),
                    ],
                ),
                Slot(1, 4, &[Sample(18), Sample(28)]),
                Answer(0x0048_7a00, &[Sample(19), Sample(29)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Global(0x0101_a6b0), Bits(0x80)),
                Set32(Global(0x0101_a6b4), Bits(0x9008_0000)),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x10)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0086_48a0, &[Sample(8), Sample(20)]),
                Answer(0x0048_39c0, &[Bits(0x8000_0000), Bits(1)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(22),
                        Sample(23),
                        Sample(24),
                    ],
                ),
                Answer(0x0040_1000, &[Zero, Bits(1)]),
                Answer(0x0040_eb90, &[Sample(17), Sample(27)]),
                Slot(1, 4, &[Sample(18), Sample(28)]),
                Answer(0x0048_7a00, &[Sample(19), Sample(29)]),
                Answer(0x0040_e690, &[Sample(26)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_get_model_paths() {
    Diff::new(entry!(0x0048_95b0, component_queries::tes_model_get_model(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Answer(0x00ec_43fb, &[At(3)]),
                    Slot(3, 0x14, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Answer(0x00ec_43fb, &[Zero, Sample(2)]),
                    Answer(0x0048_1010, &[At(3)]),
                    Slot(3, 0x14, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Zero, Sample(2)]),
                    Answer(0x0048_1010, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_item_health_paths() {
    Diff::new(
        entry!(0x004b_cdb0, component_queries::item_change_get_item_health(Ptr, bool) -> f32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Global(0x0101_2054), Sample(4)),
                Answer(0x0048_72e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x004b_da70, &[Sample(7)]),
                Answer(0x004b_cf00, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0), Zero),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Zero),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x0041_86f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Global(0x0101_a6b0), Zero),
                Set32(Global(0x0101_a6b4), Bits(0x0010_0100)),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x0041_86f0, &[Bits(0x8055_4e01)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Global(0x0101_a6b0), Bits(8)),
                Set32(Global(0x0101_a6b4), Bits(0x8000_0080)),
                Set32(Global(0x0101_6410), Sample(14)),
                Set32(Global(0x0101_7a40), Sample(16)),
                Set32(Global(0x0101_7a44), Sample(17)),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x0041_86f0, &[Bits(0x8002)]),
                Answer(0x0040_ebd0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x20)]),
                Region(0, 0xc),
                Region(3, 4),
                Region(9, 4),
                Set32(Member(0, 0), At(9)),
                Set32(Member(9, 0), Zero),
                Set32(Global(0x0101_6410), Sample(14)),
                Answer(0x0048_72e0, &[At(3)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(3, 0x10, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn inventory_changes_get_inventory_changes_paths() {
    Diff::new(
        entry!(0x004b_f220, component_queries::inventory_changes_get_inventory_changes(u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0xfc, &[Bits(1)]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0xfc, &[Zero]),
                Answer(0x005d_43c0, &[Sample(3), Sample(8)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0041_9650, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0xfc, &[Bits(1)]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0xfc, &[Bits(1)]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(8)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x004b_efb0, &[Sample(7)]),
                Answer(0x0041_9650, &[Sample(9)]),
                Answer(0x0040_4ee0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_acti_init_item_paths() {
    Diff::new(entry!(
        0x0051_0770,
        component_queries::tes_object_acti_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x84), Bits(2)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0048_4e60, &[Sample(23), Sample(31), Sample(39)]),
                Answer(0x0048_5d50, &[Sample(24), Sample(32), Sample(40)]),
                Answer(0x0048_39c0, &[Sample(25), Sample(33), Sample(41)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1), Bits(2)]),
                Slot(0, 0x130, &[Sample(28)]),
                Answer(0x005b_5e40, &[Sample(29)]),
                Answer(0x004f_edc0, &[Bits(1)]),
                Answer(0x0048_4ab0, &[Sample(46)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Set32(Member(0, 0x74), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x84), Bits(2)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0047_8be0, &[Sample(3)]),
                Answer(0x0048_aa80, &[Sample(4)]),
                Answer(0x0048_4e60, &[Sample(23), Sample(31), Sample(39)]),
                Answer(0x0048_5d50, &[Sample(24), Sample(32), Sample(40)]),
                Answer(0x0048_39c0, &[Sample(25), Sample(33), Sample(41)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1), Zero]),
                Slot(0, 0x130, &[Sample(28), Sample(44)]),
                Answer(0x005b_5e40, &[Sample(29), Sample(45)]),
                Answer(0x0048_4ab0, &[Sample(46)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_clot_init_item_paths() {
    Diff::new(entry!(
        0x0051_56d0,
        component_queries::tes_object_clot_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(5)]),
                Answer(0x0048_3210, &[Sample(6)]),
                Answer(0x0047_8be0, &[Sample(7)]),
                Answer(0x0048_0750, &[Sample(8)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Slot(0, 0x130, &[Sample(3)]),
                Answer(0x005b_5e40, &[Sample(4)]),
                Answer(0x0048_cd90, &[Sample(5)]),
                Answer(0x0048_3210, &[Sample(6)]),
                Answer(0x0047_8be0, &[Sample(7)]),
                Answer(0x0048_0750, &[Sample(8)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cont_init_item_paths() {
    Diff::new(entry!(
        0x0051_6370,
        component_queries::tes_object_cont_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Set32(Member(0, 0x90), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7)]),
                Answer(0x0048_5d50, &[Sample(8)]),
                Answer(0x0048_39c0, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(12)]),
                Answer(0x005b_5e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7)]),
                Answer(0x0048_5d50, &[Sample(8)]),
                Answer(0x0048_39c0, &[Sample(9)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Set32(Member(0, 0x90), Bits(0x0010_0000)),
                Set32(Member(0, 0x94), Bits(0x1000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7), Sample(15), Sample(22)]),
                Answer(0x0048_5d50, &[Sample(8), Sample(16), Sample(23)]),
                Answer(0x0048_39c0, &[Sample(9), Sample(17), Sample(24)]),
                Answer(0x00ec_43fb, &[Zero, Zero, Bits(0x1000)]),
                Slot(0, 0x130, &[Sample(12), Sample(19)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Set32(Member(0, 0x90), Bits(0x0010_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7), Sample(15)]),
                Answer(0x0048_5d50, &[Sample(8), Sample(16)]),
                Answer(0x0048_39c0, &[Sample(9), Sample(17)]),
                Answer(0x00ec_43fb, &[Zero, Bits(0x2000_0000)]),
                Slot(0, 0x130, &[Sample(12)]),
                Answer(0x005b_5e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Set32(Member(0, 0x90), Bits(0x0010_0000)),
                Set32(Member(0, 0x94), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7), Sample(15)]),
                Answer(0x0048_5d50, &[Sample(8), Sample(16)]),
                Answer(0x0048_39c0, &[Sample(9), Sample(17)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
                Slot(0, 0x130, &[Sample(12), Sample(19)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x8c), Bits(0x1000_0000)),
                Set32(Member(0, 0x90), Bits(0x0010_0000)),
                Set32(Member(0, 0x94), Bits(0x0002_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_1bb0, &[Sample(3)]),
                Answer(0x0047_8be0, &[Sample(4)]),
                Answer(0x0048_aa80, &[Sample(5)]),
                Answer(0x0048_4e60, &[Sample(7), Sample(15), Sample(22)]),
                Answer(0x0048_5d50, &[Sample(8), Sample(16), Sample(23)]),
                Answer(0x0048_39c0, &[Sample(9), Sample(17), Sample(24)]),
                Answer(0x00ec_43fb, &[Zero, Zero, Zero]),
                Slot(0, 0x130, &[Sample(12), Sample(19), Sample(26)]),
                Answer(0x005b_5e40, &[Sample(13), Sample(20), Sample(27)]),
                Answer(0x0048_4ab0, &[Sample(28)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn cnam_test_memcmp_paths() {
    Diff::new(entry!(0x0051_c220, component_queries::cnam_test_memcmp(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0051_c330, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0051_c330, &[Zero]),
                    Answer(0x0065_8930, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(2, 0x64),
                    Region(0, 0x64),
                    Region(8, 4),
                    Region(9, 4),
                    Set32(Member(0, 0x60), At(8)),
                    Set32(Member(2, 0x60), At(9)),
                    Set32(Member(8, 0), Bits(1)),
                    Set32(Member(9, 0), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0051_c330, &[Zero]),
                    Answer(0x0065_8930, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0051_c330, &[Zero]),
                    Answer(0x0065_8930, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(2, 0x64),
                    Region(0, 0x64),
                    Region(8, 8),
                    Region(9, 8),
                    Set32(Member(0, 0x60), At(8)),
                    Set32(Member(2, 0x60), At(9)),
                    Set32(Member(8, 0), Zero),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(8, 4), Bits(1)),
                    Set32(Member(9, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x18c, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0051_c330, &[Zero]),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(0x100)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_image_space_modifier_init_item_paths() {
    Diff::new(entry!(
        0x0052_d3d0,
        component_queries::tes_image_space_modifier_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x20)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Bits(0x20), Bits(0x0008_0000)]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x20)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Zero, Bits(0x0008_0000)]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x20)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(0x20)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
                Slot(0, 0x130, &[Sample(8), Sample(15)]),
                Answer(0x005b_5e40, &[Sample(9), Sample(16)]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_pointer_set_2_paths() {
    Diff::new(entry!(
        0x0058_ccf0,
        component_queries::update_pointer_set_2(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0066_b0d0, &[Sample(2), Sample(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x74),
                Region(1, 4),
                Set8(Global(0x011e_07c3), Sample(18)),
                Answer(0x0058_ce30, &[Zero]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(17)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Answer(0x004f_00e0, &[Sample(11)]),
                Slot(1, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Set8(Global(0x011e_07c3), Sample(18)),
                Answer(0x0058_ce30, &[Bits(0x80)]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(17)]),
                Slot(1, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x68),
                Region(1, 4),
                Set8(Global(0x011e_07c3), Sample(18)),
                Answer(0x0058_ce30, &[Zero]),
                Answer(0x00aa_13e0, &[Bits(0x0100_0000)]),
                Answer(0x00a5_ecb0, &[Sample(7)]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(17)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Answer(0x004f_00e0, &[Sample(11)]),
                Slot(1, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x68),
                Region(1, 4),
                Region(13, 4),
                Region(15, 4),
                Set8(Global(0x011e_07c3), Sample(18)),
                Answer(0x0058_ce30, &[Zero]),
                Answer(0x00aa_13e0, &[Bits(0x0100_0000)]),
                Answer(0x00a5_ecb0, &[Sample(7)]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(17)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Answer(0x004f_00e0, &[Sample(11)]),
                Slot(1, 0x10, &[Zero]),
                Answer(0x0096_11e0, &[At(13), At(15)]),
                Slot(13, 0x10, &[Zero]),
                Slot(15, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x68),
                Region(1, 4),
                Region(13, 4),
                Set8(Global(0x011e_07c3), Sample(18)),
                Answer(0x0058_ce30, &[Zero]),
                Answer(0x00aa_13e0, &[Bits(0x0100_0000)]),
                Answer(0x00a5_ecb0, &[Sample(7)]),
                Answer(0x0066_b0d0, &[Sample(8), Sample(17)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Answer(0x004f_00e0, &[Sample(11)]),
                Slot(1, 0x10, &[Zero]),
                Answer(0x0096_11e0, &[At(13), Zero]),
                Slot(13, 0x10, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_impact_data_init_item_paths() {
    Diff::new(entry!(
        0x0058_e560,
        component_queries::bgs_impact_data_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Bits(1)),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1)]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Bits(0x1000_0000)),
                Set32(Member(0, 0x50), Bits(0x1000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11), Sample(18)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12), Sample(19)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13), Sample(20)]),
                Answer(0x00ec_43fb, &[Zero, Zero, Bits(0x1000_0000)]),
                Slot(0, 0x130, &[Sample(8), Sample(15)]),
                Answer(0x005b_5e40, &[Sample(9), Sample(16)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Bits(0x1000_0000)),
                Set32(Member(0, 0x50), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
                Slot(0, 0x130, &[Sample(8), Sample(15)]),
                Answer(0x005b_5e40, &[Sample(9), Sample(16)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x48), Bits(0x4000_0000)),
                Set32(Member(0, 0x4c), Bits(0x1000_0000)),
                Set32(Member(0, 0x50), Bits(0x8000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11), Sample(18)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12), Sample(19)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13), Sample(20)]),
                Answer(0x00ec_43fb, &[Zero, Zero, Zero]),
                Slot(0, 0x130, &[Sample(8), Sample(15), Sample(22)]),
                Answer(0x005b_5e40, &[Sample(9), Sample(16), Sample(23)]),
                Answer(0x0058_e730, &[Sample(24)]),
                Answer(0x0048_4ab0, &[Sample(25)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_message_init_item_paths() {
    Diff::new(entry!(
        0x0059_06f0,
        component_queries::bgs_message_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(12, 8),
                Region(13, 8),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x20)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0055_b980, &[Bits(2), Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Sample(6)]),
                Answer(0x0086_cf00, &[Sample(7)]),
                Slot(0, 0x130, &[Sample(10), Sample(22), Sample(33)]),
                Answer(0x005b_5e40, &[Sample(11), Sample(23), Sample(34)]),
                Answer(0x0043_6aa0, &[At(12)]),
                Answer(0x0068_0a20, &[Sample(15), Sample(26)]),
                Answer(0x0046_e8a0, &[Sample(16), Bits(1), Sample(27), Bits(1)]),
                Answer(
                    0x0043_b2b0,
                    &[Sample(17), Sample(19), Sample(28), Sample(30)],
                ),
                Answer(
                    0x004f_ffe0,
                    &[Sample(18), Sample(21), Sample(29), Sample(32)],
                ),
                Answer(0x0048_4ab0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(12, 8),
                Region(0, 0x10),
                Region(13, 8),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x20)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0055_b980, &[Zero]),
                Answer(0x0043_6aa0, &[At(12)]),
                Answer(0x0068_0a20, &[Sample(15), Sample(26)]),
                Answer(0x0046_e8a0, &[Sample(16), Bits(1), Sample(27), Bits(1)]),
                Answer(
                    0x0043_b2b0,
                    &[Sample(17), Sample(19), Sample(28), Sample(30)],
                ),
                Answer(
                    0x004f_ffe0,
                    &[Sample(18), Sample(21), Sample(29), Sample(32)],
                ),
                Slot(0, 0x130, &[Sample(22), Sample(33)]),
                Answer(0x005b_5e40, &[Sample(23), Sample(34)]),
                Answer(0x0048_4ab0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(12, 8),
                Region(0, 0x10),
                Region(13, 8),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x20)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0055_b980, &[Bits(0x0004_0000), Bits(0x8000_0000)]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Sample(6)]),
                Answer(0x0086_cf00, &[Sample(7)]),
                Answer(0x0043_6aa0, &[At(12)]),
                Answer(0x0068_0a20, &[Sample(15), Sample(26)]),
                Answer(0x0046_e8a0, &[Sample(16), Bits(1), Sample(27), Bits(1)]),
                Answer(
                    0x0043_b2b0,
                    &[Sample(17), Sample(19), Sample(28), Sample(30)],
                ),
                Answer(
                    0x004f_ffe0,
                    &[Sample(18), Sample(21), Sample(29), Sample(32)],
                ),
                Slot(0, 0x130, &[Sample(22), Sample(33)]),
                Answer(0x005b_5e40, &[Sample(23), Sample(34)]),
                Answer(0x0048_4ab0, &[Sample(37)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(12, 8),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0055_b980, &[Bits(0x0004_0000), Bits(0x8000_0000)]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Sample(6)]),
                Answer(0x0086_cf00, &[Sample(7)]),
                Answer(0x0043_6aa0, &[At(12)]),
                Answer(0x0048_4ab0, &[Sample(37)]),
            ],
            &[
                Arguments(&[Bits(0xb430_0000)]),
                Region(12, 8),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Bits(0x8000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0055_b980, &[Bits(0x0004_0000), Bits(0x8000_0000)]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Sample(6)]),
                Answer(0x0086_cf00, &[Sample(7)]),
                Answer(0x0043_6aa0, &[At(12)]),
                Answer(0x0068_0a20, &[Sample(15)]),
                Answer(0x0046_e8a0, &[Sample(16), Zero]),
                Answer(0x0043_b2b0, &[Sample(17), Sample(19)]),
                Answer(0x004f_ffe0, &[Sample(18), Sample(21)]),
                Answer(0x0048_4ab0, &[Sample(37)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_texture_set_create_shader_texture_set_paths() {
    Diff::new(entry!(0x0059_2d20, component_queries::bgs_texture_set_create_shader_texture_set(Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x34), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x0051_d0d0, &[Bits(1)]), SlotAt(Member(0,0x30),128,0x8c, &[Zero, Zero, Zero, Zero, Zero, Zero])], &[Arguments(&[At(0)]), Region(0,0x34), Answer(0x00aa_13e0, &[Zero]), SlotAt(Member(0,0x30),128,0x8c, &[Zero, Zero, Zero, Zero, Zero, Zero])], &[Arguments(&[At(0)]), Region(0,0x34), Region(28,4), Set8(Member(28,0),Zero), Answer(0x00aa_13e0, &[Zero]), SlotAt(Member(0,0x30),128,0x8c, &[Zero, Zero, Zero, Zero, Zero, At(28)])], &[Arguments(&[At(0)]), Region(0,0x34), Region(8,4), Region(2,4), Region(13,4), Region(18,4), Region(23,4), Region(28,4), Set8(Member(8,0),Bits(0x10)), Set8(Member(13,0),Bits(1)), Set8(Member(18,0),Bits(1)), Set8(Member(23,0),Bits(1)), Set8(Member(28,0),Bits(8)), Answer(0x00aa_13e0, &[Bits(0x400)]), Answer(0x0051_d0d0, &[At(2)]), SlotAt(Member(0,0x30),128,0x8c, &[Zero, At(8), At(13), At(18), At(23), At(28)]), Answer(0x0040_6d30, &[Sample(10), Sample(15), Sample(20), Sample(25), Sample(30)]), Answer(0x0040_6d50, &[Sample(11), Sample(16), Sample(21), Sample(26), Sample(31)]), Slot(2,0x94, &[Sample(12), Sample(17), Sample(22), Sample(27), Sample(32)])]], false).run().assert_same();
}

#[test]
fn media_set_init_item_paths() {
    Diff::new(entry!(
        0x0059_8a70,
        component_queries::media_set_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Set32(Member(0, 0xbc), Zero),
                Answer(0x0040_13e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc4),
                Set32(Member(0, 0xbc), Bits(0x4000_0000)),
                Set32(Member(0, 0xc0), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc4),
                Set32(Member(0, 0xbc), Bits(0x4000_0000)),
                Set32(Member(0, 0xc0), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(0x0800_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc4),
                Set32(Member(0, 0xbc), Bits(0x4000_0000)),
                Set32(Member(0, 0xc0), Bits(0x4000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Bits(0x0800_0000), Zero]),
                Slot(0, 0x130, &[Sample(15)]),
                Answer(0x005b_5e40, &[Sample(16)]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc4),
                Set32(Member(0, 0xbc), Bits(0x4000_0000)),
                Set32(Member(0, 0xc0), Bits(0x4000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_4e60, &[Sample(3), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(4), Sample(12)]),
                Answer(0x0048_39c0, &[Sample(5), Sample(13)]),
                Answer(0x00ec_43fb, &[Bits(0x0800_0000), Bits(0x8000_0000)]),
                Answer(0x0048_4ab0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_quest_perk_entry_init_item_paths() {
    Diff::new(entry!(
        0x005e_9880,
        component_queries::bgs_quest_perk_entry_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_ability_perk_entry_init_item_paths() {
    Diff::new(entry!(
        0x005e_9c00,
        component_queries::bgs_ability_perk_entry_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_ragdoll_init_item_paths() {
    Diff::new(entry!(
        0x005e_ea20,
        component_queries::bgs_ragdoll_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_3710, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x148),
                Set32(Member(0, 0x140), Bits(0x4000_0000)),
                Set32(Member(0, 0x144), Bits(0x800)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(12)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(13)]),
                Answer(0x0048_39c0, &[Sample(6), Sample(14)]),
                Answer(0x00ec_43fb, &[Zero, Bits(0x800)]),
                Slot(0, 0x130, &[Sample(9)]),
                Answer(0x005b_5e40, &[Sample(10)]),
                Answer(0x0048_4ab0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x148),
                Set32(Member(0, 0x140), Bits(0x4000_0000)),
                Set32(Member(0, 0x144), Bits(0x800)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(12)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(13)]),
                Answer(0x0048_39c0, &[Sample(6), Sample(14)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000), Bits(0x800)]),
                Answer(0x0048_4ab0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x148),
                Set32(Member(0, 0x140), Bits(0x4000_0000)),
                Set32(Member(0, 0x144), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x148),
                Set32(Member(0, 0x140), Bits(0x4000_0000)),
                Set32(Member(0, 0x144), Bits(0x8000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(12)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(13)]),
                Answer(0x0048_39c0, &[Sample(6), Sample(14)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000), Zero]),
                Slot(0, 0x130, &[Sample(16)]),
                Answer(0x005b_5e40, &[Sample(17)]),
                Answer(0x0048_4ab0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_challenge_init_item_paths() {
    Diff::new(entry!(
        0x005f_5080,
        component_queries::tes_challenge_init_item(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Bits(0x4000_0000)),
                Set32(Member(0, 0x78), Bits(0x800)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(12)]),
                Answer(0x0048_39c0, &[Zero, Bits(0x800)]),
                Slot(0, 0x130, &[Sample(8)]),
                Answer(0x005b_5e40, &[Sample(9)]),
                Answer(0x0048_4ab0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Bits(0x4000_0000)),
                Set32(Member(0, 0x78), Bits(0x800)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(12)]),
                Answer(0x0048_39c0, &[Bits(0x8000_0000), Bits(0x800)]),
                Answer(0x0048_4ab0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Bits(0x4000_0000)),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x74), Bits(0x4000_0000)),
                Set32(Member(0, 0x78), Bits(0x8000_0000)),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_cd90, &[Sample(2)]),
                Answer(0x0048_4e60, &[Sample(4), Sample(11)]),
                Answer(0x0048_5d50, &[Sample(5), Sample(12)]),
                Answer(0x0048_39c0, &[Bits(0x8000_0000), Zero]),
                Slot(0, 0x130, &[Sample(14)]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0048_4ab0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_clone_3d_paths() {
    Diff::new(entry!(0x0060_5410, component_queries::tesnpc_clone_3d(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Bits(1)]),
                    Answer(0x0056_afc0, &[Bits(1)]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Bits(1)]),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(1, 0x1f0, &[Sample(17)]),
                    Answer(0x00a5_a040, &[Sample(18)]),
                    Answer(0x0043_d410, &[Sample(19)]),
                    Answer(0x00a5_9c60, &[Sample(20)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Zero]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Bits(1)]),
                    Answer(0x0040_1000, &[Zero]),
                    Slot(1, 0x1f0, &[Sample(17)]),
                    Answer(0x00a5_a040, &[Sample(18)]),
                    Answer(0x0043_d410, &[Sample(19)]),
                    Answer(0x00a5_9c60, &[Sample(20)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x24),
                    Region(5, 4),
                    Set32(Member(1, 0x20), At(5)),
                    Answer(0x0047_cdb0, &[Bits(0x80)]),
                    Answer(0x0056_afc0, &[Zero]),
                    Answer(0x0047_ce10, &[Sample(4)]),
                    Slot(5, 0x178, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0047_cdb0, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Zero]),
                    Slot(1, 0x1e8, &[Bits(0x8000_0000)]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Zero]),
                    Slot(1, 0x1e8, &[Bits(0x8000_0000)]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Bits(0x4000_0000)]),
                    Answer(0x004a_ad00, &[Sample(10)]),
                    Answer(0x00a5_a040, &[Sample(11)]),
                    Answer(0x0043_d410, &[Sample(12)]),
                    Answer(0x00a5_9c60, &[Sample(13)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Zero]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0047_cdb0, &[Zero]),
                    Slot(1, 0x1e8, &[Zero]),
                    Answer(0x0050_ee50, &[Sample(8)]),
                    Answer(0x004a_ae30, &[Bits(0x8000_0000)]),
                    Answer(0x0040_1000, &[Bits(0x4000_0000)]),
                    Answer(0x004a_aca0, &[Sample(16)]),
                    Slot(1, 0x1f0, &[Sample(17)]),
                    Answer(0x00a5_a040, &[Sample(18)]),
                    Answer(0x0043_d410, &[Sample(19)]),
                    Answer(0x00a5_9c60, &[Sample(20)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_invoke_log_message_paths() {
    Diff::new(entry!(
        0x0060_7420,
        component_queries::tesnpc_invoke_log_message(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x00a6_e870])
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), Sample(2), Zero, Zero]),
                Region(5, 4),
                Region(1, 4),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[Bits(0x40)]),
                Answer(0x004a_b230, &[Bits(0x0800_0000)]),
                Slot(1, 0x1e4, &[Bits(0x0100_0000), Sample(9), Sample(11)]),
                Answer(0x0049_6940, &[Bits(0x4000_0000), Sample(12)]),
                Answer(0x0053_7bd0, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Zero, Zero]),
                Region(1, 4),
                Region(0, 0x10),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x004a_b230, &[Bits(0x0800_0000)]),
                Slot(1, 0x1e4, &[Bits(0x0100_0000), Sample(9), Sample(11)]),
                Answer(0x0049_6940, &[Bits(0x4000_0000), Sample(12)]),
                Answer(0x0053_7bd0, &[Sample(13)]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Zero, Zero]),
                Region(1, 4),
                Region(0, 0x10),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x004a_b230, &[Bits(0x0800_0000)]),
                Slot(1, 0x1e4, &[Zero]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Zero, Zero]),
                Region(1, 4),
                Region(0, 0x10),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x004a_b230, &[Bits(0x0800_0000)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Zero, Zero]),
                Region(1, 4),
                Region(0, 0x10),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x004a_b230, &[Zero]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Answer(0x005b_5e40, &[Sample(15)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), Zero]),
                Region(5, 4),
                Region(1, 4),
                Region(3, 4),
                Region(7, 4),
                Set32(Global(0x0101_2060), Bits(2)),
                Set32(Global(0x0101_2064), Bits(0xfff8_1600)),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[Bits(0x0004_0000)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Slot(3, 0x100, &[Bits(1), Zero]),
                Answer(0x0056_8ad0, &[Bits(0x5800_2800)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), Zero]),
                Region(5, 4),
                Region(1, 4),
                Region(3, 4),
                Region(7, 4),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[Bits(0x0004_0000)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Slot(3, 0x100, &[Zero, Zero]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), Zero]),
                Region(5, 4),
                Region(1, 4),
                Region(3, 4),
                Region(20, 4),
                Region(22, 4),
                Region(7, 4),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x7ff0_0000)),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[Bits(0x0004_0000)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Slot(3, 0x100, &[Bits(0x4000), At(20), At(22), Zero]),
                Answer(0x0056_8ad0, &[Bits(0x5800_2800)]),
                Slot(20, 0xd8, &[Sample(21)]),
                Slot(22, 0xd0, &[Sample(23)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), At(4)]),
                Region(5, 4),
                Region(1, 4),
                Region(3, 4),
                Region(20, 4),
                Region(22, 4),
                Region(7, 4),
                Region(4, 4),
                Region(6, 4),
                Region(37, 4),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x7ff0_0000)),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[At(6)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Slot(3, 0x100, &[Bits(0x4000), At(20), At(22), Bits(0x3455_0000)]),
                Answer(0x0056_8ad0, &[Bits(0x5800_2800)]),
                Slot(20, 0xd8, &[Sample(21)]),
                Slot(22, 0xd0, &[Sample(23)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26), Sample(32)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29), Sample(34)]),
                Slot(4, 0x114, &[Sample(30)]),
                Slot(4, 0x11c, &[Sample(31)]),
                Slot(6, 0xdc, &[Sample(33)]),
                Slot(4, 0x128, &[Sample(35)]),
                Slot(37, 0xb4, &[Sample(38)]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Sample(2), At(3), At(4)]),
                Region(5, 4),
                Region(1, 4),
                Region(3, 4),
                Region(20, 4),
                Region(22, 4),
                Region(7, 4),
                Region(4, 4),
                Region(6, 4),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x7ff0_0000)),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[At(6)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9)]),
                Answer(0x0049_6940, &[Zero]),
                Slot(3, 0x100, &[Bits(0x4000), At(20), At(22), Zero]),
                Answer(0x0056_8ad0, &[Bits(0x5800_2800)]),
                Slot(20, 0xd8, &[Sample(21)]),
                Slot(22, 0xd0, &[Sample(23)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26), Sample(32)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29), Sample(34)]),
                Slot(4, 0x114, &[Sample(30)]),
                Slot(4, 0x11c, &[Sample(31)]),
                Slot(6, 0xdc, &[Sample(33)]),
                Slot(4, 0x128, &[Sample(35)]),
                Slot(4, 0x100, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x2430_0000), At(1), Sample(2), At(3), At(4)]),
                Region(5, 4),
                Region(1, 0xb0),
                Region(3, 4),
                Region(7, 4),
                Region(4, 4),
                Region(6, 4),
                Region(37, 4),
                Set32(Member(1, 0xac), Zero),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[At(6)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9), Sample(11)]),
                Answer(0x0049_6940, &[Bits(1), Sample(12)]),
                Answer(0x0053_7bd0, &[Sample(13)]),
                Slot(3, 0x100, &[Zero, Bits(0x3455_0000)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26), Sample(32)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29), Sample(34)]),
                Slot(4, 0x114, &[Sample(30)]),
                Slot(4, 0x11c, &[Sample(31)]),
                Slot(6, 0xdc, &[Sample(33)]),
                Slot(4, 0x128, &[Sample(35)]),
                Slot(37, 0xb4, &[Sample(38)]),
                Slot(1, 0x100, &[Bits(8)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
            &[
                Arguments(&[Bits(0x2430_0000), At(1), Sample(2), At(3), At(4)]),
                Region(5, 4),
                Region(1, 0xb0),
                Region(3, 4),
                Region(7, 4),
                Region(4, 4),
                Region(6, 4),
                Region(37, 4),
                Set32(Member(1, 0xac), Bits(0x0040_0000)),
                Answer(0x0043_fcd0, &[At(5)]),
                Slot(5, 0xc, &[At(6)]),
                Answer(0x004a_b230, &[At(7)]),
                Slot(1, 0x1e4, &[Bits(0x0400_0000), Sample(9), Sample(11)]),
                Answer(0x0049_6940, &[Bits(1), Sample(12)]),
                Answer(0x0053_7bd0, &[Sample(13)]),
                Slot(3, 0x100, &[Zero, Bits(0x3455_0000)]),
                Slot(3, 0x114, &[Sample(24)]),
                Slot(3, 0x11c, &[Sample(25)]),
                Answer(0x0044_0460, &[Sample(26), Sample(32)]),
                Answer(0x0043_fa80, &[Sample(27)]),
                Slot(7, 0xdc, &[Sample(28)]),
                Answer(0x00a6_e870, &[Sample(29), Sample(34)]),
                Slot(4, 0x114, &[Sample(30)]),
                Slot(4, 0x11c, &[Sample(31)]),
                Slot(6, 0xdc, &[Sample(33)]),
                Slot(4, 0x128, &[Sample(35)]),
                Slot(37, 0xb4, &[Sample(38)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0064_9f00, &[Sample(41)]),
                Answer(0x0064_9f70, &[Sample(42)]),
                Answer(0x0060_7830, &[Sample(43)]),
                Answer(0x0060_7810, &[Sample(44)]),
                Answer(0x0064_9fe0, &[Sample(45)]),
                Answer(0x0064_a070, &[Sample(46)]),
                Answer(0x00c7_48d0, &[Sample(47)]),
                Answer(0x0066_b0d0, &[Sample(48), Sample(49)]),
                Answer(0x00a5_a040, &[Sample(50)]),
                Answer(0x0043_d410, &[Sample(51)]),
                Answer(0x00a5_9c60, &[Sample(52)]),
                Answer(0x0060_62e0, &[Sample(53)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn object_set_paths() {
    Diff::new(entry!(
        0x0061_5580,
        component_queries::object_set(Ptr, i32, f32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x48),
                Slot(0, 0x48, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x4c),
                Slot(0, 0x48, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_test_topic_quest_list_paths() {
    Diff::new(entry!(0x0061_89c0, component_queries::tes_test_topic_quest_list(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Global(0x011c_3f2c), Sample(4)),
                    Slot(0, 0x2c, &[Sample(2)]),
                    Answer(0x0047_2fe0, &[Sample(3)]),
                    Answer(0x0046_00f0, &[Sample(5)]),
                    Answer(0x005d_8a70, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(6, 8),
                    Region(9, 0x10),
                    Region(8, 4),
                    Set32(Global(0x011c_3f2c), Sample(4)),
                    Set32(Member(6, 0), Bits(1)),
                    Set32(Member(6, 4), At(8)),
                    Set32(Member(9, 0xc), Zero),
                    Set32(Member(8, 0), Zero),
                    Slot(0, 0x2c, &[Sample(2)]),
                    Answer(0x0047_2fe0, &[Sample(3)]),
                    Answer(0x0046_00f0, &[Sample(5)]),
                    Answer(0x005d_8a70, &[At(6)]),
                    Answer(0x0071_7e50, &[At(9)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(6, 8),
                    Region(9, 0x10),
                    Region(8, 8),
                    Region(20, 0x10),
                    Region(22, 8),
                    Set32(Global(0x011c_3f2c), Sample(4)),
                    Set32(Member(6, 0), Bits(1)),
                    Set32(Member(6, 4), At(8)),
                    Set32(Member(9, 0xc), Zero),
                    Set32(Member(8, 0), Bits(0x8000_0000)),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(20, 0xc), Bits(2)),
                    Set32(Member(20, 4), At(22)),
                    Set32(Member(22, 0), Zero),
                    Set32(Member(22, 4), Zero),
                    Slot(0, 0x2c, &[Sample(2)]),
                    Answer(0x0047_2fe0, &[Sample(3)]),
                    Answer(0x0046_00f0, &[Sample(5)]),
                    Answer(0x005d_8a70, &[At(6)]),
                    Answer(0x0071_7e50, &[At(9), At(20)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(6, 8),
                    Region(9, 0x10),
                    Region(8, 8),
                    Region(20, 0x10),
                    Region(22, 8),
                    Set32(Global(0x011c_3f2c), Sample(4)),
                    Set32(Member(6, 0), Bits(1)),
                    Set32(Member(6, 4), At(8)),
                    Set32(Member(9, 0xc), Zero),
                    Set32(Member(8, 0), Bits(0x8000_0000)),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(20, 0xc), Bits(2)),
                    Set32(Member(20, 4), At(22)),
                    Set32(Member(22, 0), Bits(0x8000_0000)),
                    Set32(Member(22, 4), Zero),
                    Slot(0, 0x2c, &[Sample(2)]),
                    Answer(0x0047_2fe0, &[Sample(3)]),
                    Answer(0x0046_00f0, &[Sample(5)]),
                    Answer(0x005d_8a70, &[At(6)]),
                    Answer(0x0071_7e50, &[At(9), At(20)]),
                    Answer(0x0047_1c20, &[Sample(24)]),
                    Answer(0x0046_0270, &[Sample(25)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_formulas_get_body_part_condition_paths() {
    Diff::new(entry!(0x0064_6800, component_queries::combat_formulas_get_body_part_condition(Ptr, i32, bool) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[Zero, Bits(0x40), Zero])], &[Arguments(&[Zero, Bits(0x8000_0040), Zero])], &[Arguments(&[At(0), Bits(0x1c), Zero]), Region(0,4), Set32(Global(0x0101_6410),Sample(4)), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Zero), Slot(0,0xc, &[Sample(3)]), Answer(0x0040_ebd0, &[Zero])], &[Arguments(&[At(0), Bits(0x1c), Bits(1)]), Region(0,4), Set32(Global(0x0101_6410),Sample(4)), Slot(0,0xc, &[Sample(3)]), Answer(0x0040_ebd0, &[Zero])], &[Arguments(&[At(0), Bits(0x1c), Zero]), Region(0,4), Set32(Global(0x0101_6410),Sample(4)), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Zero), Slot(0,0xc, &[Sample(3)]), Answer(0x0040_ebd0, &[Bits(0x7f80_102b)])], &[Arguments(&[At(0), Bits(0x1c), Zero]), Region(0,4), Set32(Global(0x0101_6410),Sample(4)), Set32(Global(0x0101_2060),Bits(8)), Set32(Global(0x0101_2064),Bits(0xc740_0000)), Slot(0,0xc, &[Sample(3)]), Answer(0x0040_ebd0, &[Bits(0xbf80_0000)])], &[Arguments(&[At(0), Bits(0x1c), Zero]), Region(0,4), Set32(Global(0x0101_6410),Sample(4)), Set32(Global(0x0101_2060),Bits(0x0004_0000)), Set32(Global(0x0101_2064),Bits(0x39a0_4000)), Slot(0,0xc, &[Sample(3)]), Answer(0x0040_ebd0, &[Bits(0xbf80_0000)])]], true).run().assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x0066_e010, component_queries::construct(Ptr, u32) -> Ptr))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0x6c),
                    Set32(Global(0x011f_426c), Sample(4)),
                    Set32(Global(0x011f_4270), Sample(6)),
                    Set32(Global(0x011f_4274), Sample(8)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x011d_60cc), Sample(14)),
                    Answer(0x0043_6aa0, &[Bits(0x011f_426c)]),
                    Answer(0x005a_e3d0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Set32(Global(0x011f_426c), Sample(4)),
                    Set32(Global(0x011f_4270), Sample(6)),
                    Set32(Global(0x011f_4274), Sample(8)),
                    Set32(Global(0x011d_60cc), Sample(14)),
                    Answer(0x005a_e3d0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 0x6c),
                    Region(11, 4),
                    Set32(Global(0x011f_426c), Sample(4)),
                    Set32(Global(0x011f_4270), Sample(6)),
                    Set32(Global(0x011f_4274), Sample(8)),
                    Set32(Member(1, 0x68), At(11)),
                    Set32(Global(0x011d_60cc), Sample(14)),
                    Answer(0x0043_6aa0, &[Bits(0x011f_426c)]),
                    Slot(11, 0xf4, &[Sample(12)]),
                    Answer(0x005a_e3d0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn package_location_init_item_paths() {
    Diff::new(entry!(
        0x0067_f760,
        component_queries::package_location_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0067_8ca0, &[Bits(5)])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0067_f410, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set8(Member(0, 0), Zero),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set8(Member(0, 0), Zero),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(11)]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Answer(0x0067_f3c0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set8(Member(0, 0), Zero),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(7)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(14)]),
                Answer(0x0067_f3c0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(20)]),
                Answer(0x005b_5e40, &[Sample(21)]),
                Answer(0x0067_f410, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(22)]),
                Answer(0x0067_f410, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0xc),
                Set8(Member(0, 0), Bits(4)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Bits(1)]),
                Answer(0x0067_f460, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set8(Member(0, 0), Bits(4)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(27)]),
                Answer(0x005b_5e40, &[Sample(28)]),
                Answer(0x0067_f460, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set8(Member(0, 0), Bits(4)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(29)]),
                Answer(0x0067_f460, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0xc),
                Set8(Member(0, 0), Bits(0x44)),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_test_section_enter_paths() {
    Diff::new(entry!(0x0085_8730, component_queries::tessaveloadgame_test_section_enter(Ptr, Ptr) -> bool)).family(&LEAVES).goes_by_address(&[0x0085_5150,0x0085_ac30]).with_paths(&[&[Arguments(&[Zero, Zero]), Answer(0x0047_c850, &[Zero])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x0047_c850, &[Bits(1)]), Answer(0x0085_5130, &[Zero])], &[Arguments(&[At(0), Zero]), Region(0,4), Region(4,8), Set32(Member(4,4),Zero), Answer(0x0047_c850, &[Bits(1)]), Answer(0x0085_5130, &[At(4)])], &[Arguments(&[At(0), At(1)]), Region(0,0x18), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Global(0x0118_7004),Sample(12)), Answer(0x0047_c850, &[Bits(1)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Bits(1)]), Answer(0x0044_0e30, &[Sample(11)]), Answer(0x00ec_623a, &[Sample(14)]), Answer(0x0085_51f0, &[Sample(15)]), Answer(0x0045_38c0, &[Sample(16)])], &[Arguments(&[At(0), At(1)]), Region(0,0x58), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Member(0,0x20),Bits(1)), Set32(Member(0,0x54),Bits(1)), Answer(0x0047_c850, &[Bits(1), Sample(22)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Zero]), Answer(0x0085_9120, &[Sample(18)]), Answer(0x0086_1ee0, &[Sample(19)]), Answer(0x0085_8aa0, &[Sample(20)]), Answer(0x004f_b090, &[Sample(21), Sample(28)]), Answer(0x0045_34f0, &[Sample(23), Sample(27)]), Answer(0x0046_a010, &[Sample(24)]), Answer(0x0085_ac30, &[Sample(25)]), Slot(1,0x60, &[Sample(26)]), Answer(0x0085_6850, &[Sample(29)]), Answer(0x0040_1000, &[Zero]), Answer(0x0086_3d90, &[Sample(35)]), Answer(0x0085_8700, &[Sample(36)]), Answer(0x006e_cd40, &[Sample(37)]), Answer(0x0085_5150, &[Sample(39)]), Answer(0x0045_38c0, &[Sample(40)])], &[Arguments(&[At(0), At(1)]), Region(0,0x58), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Member(0,0x20),Zero), Set32(Member(0,0x54),Bits(1)), Answer(0x0047_c850, &[Bits(1), Sample(22)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Zero]), Answer(0x0085_9120, &[Sample(18)]), Answer(0x0086_1ee0, &[Sample(19)]), Answer(0x0085_8aa0, &[Sample(20)]), Answer(0x004f_b090, &[Sample(21), Sample(28)]), Answer(0x0045_34f0, &[Sample(23), Sample(27)]), Answer(0x0046_a010, &[Sample(24)]), Answer(0x0085_ac30, &[Sample(25)]), Slot(1,0x60, &[Sample(26)]), Answer(0x0085_6850, &[Sample(29)]), Answer(0x0040_1000, &[Zero, Zero]), Answer(0x0086_3d90, &[Sample(35)]), Answer(0x0085_8700, &[Sample(36)]), Answer(0x006e_cd40, &[Sample(37)]), Answer(0x0085_5150, &[Sample(39)]), Answer(0x0045_38c0, &[Sample(40)])], &[Arguments(&[At(0), At(1)]), Region(0,0x58), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Member(0,0x20),Zero), Set32(Member(0,0x54),Bits(1)), Answer(0x0047_c850, &[Bits(1), Sample(22)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Zero]), Answer(0x0085_9120, &[Sample(18)]), Answer(0x0086_1ee0, &[Sample(19)]), Answer(0x0085_8aa0, &[Sample(20)]), Answer(0x004f_b090, &[Sample(21), Sample(28)]), Answer(0x0045_34f0, &[Sample(23), Sample(27)]), Answer(0x0046_a010, &[Sample(24)]), Answer(0x0085_ac30, &[Sample(25)]), Slot(1,0x60, &[Sample(26)]), Answer(0x0085_6850, &[Sample(29)]), Answer(0x0040_1000, &[Bits(0x8000_0000), Zero]), Answer(0x0086_3e00, &[Sample(32)]), Answer(0x0086_3d90, &[Sample(35)]), Answer(0x0085_8700, &[Sample(36)]), Answer(0x006e_cd40, &[Sample(37)]), Answer(0x0085_5150, &[Sample(39)]), Answer(0x0045_38c0, &[Sample(40)])], &[Arguments(&[At(0), At(1)]), Region(0,0x58), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Member(0,0x20),Zero), Set32(Member(0,0x54),Bits(1)), Answer(0x0047_c850, &[Bits(1), Sample(22)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Zero]), Answer(0x0085_9120, &[Sample(18)]), Answer(0x0086_1ee0, &[Sample(19)]), Answer(0x0085_8aa0, &[Sample(20)]), Answer(0x004f_b090, &[Sample(21), Sample(28)]), Answer(0x0045_34f0, &[Sample(23), Sample(27)]), Answer(0x0046_a010, &[Sample(24)]), Answer(0x0085_ac30, &[Sample(25)]), Slot(1,0x60, &[Sample(26)]), Answer(0x0085_6850, &[Sample(29)]), Answer(0x0040_1000, &[Bits(0x8000_0000), Bits(0x2000_0000)]), Answer(0x0086_3e00, &[Sample(32)]), Answer(0x0085_7280, &[Sample(34)]), Answer(0x0086_3d90, &[Sample(35)]), Answer(0x0085_8700, &[Sample(36)]), Answer(0x006e_cd40, &[Sample(37)]), Answer(0x0085_5150, &[Sample(39)]), Answer(0x0045_38c0, &[Sample(40)])], &[Arguments(&[At(0), At(1)]), Region(0,0x58), Region(4,8), Region(1,0x10), Set32(Member(4,4),Bits(0x8000_0000)), Set32(Global(0x011d_e45c),Sample(8)), Set32(Member(0,0x20),Zero), Set32(Member(0,0x54),Zero), Answer(0x0047_c850, &[Bits(1), Sample(22)]), Answer(0x0085_5130, &[At(4)]), Answer(0x0045_38a0, &[Sample(6)]), Answer(0x0085_79e0, &[Sample(9)]), Answer(0x0040_1170, &[Zero]), Answer(0x0085_9120, &[Sample(18)]), Answer(0x0086_1ee0, &[Sample(19)]), Answer(0x0085_8aa0, &[Sample(20)]), Answer(0x004f_b090, &[Sample(21), Sample(28)]), Answer(0x0045_34f0, &[Sample(23), Sample(27)]), Answer(0x0046_a010, &[Sample(24)]), Answer(0x0085_ac30, &[Sample(25)]), Slot(1,0x60, &[Sample(26)]), Answer(0x0085_6850, &[Sample(29)]), Answer(0x0040_1000, &[Bits(0x8000_0000), Bits(0x2000_0000)]), Answer(0x0086_3e00, &[Sample(32)]), Answer(0x0085_7280, &[Sample(34)]), Answer(0x0086_3d90, &[Sample(35)]), Answer(0x0085_8700, &[Sample(36)]), Answer(0x006e_cd40, &[Sample(37)]), Answer(0x0045_38c0, &[Sample(40)])]], false).run().assert_same();
}

#[test]
fn tessaveloadgame_initialize_offset_paths() {
    Diff::new(entry!(
        0x0086_3bc0,
        component_queries::tessaveloadgame_initialize_offset(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0xc),
                Region(2, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0xc),
                Region(2, 4),
                Region(3, 4),
                Region(0, 8),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(0x0080_0007)),
                Slot(0, 4, &[Bits(0x4080_0005)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0xc),
                Region(2, 4),
                Region(3, 4),
                Region(0, 0xc),
                Region(12, 0x1c),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(0x8080_0007)),
                Set32(Member(0, 8), At(12)),
                Set32(Member(12, 0x14), Zero),
                Set32(Member(12, 0x18), Bits(1)),
                Slot(0, 4, &[Bits(0x4000_0004)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_clot_save_paths() {
    Diff::new(entry!(
        0x0051_5f40,
        component_queries::tes_object_clot_save(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0048_55a0, &[Sample(1)]),
            Answer(0x0048_7010, &[Sample(2)]),
            Answer(0x0048_cca0, &[Sample(3)]),
            Answer(0x0047_bd70, &[Sample(4)]),
            Answer(0x0048_0610, &[Sample(5)]),
            Answer(0x0047_7f20, &[Sample(6)]),
            Answer(0x0047_9350, &[Sample(7)]),
            Answer(0x0048_5e00, &[Sample(8)]),
            Answer(0x0048_5680, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsragdoll_invoke_argument_paths() {
    Diff::new(entry!(
        0x005e_e380,
        component_queries::bgsragdoll_invoke_argument(Ptr)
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
                    Sample(15),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn data_invoke_argument_paths() {
    Diff::new(entry!(
        0x005e_e510,
        component_queries::data_invoke_argument(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_7a90, &[Sample(1), Sample(2), Sample(3), Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn raps_invoke_argument_paths() {
    Diff::new(entry!(
        0x005e_e580,
        component_queries::raps_invoke_argument(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_7a90, &[Sample(1), Sample(2), Sample(3)]),
            Answer(0x0040_1080, &[Sample(4), Sample(5), Sample(6), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teschallenge_invoke_offset_paths() {
    Diff::new(entry!(
        0x005f_5480,
        component_queries::teschallenge_invoke_offset(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_1080, &[Sample(1), Sample(2), Sample(4)]),
            Answer(0x0040_7a90, &[Sample(3), Sample(5), Sample(6), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_list_clear_paths() {
    Diff::new(entry!(0x005f_5840, component_queries::invoke_list_clear()))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(
                    0x0047_0470,
                    &[
                        Sample(0),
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
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_actor_base_destruct_paths() {
    Diff::new(entry!(
        0x005f_77b0,
        component_queries::tes_actor_base_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0047_5380, &[Sample(1)]),
            Answer(0x0048_9070, &[Sample(2)]),
            Answer(0x0059_1300, &[Sample(3)]),
            Answer(0x0047_f9f0, &[Sample(4)]),
            Answer(0x0047_ffa0, &[Sample(5)]),
            Answer(0x0048_7200, &[Sample(6)]),
            Answer(0x0047_ecb0, &[Sample(7)]),
            Answer(0x0048_d060, &[Sample(8)]),
            Answer(0x0048_1680, &[Sample(9)]),
            Answer(0x0047_c880, &[Sample(10)]),
            Answer(0x0050_f740, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
