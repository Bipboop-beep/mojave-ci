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

use engine_typed::forms::{record_values, FORMS};

#[test]
fn query_object_check_paths() {
    Diff::new(entry!(0x0044_f950, record_values::query_object_check(Ptr) -> u8))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Answer(0x0040_4d30, &[Bits(1)]),
                    Answer(0x0044_faa0, &[Zero]),
                ],
                &[Arguments(&[Zero]), Answer(0x0040_4d30, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(0, 4),
                    Region(5, 4),
                    Answer(0x0040_4d30, &[Bits(0x80)]),
                    Answer(0x0044_faa0, &[At(2)]),
                    Slot(0, 0x10, &[Sample(4), Sample(7)]),
                    Answer(0x0044_fac0, &[At(5), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_context_guard_enter_paths() {
    Diff::new(entry!(0x0044_f9c0, record_values::query_context_guard_enter(Ptr) -> u8))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_4d30, &[Bits(1)]),
                    Answer(0x0044_faa0, &[Zero]),
                    Answer(0x0040_4ee0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_4d30, &[Zero]),
                    Answer(0x0040_4ee0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(3, 4),
                    Region(0, 4),
                    Region(6, 4),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(6, 0), Bits(1)),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_4d30, &[Bits(2)]),
                    Answer(0x0044_faa0, &[At(3)]),
                    Slot(0, 0x14, &[Sample(5), Sample(8)]),
                    Answer(0x0044_fac0, &[At(6), Zero]),
                    Answer(0x0040_4ee0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(3, 4),
                    Region(0, 4),
                    Region(6, 4),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(6, 0), Zero),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_4d30, &[Bits(2)]),
                    Answer(0x0044_faa0, &[At(3)]),
                    Slot(0, 0x14, &[Sample(5)]),
                    Answer(0x0044_fac0, &[At(6), Zero]),
                    Answer(0x0040_4ee0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_data_handler_get_cell_by_editor_id_paths() {
    Diff::new(
        entry!(0x0046_1ae0, record_values::tes_data_handler_get_cell_by_editor_id(Ptr, Ptr) -> Ptr),
    )
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_fef0), Zero])],
            &[
                Arguments(&[At(0), Bits(0x4000)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0065_8930, &[Bits(0x8000_0003)]),
                Answer(0x0058_8560, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000)]),
                Region(0, 0x1e4),
                Region(3, 8),
                Region(4, 4),
                Region(7, 4),
                Set32(Member(0, 0x1e0), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(7)),
                Answer(0x0065_8930, &[Bits(2)]),
                Slot(4, 0x130, &[Sample(5)]),
                Answer(0x0040_4dc0, &[Bits(1), Zero]),
                Slot(7, 0x130, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0xffff_fff0), Bits(0x4000)]),
                Answer(0x0065_8930, &[Bits(0x8800_0002)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000)]),
                Region(0, 0x18),
                Region(12, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), At(12)),
                Set32(Member(12, 0), Bits(1)),
                Answer(0x0065_8930, &[Bits(0x8800_0002)]),
                Answer(0x0058_8560, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000)]),
                Region(0, 0x18),
                Region(12, 8),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), At(12)),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), Zero),
                Answer(0x0065_8930, &[Bits(0x8800_0002)]),
                Answer(0x0058_8560, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_invoke_list_getter_6377_e0_paths() {
    Diff::new(entry!(
        0x0046_5040,
        record_values::tesdatahandler_invoke_list_getter_6377_e0(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0063_77e0, &[Zero]),
                Answer(0x0046_2fb0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 4),
                Region(4, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0063_77e0, &[At(1)]),
                Slot(2, 0x88, &[Sample(3)]),
                Answer(0x0046_2fb0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsopencloseform_query_use_task_queue_paths() {
    Diff::new(
        entry!(0x0047_ab40, record_values::bgsopencloseform_query_use_task_queue(u32, u32) -> u8),
    )
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[Arguments(&[Bits(0x0200_0000), Zero])],
            &[
                Arguments(&[Bits(0x0200_0000), Bits(0x8000_0000)]),
                Region(8, 4),
                Set8(Member(8, 0), Bits(0x80)),
                Answer(0x0041_3f40, &[Sample(2), Sample(5)]),
                Answer(0x0043_b1b0, &[Sample(3), Sample(6)]),
                Answer(0x00ec_6da0, &[Bits(0x0200_0000), Zero]),
                Answer(0x0040_8d60, &[At(8)]),
            ],
            &[
                Arguments(&[Bits(0x0200_0000), Bits(0x8000_0000)]),
                Region(8, 4),
                Set8(Member(8, 0), Bits(0x80)),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8)]),
            ],
            &[
                Arguments(&[Bits(0x0200_0000), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Bits(1)),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Region(0, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Zero),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
                Slot(0, 0x1d0, &[Bits(1)]),
                Answer(0x008c_7aa0, &[Bits(1)]),
                Answer(0x0045_37b0, &[Sample(14)]),
                Answer(0x0087_b0f0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Region(0, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Zero),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Region(0, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Zero),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
                Slot(0, 0x1d0, &[Bits(2)]),
                Answer(0x008c_7aa0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x0200_0000)]),
                Answer(0x0045_43c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Region(0, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Zero),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
                Slot(0, 0x1d0, &[Bits(2)]),
                Answer(0x008c_7aa0, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(8, 4),
                Region(10, 4),
                Region(0, 4),
                Region(17, 4),
                Set8(Member(8, 0), Zero),
                Set8(Member(10, 0), Zero),
                Answer(0x0041_3f40, &[Sample(2)]),
                Answer(0x0043_b1b0, &[Sample(3)]),
                Answer(0x00ec_6da0, &[Zero]),
                Answer(0x0040_8d60, &[At(8), At(10)]),
                Slot(0, 0x1d0, &[Bits(2)]),
                Answer(0x008c_7aa0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0045_43c0, &[At(17)]),
                Slot(17, 0xd0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_list_copy_component_paths() {
    Diff::new(entry!(
        0x0048_9db0,
        record_values::tes_model_list_copy_component(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 0xc),
                Region(6, 8),
                Set32(Member(2, 4), Bits(1)),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Slot(0, 4, &[Sample(3)]),
                Answer(0x0048_9fa0, &[Sample(5), Sample(8)]),
                Answer(0x0048_d150, &[Sample(10)]),
                Answer(0x0048_a2c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00ec_43fb, &[Bits(0xffff_fffc)]),
                Slot(0, 4, &[Sample(3)]),
                Answer(0x0048_d150, &[Sample(10)]),
                Answer(0x0048_a2c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 0xc),
                Region(6, 8),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 8), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(6, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Slot(0, 4, &[Sample(3)]),
                Answer(0x0048_d150, &[Sample(10)]),
                Answer(0x0048_a2c0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_form_invoke_first_node_paths() {
    Diff::new(entry!(
        0x004f_a2f0,
        record_values::tes_form_invoke_first_node(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Slot(0, 0x18, &[Sample(3)]),
                Answer(0x0048_51b0, &[Sample(4)]),
                Answer(0x0040_9140, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(5, 8),
                Region(6, 8),
                Region(11, 8),
                Region(12, 8),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), At(11)),
                Set32(Member(11, 0), At(12)),
                Set32(Member(11, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Slot(0, 0x18, &[Sample(3)]),
                Answer(0x0048_51b0, &[Sample(4)]),
                Answer(0x0040_9140, &[At(5)]),
                Answer(0x004f_a500, &[Sample(10), Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(5, 8),
                Region(6, 8),
                Region(11, 8),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Set32(Member(11, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Slot(0, 0x18, &[Sample(3)]),
                Answer(0x0048_51b0, &[Sample(4)]),
                Answer(0x0040_9140, &[At(5)]),
                Answer(0x004f_a500, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_talking_activator_activate_paths() {
    Diff::new(entry!(0x004f_eeb0, record_values::bgs_talking_activator_activate(Ptr, Ptr, Ptr, u32, u32, u32) -> bool)).family_with_doubles(&FORMS).with_paths(&[&[Arguments(&[Zero, Bits(1), Zero, Sample(3), Sample(4), Sample(5)]), Region(8,0x10), Set32(Global(0x011d_ea3c),Zero), Set32(Member(8,0xc),Bits(1)), Set32(Global(0x0101_62c0),Sample(11)), Answer(0x005d_43c0, &[Sample(7)]), Answer(0x0042_e110, &[At(8)]), Answer(0x0040_3df0, &[Sample(10)]), Answer(0x0070_52f0, &[Sample(12)])], &[Arguments(&[Zero, At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Region(19,4), Set32(Global(0x011d_ea3c),Zero), Set32(Member(18,0xc),At(19)), Slot(1,0xfc, &[Zero]), Answer(0x005d_43c0, &[Sample(14), Sample(17)]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Answer(0x0042_e110, &[At(18)]), Slot(2,0x100, &[Bits(1)]), Answer(0x0093_44a0, &[Bits(1), Sample(26)]), Answer(0x0041_ca90, &[Zero]), Slot(19,0x280, &[Sample(30)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Region(0,0x94), Set32(Global(0x011d_ea3c),Bits(0x3432_0000)), Set32(Member(18,0xc),Bits(0x3443_0000)), Answer(0x005d_43c0, &[Sample(7), Sample(14), Sample(17)]), Answer(0x0042_e110, &[Zero, At(18)]), Slot(1,0xfc, &[Zero]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Slot(2,0x100, &[Bits(1)]), Answer(0x009c_8950, &[Sample(22)]), Answer(0x0070_9470, &[Sample(24)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(2,4), Region(0,0x94), Set32(Global(0x011d_ea3c),Bits(0x3432_0000)), Answer(0x005d_43c0, &[Sample(7)]), Answer(0x0042_e110, &[Zero]), Slot(1,0xfc, &[Bits(0x80)]), Slot(2,0x100, &[Bits(1)]), Answer(0x009c_8950, &[Sample(22)]), Answer(0x0070_9470, &[Sample(24)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(2,4), Region(0,0x94), Set32(Global(0x011d_ea3c),Bits(0x3432_0000)), Answer(0x005d_43c0, &[Sample(7)]), Answer(0x0042_e110, &[Zero]), Slot(1,0xfc, &[Bits(0x80)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Bits(0x3432_0000)]), Answer(0x009c_8950, &[Sample(22)]), Answer(0x0070_9470, &[Sample(24)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Set32(Global(0x011d_ea3c),Bits(0x3432_0000)), Set32(Member(18,0xc),Zero), Answer(0x005d_43c0, &[Sample(7), Sample(14), Sample(17)]), Answer(0x0042_e110, &[Zero, At(18)]), Slot(1,0xfc, &[Zero]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Bits(0x3432_0000)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Region(19,4), Set32(Global(0x011d_ea3c),Bits(0xb432_0000)), Set32(Member(18,0xc),At(19)), Slot(1,0xfc, &[Zero]), Answer(0x005d_43c0, &[Sample(14), Sample(17)]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Answer(0x0042_e110, &[At(18)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Bits(0x3432_0000)]), Answer(0x0093_44a0, &[Zero]), Slot(19,0x280, &[Sample(30)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Region(19,4), Set32(Global(0x011d_ea3c),Bits(0xb432_0000)), Set32(Member(18,0xc),At(19)), Slot(1,0xfc, &[Zero]), Answer(0x005d_43c0, &[Sample(14), Sample(17)]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Answer(0x0042_e110, &[At(18)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Bits(0x3432_0000)]), Answer(0x0093_44a0, &[Bits(0x0080_0000), Sample(26), Zero]), Answer(0x0041_ca90, &[Bits(0x1c)]), Slot(19,0x280, &[Sample(30)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Region(19,4), Set32(Global(0x011d_ea3c),Bits(0xb432_0000)), Set32(Member(18,0xc),At(19)), Slot(1,0xfc, &[Zero]), Answer(0x005d_43c0, &[Sample(14), Sample(17)]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Answer(0x0042_e110, &[At(18)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Bits(0x3432_0000)]), Answer(0x0093_44a0, &[Bits(0x0080_0000), Sample(26), Bits(0x4000_0000)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x009e_e040, &[Zero]), Slot(19,0x280, &[Sample(30)])], &[Arguments(&[Bits(0x3430_0000), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(1,4), Region(18,0x10), Region(2,4), Set32(Global(0x011d_ea3c),Bits(0xb432_0000)), Set32(Member(18,0xc),Bits(0x3443_0000)), Slot(1,0xfc, &[Zero]), Answer(0x005d_43c0, &[Sample(14), Sample(17)]), Answer(0x0042_e060, &[Sample(15)]), Slot(1,0x48, &[Sample(16)]), Answer(0x0042_e110, &[At(18)]), Slot(2,0x100, &[Zero]), Answer(0x0057_8950, &[Zero]), Answer(0x0093_44a0, &[Bits(0x0080_0000), Sample(26), Bits(0x4000_0000)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x009e_e040, &[Zero])]], true).run().assert_same();
}

#[test]
fn tes_ammo_compare_with_form_paths() {
    Diff::new(entry!(0x0050_3670, record_values::tes_ammo_compare_with_form(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Bits(1)]),
                    Answer(0x0098_4230, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12)]),
                    Answer(0x005a_e380, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(15, 8),
                    Set32(Member(15, 4), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12), Bits(1), At(15)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12), Bits(1), Zero]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(15, 8),
                    Region(14, 8),
                    Region(19, 4),
                    Region(16, 8),
                    Region(18, 8),
                    Region(24, 4),
                    Set32(Member(15, 4), At(16)),
                    Set32(Member(15, 0), Zero),
                    Set32(Member(14, 4), At(18)),
                    Set32(Member(14, 0), At(19)),
                    Set32(Member(16, 4), Zero),
                    Set32(Member(16, 0), Bits(0x0100_0000)),
                    Set32(Member(18, 4), Zero),
                    Set32(Member(18, 0), At(24)),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12), At(14), At(15)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Slot(19, 0x10c, &[Zero]),
                    Slot(24, 0x10c, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(15, 8),
                    Region(14, 8),
                    Region(19, 4),
                    Region(16, 8),
                    Set32(Member(15, 4), At(16)),
                    Set32(Member(15, 0), Zero),
                    Set32(Member(14, 4), Zero),
                    Set32(Member(14, 0), At(19)),
                    Set32(Member(16, 4), Bits(0x3440_0000)),
                    Set32(Member(16, 0), Bits(0x0100_0000)),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12), At(14), At(15)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Slot(19, 0x10c, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(15, 8),
                    Region(14, 8),
                    Region(19, 4),
                    Region(16, 8),
                    Region(18, 8),
                    Region(24, 4),
                    Set32(Member(15, 4), At(16)),
                    Set32(Member(15, 0), Zero),
                    Set32(Member(14, 4), At(18)),
                    Set32(Member(14, 0), At(19)),
                    Set32(Member(16, 4), Bits(0x3440_0000)),
                    Set32(Member(16, 0), Bits(0x0100_0000)),
                    Set32(Member(18, 4), Zero),
                    Set32(Member(18, 0), At(24)),
                    Answer(0x00ec_43fb, &[Bits(0x0004_0000)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_3650, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Zero, Zero]),
                    Answer(0x0098_4230, &[Sample(6)]),
                    Answer(0x0050_1c90, &[Zero, Zero]),
                    Answer(0x0092_3000, &[Sample(10), Sample(12), At(14), At(15)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Slot(19, 0x10c, &[Zero]),
                    Slot(24, 0x10c, &[Bits(0x20)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsperk_invoke_offset_paths() {
    Diff::new(entry!(
        0x005e_aca0,
        record_values::bgsperk_invoke_offset(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffb8)]),
                Answer(0x0047_0470, &[Sample(7)]),
                Answer(0x0068_0fe0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(1, 4),
                Region(3, 8),
                Set32(Member(0, 0x48), At(1)),
                Set32(Member(0, 0x4c), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), Zero),
                Slot(1, 0xc, &[Sample(2)]),
                Answer(0x0047_0470, &[Sample(7)]),
                Answer(0x0068_0fe0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsperk_invoke_tes_form_mark_paths() {
    Diff::new(entry!(
        0x005e_ad20,
        record_values::bgsperk_invoke_tes_form_mark(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffa8)]),
                Answer(0x0040_13e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0068_0a20, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0xffff_ffb8)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0068_0a20, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(3, 4),
                Region(5, 8),
                Region(6, 4),
                Set32(Member(0, 0x48), At(3)),
                Set32(Member(0, 0x4c), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), Zero),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0068_0a20, &[Sample(2)]),
                Slot(3, 0x18, &[Sample(4)]),
                Slot(6, 0x18, &[Sample(7)]),
                Answer(0x0048_4ab0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_perk_save_paths() {
    Diff::new(entry!(0x005e_b0e0, record_values::bgs_perk_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0xffff_ffb8)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0068_0910, &[Sample(5)]),
                    Answer(0x0040_1500, &[Bits(1), Zero]),
                    Answer(0x0048_3710, &[Sample(7)]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0048_5680, &[Sample(17)]),
                ],
                &[
                    Arguments(&[Bits(0xffff_ffb8)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0068_0910, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0048_5680, &[Sample(17)]),
                ],
                &[
                    Arguments(&[Bits(0xffff_ffb8)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0068_0910, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Bits(1)]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0048_3710, &[Sample(10)]),
                    Answer(0x0048_5680, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Region(13, 8),
                    Region(14, 4),
                    Set32(Member(0, 0x48), Zero),
                    Set32(Member(0, 0x4c), At(13)),
                    Set32(Member(13, 0), At(14)),
                    Set32(Member(13, 4), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_2cb0, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0068_0910, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Zero]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Slot(14, 0x28, &[Sample(15)]),
                    Answer(0x0048_5680, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsperk_clear_paths() {
    Diff::new(entry!(0x005e_b1b0, record_values::bgsperk_clear(Ptr, Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 0x50),
                    Set32(Member(3, 0x48), Zero),
                    Set32(Member(3, 0x4c), Zero),
                    Slot(0, 0x18, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[At(3)]),
                    Answer(0x0040_1460, &[Sample(4)]),
                    Answer(0x0048_51b0, &[Sample(5)]),
                    Answer(0x0068_0a70, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[Bits(0xffff_ffb8)]),
                    Answer(0x0040_1460, &[Sample(4)]),
                    Answer(0x0048_51b0, &[Sample(5)]),
                    Answer(0x0068_0a70, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Region(3, 0x50),
                    Region(7, 4),
                    Region(10, 8),
                    Region(11, 4),
                    Set32(Member(3, 0x48), At(7)),
                    Set32(Member(3, 0x4c), At(10)),
                    Set32(Member(10, 0), At(11)),
                    Set32(Member(10, 4), Zero),
                    Slot(0, 0x18, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[At(3)]),
                    Answer(0x0040_1460, &[Sample(4)]),
                    Answer(0x0048_51b0, &[Sample(5)]),
                    Answer(0x0068_0a70, &[Sample(6)]),
                    Slot(7, 0x1c, &[Sample(8)]),
                    Answer(0x0090_5820, &[Sample(9), Sample(13)]),
                    Slot(11, 0x1c, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsperk_invoke_player_count_5_a4910_paths() {
    Diff::new(entry!(
        0x005e_b800,
        record_values::bgsperk_invoke_player_count_5_a4910(Ptr, u32, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_ffb8), Sample(1), Bits(1)])],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x50),
                Region(18, 8),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), Bits(1)),
                Set32(Member(18, 4), Zero),
                Answer(0x005a_4910, &[Bits(0x8000_0001), Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x50),
                Region(18, 8),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), Zero),
                Set32(Member(18, 4), Zero),
                Answer(0x005a_4910, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x50),
                Region(3, 4),
                Region(18, 8),
                Region(19, 4),
                Set32(Member(0, 0x48), At(3)),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(18, 4), Zero),
                Slot(3, 0x34, &[Sample(4)]),
                Slot(19, 0x34, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x80)]),
                Region(0, 0x50),
                Region(18, 8),
                Region(22, 8),
                Region(19, 4),
                Region(27, 8),
                Set32(Member(0, 0x48), Zero),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(22, 4), At(27)),
                Set32(Member(27, 4), Zero),
                Set32(Member(18, 4), Zero),
                Answer(0x005a_4910, &[Bits(1)]),
                Answer(0x005e_b7e0, &[At(22)]),
                Slot(19, 0x10, &[Bits(2), Bits(2)]),
                Slot(19, 0x34, &[Sample(25), Sample(30)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x80)]),
                Region(0, 0x50),
                Region(18, 8),
                Set32(Member(0, 0x48), Zero),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), Bits(0x3443_0000)),
                Set32(Member(18, 4), Zero),
                Answer(0x005a_4910, &[Bits(1)]),
                Answer(0x005e_b7e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x80)]),
                Region(0, 0x50),
                Region(7, 8),
                Region(3, 4),
                Region(12, 8),
                Region(18, 8),
                Set32(Member(0, 0x48), At(3)),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Set32(Member(7, 4), At(12)),
                Set32(Member(12, 4), Zero),
                Set32(Member(0, 0x4c), At(18)),
                Set32(Member(18, 0), Bits(0x3443_0000)),
                Set32(Member(18, 4), Zero),
                Answer(0x005a_4910, &[Bits(1), Bits(1)]),
                Answer(0x005e_b7e0, &[At(7), Zero]),
                Slot(3, 0x10, &[Zero, Zero]),
                Slot(3, 0x34, &[Sample(11), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsperk_invoke_entry_rank_paths() {
    Diff::new(entry!(
        0x005e_b980,
        record_values::bgsperk_invoke_entry_rank(Ptr, u32, u8, u8)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xffff_ffb8),
                Sample(1),
                Bits(1),
                Sample(3),
            ])],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x50),
                Region(8, 8),
                Region(9, 4),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Member(0, 0x4c), At(8)),
                Set32(Member(8, 0), At(9)),
                Set32(Member(8, 4), Zero),
                Answer(0x004f_1540, &[Bits(0x80), Zero]),
                Slot(9, 0x10, &[Bits(2)]),
                Slot(9, 0x30, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x50),
                Region(8, 8),
                Set32(Member(0, 0x48), Bits(1)),
                Set32(Member(0, 0x4c), At(8)),
                Set32(Member(8, 0), Zero),
                Set32(Member(8, 4), Zero),
                Answer(0x004f_1540, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_invoke_file_delete_paths() {
    Diff::new(entry!(
        0x0085_7950,
        record_values::tessaveloadgame_invoke_file_delete(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0085_7370])
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0085_7370, &[Bits(0x3431_0000)]),
                Slot(1, 0x18, &[Sample(4)]),
                Answer(0x00af_f0b0, &[Sample(5)]),
                Answer(0x0085_78b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0085_7370, &[Zero]),
                Slot(1, 0x18, &[Sample(4)]),
                Answer(0x00af_f0b0, &[Sample(5)]),
                Answer(0x0085_78b0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessaveloadgame_initialize_slot_paths() {
    Diff::new(entry!(
        0x0086_3a60,
        record_values::tessaveloadgame_initialize_slot(Ptr, u8, u32)
    ))
    .family_with_doubles(&FORMS)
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
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 5),
                Region(9, 0xc),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(5, 0), At(9)),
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
fn tessaveloadgame_get_slot_paths() {
    Diff::new(entry!(0x0086_3b40, record_values::tessaveloadgame_get_slot(Ptr, u8, Ptr) -> bool))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), Zero),
                    Slot(0, 4, &[Bits(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 5),
                    Region(10, 5),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(10)),
                    Set32(Member(10, 0), Zero),
                    Slot(0, 4, &[Bits(4)]),
                    Slot(0, 8, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(4, 0x14),
                    Region(5, 5),
                    Region(10, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0x10), At(5)),
                    Set32(Member(5, 0), At(10)),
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
fn tesdatahandler_close_tes_paths() {
    Diff::new(entry!(
        0x0046_0360,
        record_values::tesdatahandler_close_tes(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0045_dfc0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(4, 4),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0045_dfc0, &[At(1)]),
                Answer(0x0047_1130, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_npc_values_paths() {
    Diff::new(entry!(
        0x0046_14e0,
        record_values::initialize_npc_values(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 0x24),
                Region(6, 0x24),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(2, 0x20), At(6)),
                Set32(Member(6, 0x20), Zero),
                Answer(0x00ec_43fb, &[Bits(0x0002_0000), Bits(0x2000_0000)]),
                Answer(0x0046_1560, &[Bits(1), Zero]),
                Answer(0x0060_3be0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 0x24),
                Region(6, 0x24),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 4), At(2)),
                Set32(Member(2, 0x20), At(6)),
                Set32(Member(6, 0x20), Zero),
                Answer(0x00ec_43fb, &[Zero, Bits(0x2000_0000)]),
                Answer(0x0046_1560, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_create_thread_safe_files_paths() {
    Diff::new(entry!(
        0x0046_2ee0,
        record_values::tes_data_handler_create_thread_safe_files(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0045_dfc0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0045_dfc0, &[At(1)]),
                Answer(0x0047_1cd0, &[Bits(1), Bits(1)]),
                Answer(0x0047_39b0, &[Sample(5), Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
                Answer(0x0045_dfc0, &[At(1)]),
                Answer(0x0047_1cd0, &[Bits(1)]),
                Answer(0x0047_39b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 8),
                Set32(Member(1, 4), At(2)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Answer(0x0045_dfc0, &[At(1)]),
                Answer(0x0047_1cd0, &[Bits(1), Zero]),
                Answer(0x0047_39b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_get_list_file_paths() {
    Diff::new(entry!(0x0046_2f40, record_values::tes_data_handler_get_list_file(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero]), Answer(0x0045_dfc0, &[Zero])],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Answer(0x0045_dfc0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Region(2, 8),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0045_dfc0, &[At(2)]),
                    Answer(0x0089_1170, &[Sample(4)]),
                    Answer(0x0040_4dc0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Region(2, 8),
                    Region(6, 4),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Zero),
                    Answer(0x0045_dfc0, &[At(2)]),
                    Answer(0x0089_1170, &[Sample(4)]),
                    Answer(0x0040_4dc0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Region(2, 8),
                    Region(6, 8),
                    Region(10, 4),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Bits(1)),
                    Set32(Member(6, 4), At(10)),
                    Set32(Member(10, 0), Zero),
                    Answer(0x0045_dfc0, &[At(2)]),
                    Answer(0x0089_1170, &[Sample(4), Sample(8)]),
                    Answer(0x0040_4dc0, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Region(2, 8),
                    Region(6, 8),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Bits(1)),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0045_dfc0, &[At(2)]),
                    Answer(0x0089_1170, &[Sample(4), Sample(8)]),
                    Answer(0x0040_4dc0, &[Bits(1), Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0100_0000)]),
                    Region(2, 8),
                    Region(6, 4),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Bits(1)),
                    Answer(0x0045_dfc0, &[At(2)]),
                    Answer(0x0089_1170, &[Sample(4), Sample(8)]),
                    Answer(0x0040_4dc0, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesdatahandler_call_member_array_size_paths() {
    Diff::new(entry!(
        0x0046_2fb0,
        record_values::tesdatahandler_call_member_array_size(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_fff0)]),
                Answer(0x0065_8930, &[Bits(0x8000_0003)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1e4),
                Region(2, 8),
                Set32(Member(0, 0x1e0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Bits(0x0800_0000)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0065_8930, &[Bits(2)]),
                Answer(0x0054_c740, &[Sample(6), Sample(9)]),
                Answer(0x005f_36f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1e4),
                Region(2, 8),
                Region(10, 8),
                Set32(Member(0, 0x1e0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Bits(0x0800_0000)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), At(10)),
                Set32(Member(10, 0), Bits(1)),
                Set32(Member(10, 4), Zero),
                Answer(0x0065_8930, &[Bits(2)]),
                Answer(0x0054_c740, &[Sample(6), Sample(9), Sample(13)]),
                Answer(0x005f_36f0, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1e4),
                Region(2, 8),
                Region(10, 8),
                Set32(Member(0, 0x1e0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Bits(0x0800_0000)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), At(10)),
                Set32(Member(10, 0), Zero),
                Set32(Member(10, 4), Zero),
                Answer(0x0065_8930, &[Bits(2)]),
                Answer(0x0054_c740, &[Sample(6), Sample(9)]),
                Answer(0x005f_36f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1e4),
                Region(2, 8),
                Region(10, 8),
                Set32(Member(0, 0x1e0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Bits(0x0800_0000)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x14), At(10)),
                Set32(Member(10, 0), Bits(0x8000)),
                Set32(Member(10, 4), Zero),
                Answer(0x0065_8930, &[Bits(2)]),
                Answer(0x0054_c740, &[Sample(6), Sample(9)]),
                Answer(0x005f_36f0, &[Bits(1), Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_data_handler_set_master_file_large_buffer_paths() {
    Diff::new(entry!(
        0x0046_50a0,
        record_values::tes_data_handler_set_master_file_large_buffer(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), Zero),
                Answer(0x0045_dfc0, &[At(2)]),
                Answer(0x0047_1c20, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_dfc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(6, 8),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x0045_dfc0, &[At(2)]),
                Answer(0x0047_1c20, &[Bits(0x80), Bits(1)]),
                Answer(0x0047_3ce0, &[Sample(5), Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(6, 8),
                Region(10, 4),
                Set32(Member(2, 0), Bits(2)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), At(10)),
                Set32(Member(10, 0), Zero),
                Answer(0x0045_dfc0, &[At(2)]),
                Answer(0x0047_1c20, &[Bits(0x80), Bits(1)]),
                Answer(0x0047_3ce0, &[Sample(5), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_query_anim_objects_paths() {
    Diff::new(
        entry!(0x0046_fd50, record_values::tesdatahandler_query_anim_objects(Ptr, u32, u32) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xffff_fe60),
                Sample(1),
                Bits(0x8000_0000),
            ])],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                Region(0, 0x1a8),
                Region(5, 8),
                Set32(Member(0, 0x1a0), Bits(1)),
                Set32(Member(0, 0x1a4), At(5)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), Zero),
                Answer(0x0046_fdd0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                Region(0, 0x1a8),
                Region(5, 4),
                Set32(Member(0, 0x1a0), Bits(1)),
                Set32(Member(0, 0x1a4), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x0046_fdd0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x1a8),
                Region(5, 4),
                Set32(Member(0, 0x1a0), Bits(1)),
                Set32(Member(0, 0x1a4), At(5)),
                Set32(Member(5, 0), Bits(0x8000_0000)),
                Answer(0x0046_fdd0, &[Bits(0x80), Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_container_save_paths() {
    Diff::new(entry!(0x0048_1b40, record_values::tes_container_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0071_7e50, &[At(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(3, 0xc),
                    Region(6, 8),
                    Region(7, 8),
                    Region(8, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(3, 8), Bits(0x20)),
                    Set32(Member(1, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), At(8)),
                    Set32(Member(8, 8), Bits(0x20)),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0071_7e50, &[At(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(3, 0xc),
                    Region(6, 8),
                    Region(7, 8),
                    Region(8, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(3, 8), Bits(0x20)),
                    Set32(Member(1, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), At(8)),
                    Set32(Member(8, 8), Zero),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0071_7e50, &[At(1)]),
                    Answer(0x0048_1310, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_container_copy_component_paths() {
    Diff::new(entry!(
        0x0048_1c80,
        record_values::tes_container_copy_component(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(5, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0048_1a90, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Bits(0x0800_0000)),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0048_1a90, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(5, 8),
                Region(8, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Bits(0x0800_0000)),
                Set32(Member(5, 4), At(8)),
                Set32(Member(5, 0), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0048_1a90, &[Sample(7), Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(5, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Bits(0x0800_0000)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Bits(0x0200_0000)),
                Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                Answer(0x0048_1700, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4)]),
                Answer(0x0048_1a90, &[Sample(7), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_container_compare_component_paths() {
    Diff::new(
        entry!(0x0048_1d10, record_values::tes_container_compare_component(Ptr, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 4),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x00ec_43fb, &[Bits(0x0400_0000)]),
                Answer(0x0071_7e50, &[At(3), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x0400_0000)]),
                Answer(0x0071_7e50, &[Zero, Sample(22)]),
                Answer(0x005a_e380, &[Sample(23)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(5, 4),
                Region(12, 8),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(3, 4), At(12)),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x0400_0000)]),
                Answer(0x0071_7e50, &[At(3), At(5), Sample(22)]),
                Answer(0x0048_1470, &[Zero]),
                Answer(0x005a_e380, &[Sample(23)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(5, 8),
                Region(8, 4),
                Region(12, 8),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), At(8)),
                Set32(Member(8, 0), Bits(1)),
                Set32(Member(3, 4), At(12)),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x0400_0000)]),
                Answer(0x0071_7e50, &[At(3), At(5), Sample(22)]),
                Answer(0x0048_1470, &[Bits(0x80), Zero]),
                Answer(0x005a_e380, &[Sample(23)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(5, 8),
                Region(8, 4),
                Region(12, 8),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 4), At(8)),
                Set32(Member(8, 0), Bits(1)),
                Set32(Member(3, 4), At(12)),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x0400_0000)]),
                Answer(0x0071_7e50, &[At(3), At(5), Sample(22)]),
                Answer(0x0048_1470, &[Zero]),
                Answer(0x005a_e380, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescontainer_query_absolute_value_paths() {
    Diff::new(
        entry!(0x0048_1e10, record_values::tescontainer_query_absolute_value(Ptr, u8) -> f32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Set32(Member(2, 0), Zero),
                Answer(0x0071_7e50, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(3, 8),
                Region(5, 0xc),
                Region(4, 8),
                Region(10, 8),
                Region(12, 0xc),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 8), Bits(0x20)),
                Set32(Member(4, 0), At(10)),
                Set32(Member(4, 4), Zero),
                Set32(Member(10, 4), At(12)),
                Set32(Member(12, 8), Bits(0x20)),
                Answer(0x0071_7e50, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(3, 8),
                Region(5, 0xc),
                Region(4, 8),
                Region(10, 8),
                Region(12, 0xc),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 8), Zero),
                Set32(Member(4, 0), At(10)),
                Set32(Member(4, 4), Zero),
                Set32(Member(10, 4), At(12)),
                Set32(Member(12, 8), Bits(0x20)),
                Answer(0x0071_7e50, &[At(2)]),
                Answer(0x00ec_7d40, &[Sample(8)]),
                Answer(0x0048_ebc0, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tescontainer_test_offset_paths() {
    Diff::new(entry!(0x0048_1eb0, record_values::tescontainer_test_offset(Ptr, u32) -> bool))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(5, 4),
                    Region(6, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), At(6)),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tescontainer_invoke_offset_paths() {
    Diff::new(entry!(
        0x0048_1fd0,
        record_values::tescontainer_invoke_offset(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(4)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(4)]),
                Region(2, 8),
                Region(3, 0xc),
                Region(8, 8),
                Region(9, 0xc),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Set32(Member(8, 4), Zero),
                Answer(0x0071_7e50, &[At(2)]),
                Answer(0x0048_18e0, &[Sample(7), Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(4)]),
                Region(2, 8),
                Region(8, 8),
                Region(9, 0xc),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Set32(Member(8, 4), Zero),
                Answer(0x0071_7e50, &[At(2)]),
                Answer(0x0048_18e0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescontainer_update_paths() {
    Diff::new(entry!(
        0x0048_2040,
        record_values::tescontainer_update(Ptr, i32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(3, 4),
                Region(5, 8),
                Region(6, 4),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), Zero),
                Answer(0x0071_7e50, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Region(3, 4),
                Region(5, 8),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 4), Zero),
                Answer(0x0071_7e50, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_container_get_object_count_paths() {
    Diff::new(entry!(0x0048_2a90, record_values::tes_container_get_object_count(Ptr, u32) -> i32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x800)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x800)]),
                    Answer(0x0071_7e50, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x800)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(6, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x800)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(6, 8),
                    Region(7, 8),
                    Region(10, 4),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(0x10)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(6, 4), At(10)),
                    Set32(Member(10, 0), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(6, 8),
                    Region(7, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(0x10)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0071_7e50, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_model_list_compare_component_paths() {
    Diff::new(
        entry!(0x0048_9e40, record_values::tes_model_list_compare_component(Ptr, u32) -> bool),
    )
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xf2ff_fffc), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0xf2ff_fffc), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0xffff_fffc)]),
            ],
            &[
                Arguments(&[Bits(0xffff_fffc), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0xffff_fffc)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(6, 8),
                Region(7, 8),
                Set32(Member(0, 4), Bits(0x80)),
                Set32(Member(2, 4), Bits(0x10)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(2, 8), At(7)),
                Set32(Member(6, 0), Zero),
                Set32(Member(7, 0), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(7, 4), Bits(0x3437_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Set32(Member(0, 4), Bits(0x80)),
                Set32(Member(2, 4), Bits(0x10)),
                Set32(Member(0, 8), Zero),
                Set32(Member(2, 8), Bits(0x3437_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(6, 8),
                Region(7, 8),
                Set32(Member(0, 4), Bits(0x80)),
                Set32(Member(2, 4), Bits(0x10)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(2, 8), At(7)),
                Set32(Member(6, 0), Bits(0x0002_0000)),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Set32(Member(6, 4), Bits(0x3436_0000)),
                Set32(Member(7, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_4dc0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(6, 4),
                Region(7, 4),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 8), At(6)),
                Set32(Member(2, 8), At(7)),
                Set32(Member(6, 0), Zero),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(6, 4),
                Region(7, 4),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 8), At(6)),
                Set32(Member(2, 8), At(7)),
                Set32(Member(6, 0), Bits(0x8000_0000)),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_4dc0, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_texture_swap_copy_component_paths() {
    Diff::new(entry!(
        0x0048_aba0,
        record_values::tes_model_texture_swap_copy_component(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9430, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(7, 8),
                Region(6, 8),
                Region(12, 8),
                Region(11, 8),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), At(7)),
                Set32(Member(6, 4), At(11)),
                Set32(Member(6, 0), At(12)),
                Set32(Member(11, 4), Zero),
                Set32(Member(11, 0), Zero),
                Answer(0x0048_9430, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Answer(0x0048_ade0, &[Sample(4)]),
                Answer(0x0050_0940, &[At(5)]),
                Answer(0x0048_ae30, &[Sample(10), Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9430, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Answer(0x0048_ade0, &[Sample(4)]),
                Answer(0x0050_0940, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(7, 8),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), At(7)),
                Answer(0x0048_9430, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Answer(0x0048_ade0, &[Sample(4)]),
                Answer(0x0050_0940, &[At(5)]),
                Answer(0x0048_ae30, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(7, 8),
                Region(6, 8),
                Region(12, 8),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), At(7)),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), At(12)),
                Answer(0x0048_9430, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(0x400)]),
                Answer(0x0048_ade0, &[Sample(4)]),
                Answer(0x0050_0940, &[At(5)]),
                Answer(0x0048_ae30, &[Sample(10), Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_texture_swap_compare_component_paths() {
    Diff::new(
        entry!(0x0048_ac40, record_values::tes_model_texture_swap_compare_component(Ptr, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9480, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6)]),
                Answer(0x005a_e380, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), Zero]),
                Answer(0x005a_e380, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 9),
                Region(21, 9),
                Region(18, 8),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), At(18)),
                Set32(Member(9, 0), At(19)),
                Set32(Member(21, 0), Zero),
                Set32(Member(19, 0), Zero),
                Set8(Member(21, 8), Bits(0x80)),
                Set8(Member(19, 8), Bits(0x80)),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), At(21)]),
                Answer(0x0040_4dc0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 9),
                Region(21, 9),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), At(19)),
                Set32(Member(21, 0), Zero),
                Set32(Member(19, 0), Zero),
                Set8(Member(21, 8), Bits(0x80)),
                Set8(Member(19, 8), Bits(0x80)),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), At(21)]),
                Answer(0x0040_4dc0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 8),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Bits(0x3439_0000)),
                Set32(Member(9, 0), At(19)),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), Zero]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 8),
                Region(21, 4),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Bits(0x3439_0000)),
                Set32(Member(9, 0), At(19)),
                Set32(Member(21, 0), Zero),
                Set32(Member(19, 0), Bits(8)),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), At(21)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 8),
                Region(21, 9),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), At(19)),
                Set32(Member(21, 0), Zero),
                Set32(Member(19, 0), Zero),
                Set8(Member(21, 8), Zero),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), At(21)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(8, 8),
                Region(10, 9),
                Region(12, 9),
                Region(9, 8),
                Region(19, 9),
                Region(21, 9),
                Set32(Member(8, 4), At(9)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(10, 0), Bits(1)),
                Set8(Member(12, 8), Bits(0x80)),
                Set8(Member(10, 8), Bits(0x80)),
                Set32(Member(9, 4), Bits(0x3439_0000)),
                Set32(Member(9, 0), At(19)),
                Set32(Member(21, 0), Zero),
                Set32(Member(19, 0), Zero),
                Set8(Member(21, 8), Bits(0x40)),
                Set8(Member(19, 8), Bits(0x80)),
                Answer(0x0048_9480, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[Sample(4), Sample(6), At(8)]),
                Answer(0x005a_e380, &[Zero, Zero]),
                Answer(0x0048_ad70, &[At(12), At(21)]),
                Answer(0x0040_4dc0, &[Zero, Bits(0x20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_model_texture_swap_get_tex_swap_paths() {
    Diff::new(
        entry!(0x0048_ad70, record_values::tes_model_texture_swap_get_tex_swap(Ptr, i32) -> u32),
    )
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(u32::MAX)])],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Region(2, 8),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Answer(0x0050_0940, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Region(2, 8),
                Region(4, 8),
                Region(3, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 4), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 4), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Region(2, 8),
                Region(4, 8),
                Region(3, 8),
                Region(7, 8),
                Region(6, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 4), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(3, 0), At(7)),
                Set32(Member(7, 4), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0xfeff_ffff)]),
                Region(2, 8),
                Region(4, 8),
                Region(3, 8),
                Region(7, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 4), Zero),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), At(7)),
                Set32(Member(7, 4), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0adf_317a)]),
                Region(2, 8),
                Region(4, 8),
                Region(3, 8),
                Region(7, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(4, 4), Bits(0x400)),
                Set32(Member(3, 4), Bits(0x3433_0000)),
                Set32(Member(3, 0), At(7)),
                Set32(Member(7, 4), Bits(0x0adf_317a)),
                Answer(0x0050_0940, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_reaction_form_copy_component_paths() {
    Diff::new(entry!(
        0x0048_bd50,
        record_values::tes_reaction_form_copy_component(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 4),
                Set32(Member(5, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[Zero, At(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(6, 0xc),
                Region(7, 0xc),
                Region(4, 8),
                Region(16, 4),
                Set32(Member(5, 0), At(6)),
                Set32(Member(4, 4), Zero),
                Set32(Member(5, 4), At(16)),
                Set32(Member(16, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), At(5)]),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0090_5820, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(6, 0xc),
                Region(7, 0xc),
                Region(4, 8),
                Set32(Member(5, 0), At(6)),
                Set32(Member(4, 4), Zero),
                Set32(Member(5, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), At(5)]),
                Answer(0x0040_1000, &[At(7)]),
                Answer(0x0090_5820, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(6, 0xc),
                Region(7, 0xc),
                Region(4, 8),
                Region(16, 8),
                Region(17, 0xc),
                Region(18, 0xc),
                Region(15, 8),
                Region(27, 4),
                Set32(Member(5, 0), At(6)),
                Set32(Member(4, 4), At(15)),
                Set32(Member(5, 4), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(15, 4), Zero),
                Set32(Member(16, 4), At(27)),
                Set32(Member(27, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), At(5)]),
                Answer(0x0040_1000, &[At(7), At(18)]),
                Answer(0x0090_5820, &[Sample(14), Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(5, 8),
                Region(6, 0xc),
                Region(7, 0xc),
                Region(4, 8),
                Region(16, 8),
                Region(17, 0xc),
                Region(18, 0xc),
                Region(15, 8),
                Set32(Member(5, 0), At(6)),
                Set32(Member(4, 4), At(15)),
                Set32(Member(5, 4), At(16)),
                Set32(Member(16, 0), At(17)),
                Set32(Member(15, 4), Zero),
                Set32(Member(16, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0048_bb10, &[Sample(3)]),
                Answer(0x0071_7e50, &[At(4), At(5)]),
                Answer(0x0040_1000, &[At(7), At(18)]),
                Answer(0x0090_5820, &[Sample(14), Sample(25)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_reaction_form_compare_component_paths() {
    Diff::new(
        entry!(0x0048_be40, record_values::tes_reaction_form_compare_component(Ptr, u32) -> bool),
    )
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
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[Bits(0x0008_0000), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(14, 8),
                Region(13, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), At(13)),
                Set32(Member(3, 4), At(14)),
                Set32(Member(14, 0), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(14, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[At(3), At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(14, 8),
                Region(13, 8),
                Region(15, 0xc),
                Region(16, 0xc),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), At(13)),
                Set32(Member(3, 4), At(14)),
                Set32(Member(14, 0), At(15)),
                Set32(Member(13, 0), At(16)),
                Set32(Member(15, 0), Zero),
                Set32(Member(16, 0), Zero),
                Set32(Member(15, 4), Bits(1)),
                Set32(Member(16, 4), Bits(1)),
                Set32(Member(15, 8), Zero),
                Set32(Member(16, 8), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(14, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[At(3), At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(14, 4),
                Region(13, 4),
                Region(15, 8),
                Region(16, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), At(13)),
                Set32(Member(3, 4), At(14)),
                Set32(Member(14, 0), At(15)),
                Set32(Member(13, 0), At(16)),
                Set32(Member(15, 0), Zero),
                Set32(Member(16, 0), Zero),
                Set32(Member(15, 4), Bits(0x11)),
                Set32(Member(16, 4), Bits(1)),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[At(3), At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(14, 4),
                Region(13, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), At(13)),
                Set32(Member(3, 4), At(14)),
                Set32(Member(14, 0), Bits(0x343f_0000)),
                Set32(Member(13, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[At(3), At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(23, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), Bits(0x3447_0000)),
                Set32(Member(3, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(0x80)]),
                Answer(0x0071_7e50, &[At(3), At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesreactionform_invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0048_c9d0,
        record_values::tesreactionform_invoke_frame_bytes(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_fdfc), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(5, 4),
                Set32(Member(0, 4), At(5)),
                Set32(Member(0, 8), Zero),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0086_5f20, &[Sample(4)]),
                Answer(0x0086_5df0, &[Sample(7)]),
                Answer(0x0086_5e50, &[Sample(8), Sample(9)]),
                Answer(0x0086_5ff0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Bits(0xffff_fffc), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0086_5f20, &[Sample(4)]),
                Answer(0x0086_5ff0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(5, 4),
                Region(10, 8),
                Set32(Member(0, 4), At(5)),
                Set32(Member(0, 8), At(10)),
                Set32(Member(10, 0), Zero),
                Set32(Member(10, 4), Zero),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0086_5f20, &[Sample(4)]),
                Answer(0x0086_5df0, &[Sample(7)]),
                Answer(0x0086_5e50, &[Sample(8), Sample(9)]),
                Answer(0x0086_5ff0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_spell_list_compare_component_paths() {
    Diff::new(
        entry!(0x0048_d700, record_values::tes_spell_list_compare_component(Ptr, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[Zero, Sample(10)]),
                Answer(0x005a_e380, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(6, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[At(3)]),
                Answer(0x0048_d830, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(6, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[At(3), Sample(10)]),
                Answer(0x0048_d830, &[Bits(0x80)]),
                Answer(0x005a_e380, &[Bits(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(6, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[At(3), Sample(10)]),
                Answer(0x0048_d830, &[Bits(0x80)]),
                Answer(0x005a_e380, &[Bits(1), Sample(20)]),
                Answer(0x0048_d150, &[Zero, Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(6, 8),
                Region(12, 8),
                Region(15, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[At(3), Sample(10)]),
                Answer(0x0048_d830, &[Bits(0x80)]),
                Answer(0x005a_e380, &[Bits(1), Sample(20)]),
                Answer(0x0048_d150, &[At(12), Sample(19)]),
                Answer(0x0048_d880, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(6, 8),
                Region(12, 8),
                Region(15, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0071_7e50, &[At(3), Sample(10)]),
                Answer(0x0048_d830, &[Bits(0x80)]),
                Answer(0x005a_e380, &[Bits(1)]),
                Answer(0x0048_d150, &[At(12)]),
                Answer(0x0048_d880, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_free_node_paths() {
    Diff::new(entry!(0x004a_4650, record_values::update_free_node(Ptr)))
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
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(2, 0), Zero),
                    Answer(0x004a_4930, &[Sample(3), Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_read_global_paths() {
    Diff::new(entry!(0x004a_9050, record_values::tes_read_global() -> i32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Region(6, 0x10),
                    Region(10, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Set32(Member(6, 0xc), Bits(0x3c)),
                    Answer(0x0043_d4d0, &[At(0), At(10)]),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x004f_d3e0, &[Bits(0x3436_0000)]),
                    Answer(0x0058_6390, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x0043_d4d0, &[At(0)]),
                    Answer(0x005f_36f0, &[Bits(0x400)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x0043_d4d0, &[At(0)]),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x0043_d4d0, &[At(0)]),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x004f_d3e0, &[Bits(0x3420_0000)]),
                    Answer(
                        0x0058_6390,
                        &[Bits(0x8000_0000), Bits(0x3420_0000), Bits(1), Zero],
                    ),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Region(6, 0x10),
                    Region(12, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Set32(Member(6, 0xc), Bits(0x4000_003c)),
                    Answer(0x0043_d4d0, &[At(0), At(12)]),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x004f_d3e0, &[Bits(0x3436_0000)]),
                    Answer(0x0058_6390, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_limit_paths() {
    Diff::new(entry!(0x004b_10d0, record_values::get_limit(i32) -> u32))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x4000_0000)])],
                &[Arguments(&[Bits(1)]), Set16(Global(0x0118_8ece), Sample(1))],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn misc_stat_manager_mod_val_paths() {
    Diff::new(entry!(
        0x004d_5e10,
        record_values::misc_stat_manager_mod_val(i32, i32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Bits(0x4000_0000), Zero])],
            &[
                Arguments(&[Bits(0x4000_0000), Bits(0x8000_0000)]),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0xc000_0001), Bits(0x8000_0000)]),
                Set32(Global(0x011c_6d54), Zero),
                Answer(0x005b_5e40, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0xc000_0001), Bits(0x8000_0000)]),
                Region(2, 8),
                Set32(Global(0x011c_6d54), At(2)),
                Answer(0x005f_5950, &[Sample(4)]),
                Answer(0x004d_5e00, &[Sample(5)]),
                Answer(0x00a0_9030, &[Sample(6)]),
                Answer(0x00a0_3c90, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0xc000_0001), Bits(0x8000_0000)]),
                Region(2, 8),
                Set32(Global(0x011c_6d54), At(2)),
                Answer(0x005f_5950, &[Sample(4)]),
                Answer(0x004d_5e00, &[Sample(5)]),
                Answer(0x00a0_9030, &[Sample(6)]),
                Answer(0x00a0_3c90, &[Bits(1)]),
                Answer(0x007d_dad0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_form_start_form_paths() {
    Diff::new(entry!(0x004f_a1a0, record_values::tes_form_start_form(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_9140, &[Zero]),
                    Answer(0x0048_5680, &[Sample(33)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(17, 8),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(17)),
                    Set32(Member(17, 0), Zero),
                    Set32(Member(17, 4), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_9140, &[At(2)]),
                    Answer(0x0048_5680, &[Sample(33)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(17, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(2, 4), At(17)),
                    Set32(Member(17, 0), Zero),
                    Set32(Member(17, 4), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_9140, &[At(2)]),
                    Answer(0x0048_5680, &[Sample(33)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(17, 8),
                    Region(18, 8),
                    Region(22, 0x23),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(2, 4), At(17)),
                    Set32(Member(17, 0), At(18)),
                    Set32(Member(18, 4), Bits(1)),
                    Set32(Member(17, 4), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_9140, &[At(2)]),
                    Answer(0x0044_a670, &[Bits(1), Sample(21), Bits(0x20)]),
                    Answer(0x0040_1000, &[At(22)]),
                    Answer(0x0040_6d30, &[Sample(25)]),
                    Answer(0x0048_56f0, &[Sample(29)]),
                    Answer(0x0040_1030, &[Sample(30)]),
                    Answer(0x008d_0600, &[Sample(31)]),
                    Answer(0x0048_5680, &[Sample(33)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(17, 8),
                    Region(18, 8),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(2, 4), At(17)),
                    Set32(Member(17, 0), At(18)),
                    Set32(Member(18, 4), Bits(1)),
                    Set32(Member(17, 4), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_9140, &[At(2)]),
                    Answer(0x0044_a670, &[Zero]),
                    Answer(0x0048_5680, &[Sample(33)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn test_first_node_paths() {
    Diff::new(entry!(0x004f_a390, record_values::test_first_node(Ptr, u32) -> bool))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0xffff_ffe0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0xffff_ffe0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[Bits(1)]),
                    Answer(0x005a_e380, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[Zero]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 8),
                    Region(0, 0x24),
                    Region(6, 8),
                    Region(7, 8),
                    Region(16, 8),
                    Region(15, 8),
                    Set32(Member(3, 0), At(6)),
                    Set32(Member(0, 0x1c), At(7)),
                    Set8(Member(6, 0), Bits(0x80)),
                    Set8(Member(7, 0), Bits(0x80)),
                    Set8(Member(6, 1), Bits(0x80)),
                    Set8(Member(7, 1), Bits(0x80)),
                    Set32(Member(0, 0x20), At(15)),
                    Set32(Member(3, 4), At(16)),
                    Set32(Member(16, 0), Zero),
                    Set32(Member(15, 0), Zero),
                    Set32(Member(16, 4), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[At(3)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0040_8b20, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 8),
                    Region(0, 0x24),
                    Region(6, 8),
                    Region(7, 8),
                    Region(16, 4),
                    Region(15, 4),
                    Set32(Member(3, 0), At(6)),
                    Set32(Member(0, 0x1c), At(7)),
                    Set8(Member(6, 0), Bits(0x80)),
                    Set8(Member(7, 0), Bits(0x80)),
                    Set8(Member(6, 1), Bits(0x80)),
                    Set8(Member(7, 1), Bits(0x80)),
                    Set32(Member(0, 0x20), At(15)),
                    Set32(Member(3, 4), At(16)),
                    Set32(Member(16, 0), Zero),
                    Set32(Member(15, 0), Bits(0x0002_0000)),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[At(3)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0040_8b20, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 8),
                    Region(0, 0x24),
                    Region(6, 8),
                    Region(7, 8),
                    Region(16, 4),
                    Region(15, 4),
                    Region(17, 4),
                    Region(18, 4),
                    Set32(Member(3, 0), At(6)),
                    Set32(Member(0, 0x1c), At(7)),
                    Set8(Member(6, 0), Bits(0x80)),
                    Set8(Member(7, 0), Bits(0x80)),
                    Set8(Member(6, 1), Bits(0x80)),
                    Set8(Member(7, 1), Bits(0x80)),
                    Set32(Member(0, 0x20), At(15)),
                    Set32(Member(3, 4), At(16)),
                    Set32(Member(16, 0), At(17)),
                    Set32(Member(15, 0), At(18)),
                    Set8(Member(17, 0), Bits(0x80)),
                    Set8(Member(18, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[At(3)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0040_8b20, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 8),
                    Region(0, 0x24),
                    Region(6, 8),
                    Region(7, 8),
                    Region(16, 4),
                    Region(15, 4),
                    Region(17, 8),
                    Region(18, 8),
                    Set32(Member(3, 0), At(6)),
                    Set32(Member(0, 0x1c), At(7)),
                    Set8(Member(6, 0), Bits(0x80)),
                    Set8(Member(7, 0), Bits(0x80)),
                    Set8(Member(6, 1), Bits(0x80)),
                    Set8(Member(7, 1), Bits(0x80)),
                    Set32(Member(0, 0x20), At(15)),
                    Set32(Member(3, 4), At(16)),
                    Set32(Member(16, 0), At(17)),
                    Set32(Member(15, 0), At(18)),
                    Set8(Member(17, 0), Zero),
                    Set8(Member(18, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[At(3)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0040_8b20, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(3, 8),
                    Region(0, 0x24),
                    Region(6, 8),
                    Region(7, 8),
                    Region(16, 4),
                    Region(15, 4),
                    Region(17, 8),
                    Region(18, 8),
                    Set32(Member(3, 0), At(6)),
                    Set32(Member(0, 0x1c), At(7)),
                    Set8(Member(6, 0), Bits(0x80)),
                    Set8(Member(7, 0), Bits(0x80)),
                    Set8(Member(6, 1), Bits(0x80)),
                    Set8(Member(7, 1), Bits(0x80)),
                    Set32(Member(0, 0x20), At(15)),
                    Set32(Member(3, 4), At(16)),
                    Set32(Member(16, 0), At(17)),
                    Set32(Member(15, 0), At(18)),
                    Set8(Member(17, 0), Zero),
                    Set8(Member(18, 0), Zero),
                    Set8(Member(17, 1), Bits(0x80)),
                    Set8(Member(18, 1), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0040_9140, &[At(3)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0040_8b20, &[Zero, Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_string_length_paths() {
    Diff::new(entry!(
        0x004f_a970,
        record_values::invoke_string_length(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_9140, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 8),
                Region(9, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0040_9140, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 8),
                Region(9, 8),
                Region(10, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0040_9140, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 8),
                Region(9, 8),
                Region(10, 8),
                Set32(Member(3, 0), Zero),
                Set32(Global(0x011c_3b3c), Sample(7)),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x0040_9140, &[At(3)]),
                Answer(0x0044_a670, &[Bits(1)]),
                Answer(0x0044_42c0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 8),
                Region(9, 8),
                Region(10, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(9)),
                Set32(Member(9, 0), At(10)),
                Set32(Member(10, 4), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x0040_9140, &[At(3)]),
                Answer(0x0044_a670, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_ammo_copy_from_form_paths() {
    Diff::new(entry!(
        0x0050_3510,
        record_values::tes_ammo_copy_from_form(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xd0),
                Region(14, 8),
                Region(24, 8),
                Set32(Member(14, 4), Zero),
                Set32(Member(14, 0), Zero),
                Set32(Member(24, 4), Zero),
                Set32(Member(24, 0), Bits(0x0080_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5), Sample(7)]),
                Answer(0x0098_4230, &[Sample(6)]),
                Answer(0x0040_1170, &[Sample(8)]),
                Answer(0x004f_15a0, &[Sample(9)]),
                Answer(0x0040_37f0, &[Sample(11), Sample(13)]),
                Answer(0x0092_3000, &[At(14), At(24), Sample(27)]),
                Answer(0x0090_5820, &[Sample(28)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xd0),
                Region(14, 8),
                Region(19, 8),
                Region(24, 8),
                Set32(Member(14, 4), Bits(0x0200_0000)),
                Set32(Member(14, 0), Bits(0x20)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Set32(Member(24, 4), Zero),
                Set32(Member(24, 0), Bits(0x0080_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5), Sample(7)]),
                Answer(0x0098_4230, &[Sample(6)]),
                Answer(0x0040_1170, &[Sample(8)]),
                Answer(0x004f_15a0, &[Sample(9)]),
                Answer(0x0040_37f0, &[Sample(11), Sample(13)]),
                Answer(
                    0x0092_3000,
                    &[At(14), Sample(17), At(19), At(24), Sample(27)],
                ),
                Answer(0x0063_f7b0, &[Sample(18)]),
                Answer(0x0090_5820, &[Sample(28)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xd0),
                Region(14, 8),
                Region(19, 8),
                Set32(Member(14, 4), Bits(0x0200_0000)),
                Set32(Member(14, 0), Bits(0x20)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5), Sample(7)]),
                Answer(0x0098_4230, &[Sample(6)]),
                Answer(0x0040_1170, &[Sample(8)]),
                Answer(0x004f_15a0, &[Sample(9)]),
                Answer(0x0040_37f0, &[Sample(11), Sample(13)]),
                Answer(0x0092_3000, &[At(14), Sample(17), At(19), Zero]),
                Answer(0x0063_f7b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xd0),
                Region(14, 8),
                Region(19, 8),
                Region(24, 8),
                Region(25, 8),
                Set32(Member(14, 4), Bits(0x0200_0000)),
                Set32(Member(14, 0), Bits(0x20)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Set32(Member(24, 4), At(25)),
                Set32(Member(24, 0), Bits(0x0080_0000)),
                Set32(Member(25, 4), Zero),
                Set32(Member(25, 0), Bits(0x400)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5), Sample(7)]),
                Answer(0x0098_4230, &[Sample(6)]),
                Answer(0x0040_1170, &[Sample(8)]),
                Answer(0x004f_15a0, &[Sample(9)]),
                Answer(0x0040_37f0, &[Sample(11), Sample(13)]),
                Answer(
                    0x0092_3000,
                    &[At(14), Sample(17), At(19), At(24), Sample(27), Sample(31)],
                ),
                Answer(0x0063_f7b0, &[Sample(18)]),
                Answer(0x0090_5820, &[Sample(28), Sample(32)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xd0),
                Region(14, 8),
                Region(19, 8),
                Region(24, 8),
                Region(25, 8),
                Set32(Member(14, 4), Bits(0x0200_0000)),
                Set32(Member(14, 0), Bits(0x20)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Set32(Member(24, 4), At(25)),
                Set32(Member(24, 0), Bits(0x0080_0000)),
                Set32(Member(25, 4), Zero),
                Set32(Member(25, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_3650, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5), Sample(7)]),
                Answer(0x0098_4230, &[Sample(6)]),
                Answer(0x0040_1170, &[Sample(8)]),
                Answer(0x004f_15a0, &[Sample(9)]),
                Answer(0x0040_37f0, &[Sample(11), Sample(13)]),
                Answer(
                    0x0092_3000,
                    &[At(14), Sample(17), At(19), At(24), Sample(27)],
                ),
                Answer(0x0063_f7b0, &[Sample(18)]),
                Answer(0x0090_5820, &[Sample(28)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_ammo_build_menu_string_paths() {
    Diff::new(entry!(
        0x0050_3a70,
        record_values::tes_ammo_build_menu_string(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Answer(0x0092_3000, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(4, 8),
                Region(7, 4),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0092_3000, &[At(4)]),
                Answer(0x0059_a1e0, &[Sample(6), Sample(8)]),
                Answer(0x0044_a670, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(4, 8),
                Region(7, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(7)),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Set32(Member(7, 4), Zero),
                Answer(0x0092_3000, &[At(4)]),
                Answer(0x0059_a1e0, &[Sample(6), Sample(8), Sample(14), Sample(16)]),
                Answer(0x0044_a670, &[Zero, Bits(1)]),
                Answer(0x0040_6d50, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(4, 8),
                Region(7, 8),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(7)),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Set32(Member(7, 4), Zero),
                Answer(0x0092_3000, &[At(4)]),
                Answer(0x0059_a1e0, &[Sample(6), Sample(8), Sample(14), Sample(16)]),
                Answer(0x0044_a670, &[Bits(0x8000_0000), Bits(1)]),
                Answer(0x0040_6d50, &[Sample(12), Sample(18), Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_furniture_get_marker_target_offset_paths() {
    Diff::new(entry!(0x0050_9920, record_values::tes_furniture_get_marker_target_offset(Ptr, Ptr, u32, f32) -> Ptr)).family_with_doubles(&FORMS).with_paths(&[&[Arguments(&[Sample(0), At(1), Bits(0x2ffe_7500), Sample(3)]), Region(1,0xc), Set32(Global(0x011f_426c),Sample(4)), Set32(Global(0x011f_4270),Sample(5)), Set32(Global(0x011f_4274),Sample(6))], &[Arguments(&[Sample(0), At(1), Zero, Sample(3)]), Region(1,0xc), Set32(Global(0x011f_426c),Sample(4)), Set32(Global(0x011f_4270),Sample(5)), Set32(Global(0x011f_4274),Sample(6))], &[Arguments(&[Sample(0), At(1), Bits(1), Sample(3)]), Region(8,4), Region(11,4), Region(14,4), Region(1,0xc), Set32(Global(0x011f_426c),Sample(4)), Set32(Global(0x011f_4270),Sample(5)), Set32(Global(0x011f_4274),Sample(6)), Set32(Global(0x0118_9fa0),Sample(7)), Set32(Global(0x0118_9fa4),Sample(10)), Set32(Global(0x0118_9fa8),Sample(13)), Set32(Global(0x0101_2070),Sample(16)), Set32(Global(0x0101_2074),Sample(17)), Answer(0x0040_3e20, &[At(8), At(11), At(14)])]], true).run().assert_same();
}

#[test]
fn query_limit_paths() {
    Diff::new(entry!(0x0050_99c0, record_values::query_limit(Ptr, u32) -> f32))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Bits(0x0ffe_7480)])],
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(3, 4),
                    Set32(Global(0x0118_9fac), Sample(2)),
                    Answer(0x0040_3e20, &[At(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teslandtexture_update_grass_list_paths() {
    Diff::new(entry!(
        0x0054_0de0,
        record_values::teslandtexture_update_grass_list(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Region(11, 8),
                Set32(Member(11, 4), Zero),
                Set32(Member(11, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0089_1170, &[Sample(3), At(11)]),
                Answer(0x0047_0470, &[Sample(4)]),
                Answer(0x0048_51b0, &[Sample(5)]),
                Answer(0x0040_1460, &[Sample(6)]),
                Answer(0x0096_11e0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0089_1170, &[Sample(3), Zero]),
                Answer(0x0047_0470, &[Sample(4)]),
                Answer(0x0048_51b0, &[Sample(5)]),
                Answer(0x0040_1460, &[Sample(6)]),
                Answer(0x0096_11e0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x20),
                Region(0, 0x20),
                Region(11, 8),
                Region(12, 8),
                Set32(Member(11, 4), At(12)),
                Set32(Member(11, 0), Zero),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Bits(0x80)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0089_1170, &[Sample(3), At(11)]),
                Answer(0x0047_0470, &[Sample(4)]),
                Answer(0x0048_51b0, &[Sample(5)]),
                Answer(0x0040_1460, &[Sample(6)]),
                Answer(0x0096_11e0, &[Sample(9)]),
                Answer(0x0090_5820, &[Sample(14), Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_land_texture_save_paths() {
    Diff::new(entry!(
        0x0054_1440,
        record_values::tes_land_texture_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(3, 0x10),
                Set32(Member(0, 0x18), At(3)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(8)]),
                Answer(0x0048_58f0, &[Sample(12)]),
                Answer(0x0089_1170, &[Zero]),
                Answer(0x0048_5680, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(8)]),
                Answer(0x0048_58f0, &[Sample(12)]),
                Answer(0x0089_1170, &[Zero]),
                Answer(0x0048_5680, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2), Sample(7)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0048_5990, &[Sample(8)]),
                Answer(0x0048_58f0, &[Sample(12)]),
                Answer(0x0089_1170, &[Zero]),
                Answer(0x0048_5680, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2), Sample(10)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(8)]),
                Answer(0x0048_58f0, &[Sample(12)]),
                Answer(0x0089_1170, &[Zero]),
                Answer(0x0048_5680, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(13, 8),
                Region(15, 0x10),
                Region(14, 8),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(13, 4), At(14)),
                Set32(Member(13, 0), At(15)),
                Set32(Member(14, 4), Zero),
                Set32(Member(14, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(8)]),
                Answer(0x0048_58f0, &[Sample(12)]),
                Answer(0x0089_1170, &[At(13)]),
                Answer(0x0048_5910, &[Sample(17)]),
                Answer(0x0048_5680, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesweather_invoke_operator_delete_paths() {
    Diff::new(entry!(
        0x0058_1f50,
        record_values::tesweather_invoke_operator_delete(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0047_0470, &[Sample(7)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Zero),
                Answer(0x0040_1030, &[Sample(2), Sample(5)]),
                Answer(0x0047_0470, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(3, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0), Zero),
                Answer(0x0040_1030, &[Sample(2)]),
                Answer(0x0047_0470, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesweatherlist_invoke_operator_delete_paths() {
    Diff::new(entry!(
        0x0058_2780,
        record_values::tesweatherlist_invoke_operator_delete(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0047_0470, &[Sample(7)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 4), Zero),
                Answer(0x0040_1030, &[Sample(2), Sample(5)]),
                Answer(0x0047_0470, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgslistform_update_list_add_tail_paths() {
    Diff::new(entry!(
        0x0058_fb30,
        record_values::bgslistform_update_list_add_tail(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[At(3)]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[Zero]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Set32(Member(3, 4), At(4)),
                Set32(Member(3, 0), Zero),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[At(3), Sample(6)]),
                Answer(0x0090_5820, &[Sample(7)]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Bits(0x2000_0000)),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[At(3), Sample(6)]),
                Answer(0x0090_5820, &[Sample(7)]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Region(8, 8),
                Set32(Member(3, 4), At(4)),
                Set32(Member(3, 0), Bits(0x2000_0000)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(4, 0), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[At(3), Sample(6), Sample(10)]),
                Answer(0x0090_5820, &[Sample(7), Sample(11)]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 8),
                Region(4, 8),
                Set32(Member(3, 4), At(4)),
                Set32(Member(3, 0), Bits(0x2000_0000)),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Bits(0x0400_0000)),
                Answer(0x00ec_43fb, &[Bits(0x4000_0000)]),
                Answer(0x0050_0940, &[At(3), Sample(6), Sample(10)]),
                Answer(0x0090_5820, &[Sample(7), Sample(11)]),
                Answer(0x0048_51b0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgslistform_test_list_count_paths() {
    Diff::new(entry!(0x0058_fbc0, record_values::bgslistform_test_list_count(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5)]),
                    Answer(0x005a_e380, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(
                        0x0050_0940,
                        &[Sample(3), Sample(5), Zero, Bits(0x0020_0000)],
                    ),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(7, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(
                        0x0050_0940,
                        &[Sample(3), Sample(5), At(7), Bits(0x0020_0040)],
                    ),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(7, 0), Bits(0x40)),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(8, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Region(9, 8),
                    Set32(Member(7, 4), At(9)),
                    Set32(Member(7, 0), Bits(0x0004_0000)),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(8, 0), Bits(0x0004_0000)),
                    Set32(Member(9, 4), Bits(1)),
                    Set32(Member(9, 0), Bits(0x2000)),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(7, 0), Bits(0x0004_0000)),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(8, 0), Bits(0x0004_0000)),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Region(9, 8),
                    Region(11, 8),
                    Set32(Member(7, 4), At(9)),
                    Set32(Member(7, 0), Bits(0x0004_0000)),
                    Set32(Member(8, 4), At(11)),
                    Set32(Member(8, 0), Bits(0x0004_0000)),
                    Set32(Member(9, 4), Bits(1)),
                    Set32(Member(9, 0), Bits(0x2000)),
                    Set32(Member(11, 4), Bits(0x343b_0000)),
                    Set32(Member(11, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Region(9, 8),
                    Region(11, 8),
                    Region(13, 8),
                    Region(15, 8),
                    Set32(Member(7, 4), At(9)),
                    Set32(Member(7, 0), Bits(0x0004_0000)),
                    Set32(Member(8, 4), At(11)),
                    Set32(Member(8, 0), Bits(0x0004_0000)),
                    Set32(Member(9, 4), At(13)),
                    Set32(Member(9, 0), Zero),
                    Set32(Member(11, 4), At(15)),
                    Set32(Member(11, 0), Zero),
                    Set32(Member(13, 4), Bits(0x0400_0000)),
                    Set32(Member(13, 0), Zero),
                    Set32(Member(15, 4), Zero),
                    Set32(Member(15, 0), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(7, 8),
                    Region(8, 8),
                    Region(9, 8),
                    Region(11, 8),
                    Set32(Member(7, 4), At(9)),
                    Set32(Member(7, 0), Bits(0x0004_0000)),
                    Set32(Member(8, 4), At(11)),
                    Set32(Member(8, 0), Bits(0x0004_0000)),
                    Set32(Member(9, 4), Zero),
                    Set32(Member(9, 0), Bits(0x0100_0000)),
                    Set32(Member(11, 4), Bits(0x343f_0000)),
                    Set32(Member(11, 0), Bits(0x0100_0000)),
                    Answer(0x00ec_43fb, &[Bits(0x20)]),
                    Answer(0x0050_0940, &[Sample(3), Sample(5), At(7), At(8)]),
                    Answer(0x005a_e380, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(21)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgslistform_start_form_paths() {
    Diff::new(entry!(
        0x0058_fcc0,
        record_values::bgslistform_start_form(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[At(2)]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[Zero]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 0x10),
                Region(3, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[At(2)]),
                Answer(0x0048_5910, &[Sample(6)]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 0x10),
                Set32(Member(2, 4), Zero),
                Set32(Member(2, 0), At(4)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[At(2)]),
                Answer(0x0048_5910, &[Sample(6)]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 0x10),
                Region(3, 8),
                Region(8, 0x10),
                Region(7, 8),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(3, 4), At(7)),
                Set32(Member(3, 0), At(8)),
                Set32(Member(7, 4), Zero),
                Set32(Member(7, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[At(2)]),
                Answer(0x0048_5910, &[Sample(6), Sample(10)]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 0x10),
                Region(3, 8),
                Region(8, 0x10),
                Set32(Member(2, 4), At(3)),
                Set32(Member(2, 0), At(4)),
                Set32(Member(3, 4), Zero),
                Set32(Member(3, 0), At(8)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0050_0940, &[At(2)]),
                Answer(0x0048_5910, &[Sample(6), Sample(10)]),
                Answer(0x0048_5680, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_list_form_get_item_index_paths() {
    Diff::new(entry!(0x0058_ff60, record_values::bgs_list_form_get_item_index(Ptr, u32) -> i32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0050_0940, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0050_0940, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Zero),
                    Answer(0x0050_0940, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(2, 0), Bits(0x0004_0000)),
                    Answer(0x0050_0940, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(5, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x0004_0000)),
                    Set32(Member(3, 4), At(5)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), Zero),
                    Answer(0x0050_0940, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x0004_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Bits(0x0010_0000)),
                    Answer(0x0050_0940, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x0010_0000)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x0004_0000)),
                    Set32(Member(3, 4), Bits(0x3433_0000)),
                    Set32(Member(3, 0), Bits(0x0010_0000)),
                    Answer(0x0050_0940, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_base_save_paths() {
    Diff::new(entry!(
        0x0059_0080,
        record_values::invoke_base_save(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffe0), Sample(1)]),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0086_5e50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(8, 8),
                Set32(Member(0, 0x20), Bits(2)),
                Set32(Member(0, 0x1c), At(8)),
                Answer(0x0048_4d60, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0086_5e50, &[Sample(5)]),
                Answer(0x0086_5df0, &[Sample(9), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_message_save_paths() {
    Diff::new(entry!(0x0059_0bc0, record_values::bgs_message_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(5, 0x10),
                    Region(0, 0x40),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Bits(1), At(5)]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[Zero]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[Zero]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9)]),
                    Answer(0x0059_0d00, &[Bits(1)]),
                    Answer(0x0043_6aa0, &[Zero]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Set32(Member(13, 4), Zero),
                    Set32(Member(13, 0), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Region(15, 4),
                    Region(14, 8),
                    Set32(Member(13, 4), At(14)),
                    Set32(Member(13, 0), At(15)),
                    Set32(Member(15, 0), Bits(1)),
                    Set32(Member(14, 4), Zero),
                    Set32(Member(14, 0), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0044_a670, &[Sample(17)]),
                    Answer(0x0048_56f0, &[Sample(18)]),
                    Answer(0x0068_0910, &[Sample(20)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Region(15, 4),
                    Set32(Member(13, 4), Zero),
                    Set32(Member(13, 0), At(15)),
                    Set32(Member(15, 0), Bits(1)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0044_a670, &[Sample(17)]),
                    Answer(0x0048_56f0, &[Sample(18)]),
                    Answer(0x0068_0910, &[Sample(20)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Region(15, 4),
                    Region(14, 8),
                    Region(22, 4),
                    Region(21, 8),
                    Set32(Member(13, 4), At(14)),
                    Set32(Member(13, 0), At(15)),
                    Set32(Member(15, 0), Bits(1)),
                    Set32(Member(14, 4), At(21)),
                    Set32(Member(14, 0), At(22)),
                    Set32(Member(22, 0), Bits(1)),
                    Set32(Member(21, 4), Zero),
                    Set32(Member(21, 0), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0044_a670, &[Sample(17), Sample(24)]),
                    Answer(0x0048_56f0, &[Sample(18), Sample(25)]),
                    Answer(0x0068_0910, &[Sample(20), Sample(27)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Region(15, 4),
                    Region(14, 8),
                    Region(22, 4),
                    Set32(Member(13, 4), At(14)),
                    Set32(Member(13, 0), At(15)),
                    Set32(Member(15, 0), Bits(1)),
                    Set32(Member(14, 4), Zero),
                    Set32(Member(14, 0), At(22)),
                    Set32(Member(22, 0), Bits(1)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0044_a670, &[Sample(17), Sample(24)]),
                    Answer(0x0048_56f0, &[Sample(18), Sample(25)]),
                    Answer(0x0068_0910, &[Sample(20), Sample(27)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(13, 8),
                    Region(15, 4),
                    Region(14, 8),
                    Region(22, 4),
                    Set32(Member(13, 4), At(14)),
                    Set32(Member(13, 0), At(15)),
                    Set32(Member(15, 0), Zero),
                    Set32(Member(14, 4), Zero),
                    Set32(Member(14, 0), At(22)),
                    Set32(Member(22, 0), Bits(1)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_2cb0, &[Sample(2)]),
                    Answer(0x0048_7010, &[Sample(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(12), Sample(19)]),
                    Answer(0x0059_0d00, &[Zero]),
                    Answer(0x0043_6aa0, &[At(13)]),
                    Answer(0x0068_0910, &[Sample(20), Sample(27)]),
                    Answer(0x0044_a670, &[Sample(24)]),
                    Answer(0x0048_56f0, &[Sample(25)]),
                    Answer(0x0048_5680, &[Sample(30)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_caravan_deck_invoke_offset_paths() {
    Diff::new(entry!(
        0x0059_ba80,
        record_values::tes_caravan_deck_invoke_offset(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0059_bb30, &[Zero]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(14)]),
                Answer(0x0048_5680, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(4, 0x10),
                Region(7, 4),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0059_bb30, &[At(3)]),
                Answer(0x0048_5910, &[Sample(6)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5e20, &[Sample(14)]),
                Answer(0x0048_5680, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(4, 0x10),
                Region(7, 4),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0059_bb30, &[At(3)]),
                Answer(0x0048_5910, &[Sample(6)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0050_3210, &[Sample(13)]),
                Answer(0x0048_5e20, &[Sample(14)]),
                Answer(0x0048_5680, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(4, 0x10),
                Region(7, 4),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(7)),
                Set32(Member(7, 0), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0059_bb30, &[At(3)]),
                Answer(0x0048_5910, &[Sample(6)]),
                Answer(0x0040_1500, &[Zero, Bits(1)]),
                Answer(0x0048_5e20, &[Sample(14)]),
                Answer(0x0050_3210, &[Sample(16)]),
                Answer(0x0048_5680, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesloadscreen_invoke_list_append_paths() {
    Diff::new(entry!(
        0x005a_6c70,
        record_values::tesloadscreen_invoke_list_append(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0xffff_ffd0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0xffff_ffd0), Sample(1)]),
                Region(2, 0x34),
                Set32(Member(2, 0x30), Zero),
                Set32(Member(2, 0x2c), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(0xffff_ffd0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0xffff_ffd4)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x34),
                Region(0, 0x34),
                Region(4, 8),
                Set32(Member(2, 0x30), At(4)),
                Set32(Member(2, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x0090_5820, &[Sample(6)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x34),
                Region(0, 0x34),
                Set32(Member(2, 0x30), Zero),
                Set32(Member(2, 0x2c), Bits(0x4000)),
                Set32(Member(0, 0x30), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x0090_5820, &[Sample(6)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x34),
                Region(0, 0x34),
                Region(4, 8),
                Region(7, 8),
                Region(8, 8),
                Set32(Member(2, 0x30), At(4)),
                Set32(Member(2, 0x2c), Bits(0x4000)),
                Set32(Member(0, 0x30), At(7)),
                Set32(Member(4, 4), At(8)),
                Set32(Member(4, 0), Zero),
                Set32(Member(7, 4), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x0090_5820, &[Sample(6), Sample(10)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x34),
                Region(0, 0x34),
                Region(4, 8),
                Region(7, 8),
                Set32(Member(2, 0x30), At(4)),
                Set32(Member(2, 0x2c), Bits(0x4000)),
                Set32(Member(0, 0x30), At(7)),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Bits(2)),
                Set32(Member(7, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x005a_6e50, &[Sample(3)]),
                Answer(0x0090_5820, &[Sample(6), Sample(10)]),
                Answer(0x005f_36f0, &[Sample(14)]),
                Answer(0x008d_7dc0, &[Sample(15)]),
                Answer(0x0048_51b0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesloadscreen_test_list_count_paths() {
    Diff::new(entry!(0x005a_6d30, record_values::tesloadscreen_test_list_count(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x0100_0000)]),
                    Answer(0x005a_e380, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Region(5, 8),
                    Set32(Member(2, 0x30), At(5)),
                    Set32(Member(2, 0x2c), Zero),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x005f_36f0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0xffff_ffd4)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x005f_36f0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Set32(Member(2, 0x30), Zero),
                    Set32(Member(2, 0x2c), Bits(0x20)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x005f_36f0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Region(5, 8),
                    Region(8, 8),
                    Set32(Member(2, 0x30), At(5)),
                    Set32(Member(2, 0x2c), Bits(0x20)),
                    Set32(Member(5, 4), At(8)),
                    Set32(Member(5, 0), Zero),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(8, 0), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1), Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x005f_36f0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Region(5, 8),
                    Set32(Member(2, 0x30), At(5)),
                    Set32(Member(2, 0x2c), Bits(0x20)),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), Bits(0x8000_0000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1), Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x005f_36f0, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Region(5, 8),
                    Set32(Member(2, 0x30), At(5)),
                    Set32(Member(2, 0x2c), Bits(0x20)),
                    Set32(Member(5, 4), Bits(0x3435_0000)),
                    Set32(Member(5, 0), Bits(0x8000_0000)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x34),
                    Region(5, 8),
                    Set32(Member(2, 0x30), At(5)),
                    Set32(Member(2, 0x2c), Bits(0x20)),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005a_e380, &[Bits(1), Bits(1)]),
                    Answer(0x005f_65d0, &[Bits(1)]),
                    Answer(0x0048_5270, &[Bits(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesloadscreen_invoke_operator_delete_paths() {
    Diff::new(entry!(
        0x005a_6e50,
        record_values::tesloadscreen_invoke_operator_delete(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0xffff_ffd4)]),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(1, 8),
                Set32(Member(0, 0x30), At(1)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 0), Zero),
                Answer(0x0040_1030, &[Sample(3)]),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Bits(0x1000_0000)),
                Answer(0x0040_1030, &[Sample(3)]),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(1, 8),
                Region(4, 8),
                Set32(Member(0, 0x30), At(1)),
                Set32(Member(0, 0x2c), Bits(0x1000_0000)),
                Set32(Member(1, 4), At(4)),
                Set32(Member(1, 0), Zero),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x0040_1030, &[Sample(3), Sample(6)]),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(1, 8),
                Set32(Member(0, 0x30), At(1)),
                Set32(Member(0, 0x2c), Bits(0x1000_0000)),
                Set32(Member(1, 4), Zero),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Answer(0x0040_1030, &[Sample(3), Sample(6)]),
                Answer(0x0047_0470, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tessound_query_sound_list_paths() {
    Diff::new(entry!(0x005e_3570, record_values::tessound_query_sound_list(u32) -> u32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Answer(0x0045_c650, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(2, 0), Zero),
                    Answer(0x0045_c650, &[At(2)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Zero),
                    Answer(0x0045_c650, &[At(2)]),
                    Answer(0x0040_8da0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(2, 0), Bits(0x1000_0000)),
                    Answer(0x0045_c650, &[At(2)]),
                    Answer(0x0040_8da0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Region(3, 8),
                    Region(8, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 4), At(8)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(8, 4), Zero),
                    Set32(Member(8, 0), Zero),
                    Answer(0x0045_c650, &[At(2)]),
                    Answer(0x0040_8da0, &[Zero, Bits(1), Sample(11)]),
                    Answer(0x0040_4dc0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Answer(0x0045_c650, &[At(2)]),
                    Answer(0x0040_8da0, &[Zero, Bits(1), Sample(11)]),
                    Answer(0x0040_4dc0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 4), Bits(0x3433_0000)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Answer(0x0045_c650, &[At(2)]),
                    Answer(
                        0x0040_8da0,
                        &[Bits(0x8000_0000), Sample(6), Bits(1), Sample(11)],
                    ),
                    Answer(0x0040_4dc0, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_note_copy_from_form_paths() {
    Diff::new(entry!(
        0x005e_8c00,
        record_values::bgs_note_copy_from_form(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(4)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Zero]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9100, &[Sample(9)]),
                Answer(0x005e_9130, &[Sample(10)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(1)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_91d0, &[Sample(11)]),
                Answer(0x005e_9200, &[Sample(12)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(2)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9160, &[Sample(13)]),
                Answer(0x005e_9190, &[Sample(14)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(19, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), At(19)),
                Set32(Member(18, 0), Zero),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
                Answer(0x005a_e3d0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), Zero),
                Set32(Member(18, 0), Bits(0x200)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
                Answer(0x005a_e3d0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(19, 8),
                Region(22, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), At(19)),
                Set32(Member(18, 0), Bits(0x200)),
                Set32(Member(19, 4), At(22)),
                Set32(Member(19, 0), Zero),
                Set32(Member(22, 4), Zero),
                Set32(Member(22, 0), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
                Answer(0x005a_e3d0, &[Sample(21), Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(18, 8),
                Region(19, 8),
                Region(2, 0x7e),
                Region(0, 0x7e),
                Set32(Member(18, 4), At(19)),
                Set32(Member(18, 0), Bits(0x200)),
                Set32(Member(19, 4), Zero),
                Set32(Member(19, 0), Bits(0x0100_0000)),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005e_8d40, &[Sample(4), Bits(3)]),
                Answer(0x005e_8f90, &[Sample(5)]),
                Answer(0x005e_92a0, &[Sample(6)]),
                Answer(0x005e_92d0, &[Sample(7)]),
                Answer(0x005e_9240, &[Sample(15)]),
                Answer(0x005e_9270, &[Sample(16)]),
                Answer(0x0047_0470, &[Sample(17)]),
                Answer(0x004f_adc0, &[At(18)]),
                Answer(0x005a_e3d0, &[Sample(21), Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsquestobjective_update_target_list_paths() {
    Diff::new(entry!(
        0x005e_c210,
        record_values::bgsquestobjective_update_target_list(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Set8(Member(0, 0x1c), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Set8(Member(0, 0x1c), Zero),
                Answer(0x007d_6bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Region(4, 8),
                Set8(Member(0, 0x1c), Zero),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x007d_6bb0, &[At(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Region(4, 8),
                Region(5, 8),
                Set8(Member(0, 0x1c), Zero),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x007d_6bb0, &[At(4)]),
                Answer(0x0061_0040, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Region(4, 8),
                Set8(Member(0, 0x1c), Zero),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Bits(0x8000_0000)),
                Answer(0x007d_6bb0, &[At(4)]),
                Answer(0x0061_0040, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Region(4, 8),
                Region(5, 8),
                Region(8, 8),
                Set8(Member(0, 0x1c), Zero),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Bits(0x8000_0000)),
                Set32(Member(5, 4), At(8)),
                Set32(Member(5, 0), Zero),
                Set32(Member(8, 4), Zero),
                Set32(Member(8, 0), Zero),
                Answer(0x007d_6bb0, &[At(4)]),
                Answer(0x0061_0040, &[Sample(7), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1d),
                Region(4, 8),
                Region(5, 8),
                Set8(Member(0, 0x1c), Zero),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), Bits(0x8000_0000)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Bits(0x8000_0000)),
                Answer(0x007d_6bb0, &[At(4)]),
                Answer(0x0061_0040, &[Sample(7), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_quest_objective_save_paths() {
    Diff::new(entry!(
        0x005e_c280,
        record_values::bgs_quest_objective_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 8),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Zero),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 8),
                Region(7, 8),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Zero),
                Set32(Member(7, 4), Zero),
                Set32(Member(7, 0), Zero),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[At(6)]),
                Answer(0x0048_3710, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 8),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Bits(0x2000_0000)),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[At(6)]),
                Answer(0x0048_3710, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 8),
                Region(7, 8),
                Region(10, 8),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x2000_0000)),
                Set32(Member(7, 4), At(10)),
                Set32(Member(7, 0), Zero),
                Set32(Member(10, 4), Zero),
                Set32(Member(10, 0), Zero),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[At(6)]),
                Answer(0x0048_3710, &[Sample(9), Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 8),
                Region(7, 8),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x2000_0000)),
                Set32(Member(7, 4), Zero),
                Set32(Member(7, 0), Bits(0x1000_0000)),
                Answer(0x0048_5910, &[Sample(2)]),
                Answer(0x005e_c310, &[Sample(3)]),
                Answer(0x005e_c330, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
                Answer(0x007d_6bb0, &[At(6)]),
                Answer(0x0048_3710, &[Sample(9), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_condition_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x005e_c500,
        record_values::tes_condition_update_frame_bytes(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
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
                Set32(Member(0, 0x20), Bits(1)),
                Answer(0x007d_6bb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 8),
                Region(5, 4),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Answer(0x007d_6bb0, &[At(3)]),
                Answer(0x0061_01b0, &[Sample(6)]),
                Answer(0x0071_7e50, &[Sample(7)]),
                Answer(0x0068_0c30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(3, 8),
                Region(5, 4),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), At(5)),
                Set32(Global(0x011d_ea3c), Sample(12)),
                Set32(Member(5, 0), Zero),
                Answer(0x007d_6bb0, &[At(3)]),
                Answer(0x0061_01b0, &[Sample(6), Sample(11)]),
                Answer(0x0071_7e50, &[Sample(7)]),
                Answer(0x0068_0c30, &[Bits(0x80)]),
                Answer(0x0061_0190, &[Sample(9)]),
                Answer(0x0046_0140, &[Sample(10)]),
                Answer(0x0095_2d60, &[Sample(13)]),
                Answer(0x0090_5820, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x005f_65d0, record_values::get_offset(Ptr, Ptr) -> bool))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(0, 4), Zero),
                ],
                &[Arguments(&[Zero, Bits(0x3431_0000)])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 4),
                    Region(4, 8),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(0, 4), At(4)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(4, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 4),
                    Region(4, 8),
                    Region(6, 4),
                    Set32(Member(0, 0), Bits(0x100)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 4), At(4)),
                    Set32(Member(4, 0), Bits(0x0001_0000)),
                    Set32(Member(4, 4), At(6)),
                    Set32(Member(6, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tescreature_update_offset_paths() {
    Diff::new(entry!(
        0x005f_bdd0,
        record_values::tescreature_update_offset(Ptr, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x151),
                Set8(Member(0, 0x150), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x151),
                Set8(Member(0, 0x150), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Region(3, 4),
                Region(4, 8),
                Set8(Member(0, 0x150), Zero),
                Set32(Member(3, 0), At(4)),
                Answer(0x0071_7e50, &[At(3), Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0046_e8c0, &[Bits(1)]),
                Answer(0x0052_2c00, &[Sample(8)]),
                Answer(0x004a_ae30, &[Zero]),
                Answer(0x0048_1790, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Set8(Member(0, 0x150), Zero),
                Answer(0x0071_7e50, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Region(3, 4),
                Region(4, 8),
                Region(12, 8),
                Region(13, 8),
                Set8(Member(0, 0x150), Zero),
                Set32(Member(3, 0), At(4)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), Zero),
                Answer(0x0071_7e50, &[At(3), Bits(0x343c_0000)]),
                Answer(0x0040_1170, &[Bits(0x28), Zero]),
                Answer(0x0046_e8c0, &[Bits(1)]),
                Answer(0x0052_2c00, &[Sample(8)]),
                Answer(0x004a_ae30, &[Zero]),
                Answer(0x0048_1790, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Region(3, 4),
                Region(4, 8),
                Region(12, 8),
                Set8(Member(0, 0x150), Zero),
                Set32(Member(3, 0), At(4)),
                Set32(Member(12, 0), Zero),
                Set32(Member(12, 4), Zero),
                Answer(0x0071_7e50, &[At(3), Bits(0x343c_0000)]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0046_e8c0, &[Bits(1)]),
                Answer(0x0052_2c00, &[Sample(8)]),
                Answer(0x004a_ae30, &[Zero]),
                Answer(0x0048_1790, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Region(3, 4),
                Region(4, 8),
                Region(12, 8),
                Region(13, 8),
                Set8(Member(0, 0x150), Zero),
                Set32(Member(3, 0), At(4)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), Zero),
                Answer(0x0071_7e50, &[At(3), Bits(0x343c_0000)]),
                Answer(0x0040_1170, &[Bits(0x28), Bits(0x28)]),
                Answer(0x0046_e8c0, &[Bits(1), Zero]),
                Answer(0x0052_2c00, &[Sample(8)]),
                Answer(0x004a_ae30, &[Zero]),
                Answer(0x0048_1790, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x151),
                Region(3, 4),
                Region(4, 8),
                Region(12, 8),
                Region(13, 8),
                Set8(Member(0, 0x150), Zero),
                Set32(Member(3, 0), At(4)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), Zero),
                Answer(0x0071_7e50, &[At(3), Bits(0x343c_0000)]),
                Answer(0x0040_1170, &[Bits(0x28), Bits(0x28)]),
                Answer(0x0046_e8c0, &[Bits(1), Bits(0x80)]),
                Answer(0x0052_2c00, &[Sample(8), Sample(17)]),
                Answer(0x004a_ae30, &[Zero, Bits(1)]),
                Answer(0x0048_1790, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesfaction_update_rank_list_paths() {
    Diff::new(entry!(0x005f_d460, record_values::tesfaction_update_rank_list(Ptr) -> u32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x005f_cf10, &[Sample(2)]),
                    Answer(0x005a_8080, &[Zero, Sample(11)]),
                    Answer(0x005a_e3d0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_8080, &[Zero, Sample(11)]),
                    Answer(0x005a_e3d0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 8),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Bits(1)),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_8080, &[At(3)]),
                    Answer(0x0090_5820, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 8),
                    Region(4, 8),
                    Set32(Member(3, 4), At(4)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(4, 4), Zero),
                    Set32(Member(4, 0), Zero),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_8080, &[At(3)]),
                    Answer(0x0090_5820, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 8),
                    Region(4, 8),
                    Region(6, 8),
                    Set32(Member(3, 4), At(4)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(4, 4), At(6)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(6, 4), Zero),
                    Set32(Member(6, 0), Zero),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_8080, &[At(3)]),
                    Answer(0x0090_5820, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 8),
                    Region(4, 8),
                    Set32(Member(3, 4), At(4)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(4, 4), Zero),
                    Set32(Member(4, 0), Bits(0x8000_0000)),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005a_8080, &[At(3)]),
                    Answer(0x0090_5820, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn anam_update_save_form_start_paths() {
    Diff::new(entry!(
        0x005f_ea50,
        record_values::anam_update_save_form_start(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(7, 0x10),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x20)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Bits(1), At(7)]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x20)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[Zero]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), Zero]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), Zero]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Region(14, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Set32(Member(14, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), At(14)]),
                Answer(0x0040_1500, &[Zero, Zero, Zero, Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Region(14, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Set32(Member(14, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), At(14)]),
                Answer(0x0040_1500, &[Bits(1), Zero, Zero, Zero]),
                Answer(0x0046_2230, &[Sample(18)]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Region(14, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Set32(Member(14, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), At(14)]),
                Answer(0x0040_1500, &[Bits(1), Bits(1), Zero, Zero]),
                Answer(0x0046_2230, &[Sample(18), Sample(21)]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Region(14, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Set32(Member(14, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), At(14)]),
                Answer(0x0040_1500, &[Zero, Bits(1), Bits(1), Zero]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0046_2230, &[Sample(21)]),
                Answer(0x005f_ea20, &[Sample(23)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(10, 0xc),
                Region(12, 0xc),
                Region(14, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(10, 8), Bits(0x20)),
                Set32(Member(12, 8), Bits(0x20)),
                Set32(Member(14, 8), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_91d0, &[Sample(2)]),
                Answer(0x0043_6aa0, &[Sample(3)]),
                Answer(0x0068_0910, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(5)]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0067_33e0, &[At(10), At(12), At(14)]),
                Answer(0x0040_1500, &[Zero, Bits(1), Zero, Bits(1)]),
                Answer(0x0048_5990, &[Sample(19)]),
                Answer(0x0046_2230, &[Sample(21)]),
                Answer(0x0048_5e20, &[Sample(24)]),
                Answer(0x005f_ea20, &[Sample(26)]),
                Answer(0x0048_5680, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_form_array_invoke_loose_idle_array_paths() {
    Diff::new(entry!(
        0x005f_f610,
        record_values::ni_form_array_invoke_loose_idle_array(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Answer(0x005f_f200, &[Bits(1)]),
                Answer(0x0060_0690, &[Sample(3)]),
                Answer(0x004d_6100, &[Zero]),
                Answer(0x0048_6b80, &[Sample(5)]),
                Answer(0x0061_bdc0, &[Sample(6)]),
                Answer(0x005f_f220, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Bits(1), Sample(9)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Answer(0x005f_f200, &[Bits(1)]),
                Answer(0x0060_0690, &[Sample(3)]),
                Answer(0x004d_6100, &[Bits(u32::MAX)]),
                Answer(0x005f_f220, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(16, 0x14),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Member(11, 4), At(16)),
                Set32(Member(16, 0x10), Bits(1)),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[At(11)]),
                Answer(0x004d_6100, &[Bits(4)]),
                Answer(0x0048_6b80, &[Sample(13)]),
                Answer(0x0061_bdc0, &[Sample(14)]),
                Answer(0x008d_8040, &[Sample(15)]),
                Answer(0x0040_13e0, &[Bits(1)]),
                Answer(0x0067_33e0, &[Sample(19)]),
                Answer(0x0067_3400, &[Sample(20), Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[Bits(0x343b_0000)]),
                Answer(0x004d_6100, &[Bits(u32::MAX)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(16, 0x14),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Member(11, 4), At(16)),
                Set32(Member(16, 0x10), Zero),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[At(11)]),
                Answer(0x004d_6100, &[Bits(0xc000_0004)]),
                Answer(0x0048_6b80, &[Sample(13)]),
                Answer(0x0061_bdc0, &[Sample(14)]),
                Answer(0x008d_8040, &[Sample(15)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(16, 0x14),
                Region(21, 0x10),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Member(11, 4), At(16)),
                Set32(Member(16, 0x10), Bits(0x800)),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[At(11)]),
                Answer(0x004d_6100, &[Bits(0xc000_0004)]),
                Answer(0x0048_6b80, &[Sample(13)]),
                Answer(0x0061_bdc0, &[Sample(14)]),
                Answer(0x008d_8040, &[Sample(15)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0067_33e0, &[At(21)]),
                Answer(0x0067_3400, &[Sample(23), Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(16, 0x14),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Member(11, 4), At(16)),
                Set32(Member(16, 0x10), Bits(0x800)),
                Answer(0x005f_f200, &[Zero]),
                Answer(0x0080_41a0, &[Zero]),
                Answer(0x0060_05c0, &[At(11)]),
                Answer(0x004d_6100, &[Bits(0xc000_0004)]),
                Answer(0x0048_6b80, &[Sample(13)]),
                Answer(0x0061_bdc0, &[Sample(14)]),
                Answer(0x008d_8040, &[Sample(15)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0067_33e0, &[Zero]),
                Answer(0x0067_3400, &[Sample(23), Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_update_npc_get_head_parts_paths() {
    Diff::new(entry!(
        0x0060_3790,
        record_values::tesnpc_update_npc_get_head_parts(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(26, 0x24),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), Zero]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(13, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Zero),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Bits(0x0100_0000)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(13, 8),
                Region(17, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Bits(0x0100_0000)),
                Set32(Member(13, 4), At(17)),
                Set32(Member(13, 0), Zero),
                Set32(Member(17, 4), Zero),
                Set32(Member(17, 0), Zero),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15), Sample(19)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16), Sample(20)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(13, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Bits(0x0100_0000)),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15), Sample(19)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16), Sample(20)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(13, 8),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Bits(0x0100_0000)),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15), Sample(19)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16), Sample(20)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
                Answer(0x004c_0cd0, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1dc),
                Region(12, 8),
                Region(13, 8),
                Region(26, 0x24),
                Set32(Member(12, 4), At(13)),
                Set32(Member(12, 0), Bits(0x0100_0000)),
                Set32(Member(13, 4), Zero),
                Set32(Member(13, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_ea3c), At(26)),
                Set32(Member(26, 0x20), Bits(0x3430_0000)),
                Answer(0x0060_2170, &[Sample(2), At(12), Sample(15), Sample(19)]),
                Answer(0x0047_0470, &[Sample(3)]),
                Answer(0x0060_3b50, &[Sample(4)]),
                Answer(0x0060_2130, &[Sample(6)]),
                Answer(0x0060_2150, &[Sample(8)]),
                Answer(0x0041_69d0, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(16), Sample(20)]),
                Answer(0x0060_1800, &[Sample(23), Sample(24)]),
                Answer(0x0065_29a0, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesnpc_initialize_step_paths() {
    Diff::new(entry!(
        0x0060_be50,
        record_values::tesnpc_initialize_step(u32, u32, u32)
    ))
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_fb80), Bits(0xffff_fb80), Zero])],
            &[
                Arguments(&[At(0), Bits(0x3430_0008), At(2)]),
                Region(2, 4),
                Region(0, 8),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn query_stage_list_paths() {
    Diff::new(entry!(0x0060_db40, record_values::query_stage_list(Ptr, u8) -> u32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_43c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(5, 8),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Bits(1)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x005d_43c0, &[At(2)]),
                    Answer(0x0093_73f0, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(5, 8),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Bits(1)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x005d_43c0, &[At(2)]),
                    Answer(0x0093_73f0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(5, 4),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(5)),
                    Set32(Member(5, 0), Bits(1)),
                    Answer(0x005d_43c0, &[At(2)]),
                    Answer(0x0093_73f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_stage_list_2_paths() {
    Diff::new(entry!(0x0060_f1a0, record_values::query_stage_list_2(Ptr, u32) -> u8))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_43c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Zero),
                    Answer(0x005d_43c0, &[At(2)]),
                    Answer(0x005d_c980, &[Sample(5)]),
                    Answer(0x0060_f2c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 8),
                    Region(3, 8),
                    Set32(Member(2, 4), At(3)),
                    Set32(Member(2, 0), Bits(1)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Bits(0x4000)),
                    Answer(0x005d_43c0, &[At(2)]),
                    Answer(0x005d_c980, &[Sample(5), Sample(10)]),
                    Answer(0x0060_f2c0, &[Bits(0x200), Zero]),
                    Answer(0x0093_73f0, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_topic_get_topic_paths() {
    Diff::new(entry!(0x0061_a2d0, record_values::tes_topic_get_topic(u32, i32) -> Ptr))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(0x8000_0001)])],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Set32(Global(0x0119_a420), Bits(0x8000_0002)),
                ],
                &[
                    Arguments(&[Bits(1), Bits(0x2aaa_aaac)]),
                    Region(3, 0x14),
                    Set32(Global(0x0119_a420), Bits(0x2aaa_b2ae)),
                    Set32(Global(0x0119_a440), At(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_topic_create_dialogue_item_paths() {
    Diff::new(entry!(0x0061_b320, record_values::tes_topic_create_dialogue_item(Ptr, u32, u32, u32, u32, u8) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Bits(1)]), Answer(0x0061_a790, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Bits(1)]), Answer(0x0061_a790, &[Bits(1)]), Answer(0x0040_1000, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Bits(1)]), Answer(0x0061_a790, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0067_33e0, &[Sample(8)]), Answer(0x0083_c520, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]), Answer(0x0061_a790, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0067_33e0, &[Sample(8)]), Answer(0x0083_c520, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Bits(1)]), Region(9,0x10), Set32(Member(9,0xc),Bits(1)), Answer(0x0061_a790, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0067_33e0, &[Sample(8)]), Answer(0x0083_c520, &[At(9)]), Answer(0x0057_9200, &[Bits(1)]), Answer(0x0061_f170, &[Sample(12)]), Answer(0x0061_f150, &[Sample(13)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Bits(1)]), Region(9,0x10), Set32(Member(9,0xc),Bits(1)), Answer(0x0061_a790, &[Bits(1)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0067_33e0, &[Sample(8)]), Answer(0x0083_c520, &[At(9)]), Answer(0x0057_9200, &[Zero])]], false).run().assert_same();
}

#[test]
fn globalfunc_get_language_names_paths() {
    Diff::new(entry!(0x004b_7650, record_values::globalfunc_get_language_names(i32) -> u32))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x0118_8f88), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesnpc_get_record_paths() {
    Diff::new(entry!(0x0060_5d40, record_values::tesnpc_get_record(u32) -> u32))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x0119_9fc8), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(0x004b_c280, record_values::update_offset(Ptr, Ptr)))
        .family_with_doubles(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(0, 0xd4),
                Answer(0x004b_c2c0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

fn collection_fixture(e: &mut Engine, count: u32) -> u32 {
    e.register(0x0040_4eb0, |_, _| Ret::default());
    e.register(0x0040_4ee0, |_, _| Ret::default());
    let collection = e.mem.alloc(0x114);
    let mut node = collection + 0x10c;
    for index in 0..count {
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 8, 0x100 + index);
        let next = if index + 1 < count { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    collection
}

#[test]
fn setting_list_add() {
    use engine_core::prelude::*;
    Diff::new(entry!(0x0044_f770, record_values::add_setting(Ptr, u32)))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .goes_by_address(&[0x0040_4eb0, 0x0040_4ee0])
        .local_at(0x005a_e3d0, 1, 4)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0x100, 0x102, 0x110])])
        .setup(|e, c| {
            let collection = collection_fixture(e, c.word(0));
            let incoming = e.mem.alloc(12);
            e.mem.set_u32(incoming + 8, c.word(1));
            e.register(0x0040_4dc0, |_, a| u32::from(a[0] != a[1]).into_ret());
            e.register(0x00c3_35a0, |_, _| Ret::default());
            e.register(0x005a_e3d0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            vec![collection, incoming]
        })
        .run()
        .assert_same();
}

#[test]
fn setting_list_viewer_strings() {
    Diff::new(entry!(0x0044_f890,record_values::setting_viewer_strings(Ptr,u32)->i32))
        .family_with_doubles(&FORMS)
        .family(&LEAVES)
        .goes_by_address(&[0x00c3_3280, 0x0040_4eb0, 0x0040_4ee0])
        .inputs(&[Input::Of(&[1, 2, 4]), Input::Word])
        .setup(|e, c| {
            let collection = collection_fixture(e, c.word(0));
            e.register(0x00c3_3280, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![collection, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn weight_fields_ammo_rounding_and_unknown_kinds() {
    use engine_core::abi::RetVal;
    use engine_core::typed::diff::Input;
    const ROUNDING_BY_THREAD: &[u16] = &[
        0x007f, 0x027f, 0x047f, 0x067f, 0x087f, 0x0a7f, 0x0c7f, 0x0e7f,
    ];
    Diff::new(entry!(0x0048_ebc0,engine_typed::forms::record_values::form_weight(Ptr,u8)->f32))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x0040_1170, 0x0048_ee50, 0x006b_9130])
        .inputs(&[
            Input::Of(&[
                0, 0x18, 0x19, 0x1a, 0x1b, 0x1d, 0x1e, 0x1f, 0x28, 0x29, 0x2e, 0x2f, 0x32, 0x67,
                0x68, 0x118,
            ]),
            Input::Of(&[0, 1, 255]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, c| {
            e.map(0x0101_2000, 4096);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_f32(0x0101_2054, -1.0);
            let form = e.mem.alloc(192);
            let kind = c.word(0);
            e.register_double(0x0040_1170, move |_, _| kind.into_ret());
            let value = [
                0.0,
                -0.0,
                1.0 + f64::from(f32::EPSILON) * 0.5,
                f64::from_bits(0x7ff0000000001234),
                f64::INFINITY,
            ][c.word(2) as usize];
            e.register_double(0x0048_ee50, move |_, _| Ret {
                st0: value,
                ..Ret::default()
            });
            e.register_double(0x006b_9130, move |_, a| Ret {
                st0: f64::from(a[0] - form) + value,
                ..Ret::default()
            });
            vec![if kind == 0 { 0 } else { form }, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn topic_group_checks_kind_cast_and_virtual_answer() {
    use engine_core::abi::RetVal;
    Diff::new(entry!(0x0061_9510,engine_typed::forms::operations::topic_group(Ptr,u32)->u8))
        .goes_by_address(&[0x0048_4150, 0x0048_39c0, 0x00ec_43fb])
        .inputs(&[
            Input::Of(&[0, 1, 6, 7, 8, u32::MAX]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            let topic = e.mem.alloc(4);
            let table = e.mem.alloc(64);
            let group = e.mem.alloc(16);
            e.mem.set_u32(topic, table);
            e.mem.set_u32(table + 0x3c, 0xee00_003c);
            e.map(0x0118_7000, 4096);
            e.set_global(0x0118_7020, table);
            let mode = c.word(1);
            e.mem.set_u32(group, if mode == 1 { 0 } else { table });
            e.mem.set_u32(group + 8, 0x7100_0042);
            e.mem.set_u32(group + 12, c.word(0));
            e.register_double(0x0048_4150, |_, _| 0x1234u32.into_ret());
            e.register_double(0x0048_39c0, |_, a| (a[0] + 1).into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 2 { 0 } else { a[0] + 1 }.into_ret()
            });
            e.register_double(0xee00_003c, |_, a| a[1].into_ret());
            vec![topic, if mode == 0 { 0 } else { group }]
        })
        .run()
        .assert_same();
}

#[test]
fn matching_topic_honors_only_the_rejection_byte() {
    use engine_core::abi::RetVal;
    Diff::new(entry!(0x0061_a720,engine_typed::forms::operations::matching_info(Ptr,u32,u32)->u32))
        .goes_by_address(&[0x0061_a760])
        .inputs(&[Input::Of(&[0, 1, 0x100, 0xff]), Input::Of(&[0, 0x4321])])
        .setup(|e, c| {
            let flag = c.word(0);
            e.register_double(0x0061_a760, move |e, a| {
                assert_eq!(e.mem.u8(a[1]), 0);
                e.mem.set_u32(a[1], flag);
                a[3].into_ret()
            });
            vec![e.mem.alloc(4), 0x1234, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn weather_modifier_chunks_keep_sparse_slot_numbers() {
    Diff::new(entry!(
        0x0058_2040,
        engine_typed::forms::image_modifier::save_weather_modifiers(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0048_5910])
    .inputs(&[Input::Of(&[0, 1, 0x20, 0x2a, 0x3f])])
    .setup(|e, c| {
        let owner = e.mem.alloc(28);
        for slot in 0..6 {
            if c.word(0) & (1 << slot) != 0 {
                let form = e.mem.alloc(16);
                e.mem.set_u32(form + 12, 0x1700_0050 + slot);
                e.mem.set_u32(owner + 4 + 4 * slot, form);
            }
        }
        e.register_double(0x0048_5910, |_, a| {
            assert_eq!(a[1] - 0x1700_0050, a[0] - 0x4441_4900);
            Ret::default()
        });
        vec![owner]
    })
    .run()
    .assert_same();
}
