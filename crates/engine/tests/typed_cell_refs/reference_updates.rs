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
    ThreadLocal(u32),
}
use Location::*;
impl Location {
    fn addr(self, tls: u32) -> u32 {
        match self {
            Global(a) => a,
            Member(index, offset) => base(index) + offset,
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
            | Set32(ThreadLocal(offset), _)
            | SlotAt(ThreadLocal(offset), ..) => {
                allocations.push((tls + offset, WORD));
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
    let tls = e.tls();
    let regions = regions(e, steps, seed, tls);
    let mut args = Vec::new();
    for &step in steps {
        match step {
            Arguments(values) => args.extend(values.iter().map(|v| v.resolve(seed))),
            Region(..) | Prefix(..) => {}
            Set8(at, v) => e.mem.set_u8(at.addr(tls), v.resolve(seed).to_le_bytes()[0]),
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

use engine_typed::cell_refs::{reference_updates, CELL_REFS};

#[test]
fn extradataobjects_query_paths() {
    Diff::new(entry!(0x0043_5e00, reference_updates::extradataobjects_query(Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_5dd0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn modelloader_get_tls_queued_flag_paths() {
    Diff::new(entry!(0x0043_c130, reference_updates::modelloader_get_tls_queued_flag(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Set8(ThreadLocal(0x25c), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn modelloader_get_tls_queued_value_paths() {
    Diff::new(entry!(0x0043_c410, reference_updates::modelloader_get_tls_queued_value() -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Set32(ThreadLocal(0x29c), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_elapsed_ticks_paths() {
    Diff::new(entry!(0x004a_4260, reference_updates::query_elapsed_ticks(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_e5a0), Sample(2)),
                Set32(Global(0x0101_e5a4), Sample(3)),
                Answer(0x0047_6be0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsprimitive_q_multi_bound_radius_paths() {
    Diff::new(
        entry!(0x004a_7040, reference_updates::bgsprimitive_q_multi_bound_radius(Ptr) -> f64),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0045_7990, &[Sample(1)])]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_invoke_color_set_paths() {
    Diff::new(entry!(
        0x004a_7800,
        reference_updates::bgsprimitive_invoke_color_set(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0041_4430, &[Sample(1)])]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn teswater_query_crt_ceil_paths() {
    Diff::new(entry!(0x004e_4450, reference_updates::teswater_query_crt_ceil(f32) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_9e10, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_query_crt_cos_paths() {
    Diff::new(entry!(0x004e_4490, reference_updates::teswater_query_crt_cos(f32) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_9f30, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_query_crt_sin_paths() {
    Diff::new(entry!(0x004e_44d0, reference_updates::teswater_query_crt_sin(f32) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_a060, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_get_step_paths() {
    Diff::new(entry!(0x004e_d230, reference_updates::teswater_get_step(u32, u32, f32, f32) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x10), Sample(2), Sample(3)]),
                Region(0, 0xf1),
                Set32(Global(0x0102_31e8), Sample(5)),
                Set32(Global(0x0102_31ec), Sample(6)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_get_offset_paths() {
    Diff::new(entry!(0x0056_8650, reference_updates::tesobjectrefr_get_offset(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Set32(Global(0x0101_7b70), Sample(2)),
                Set32(Global(0x0101_7b74), Sample(3)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn extra_securitron_face_apply_face_paths() {
    Diff::new(entry!(
        0x0043_7f90,
        reference_updates::extra_securitron_face_apply_face(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x00a5_fd70])
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[Zero]),
                Answer(0x0043_81b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0042_8070, &[Sample(6)]),
                Answer(0x0042_80b0, &[Sample(7)]),
                Answer(0x0040_48e0, &[Zero]),
                Answer(0x0043_8220, &[Sample(14)]),
                Answer(0x00a5_9d30, &[Zero]),
                Answer(0x0040_37d0, &[Sample(17), Sample(18)]),
                Answer(0x0045_cec0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0042_8070, &[Sample(6)]),
                Answer(0x0042_80b0, &[Sample(7)]),
                Answer(0x0040_48e0, &[Bits(1), Zero]),
                Answer(0x0043_8220, &[Sample(14)]),
                Answer(0x00a5_9d30, &[Zero]),
                Answer(0x0040_37d0, &[Sample(17), Sample(18)]),
                Answer(0x0045_cec0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011d_ea10), Sample(12)),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0042_8070, &[Sample(6)]),
                Answer(0x0042_80b0, &[Sample(7)]),
                Answer(0x0040_48e0, &[Bits(1), Bits(1)]),
                Answer(0x0040_6d00, &[Sample(10)]),
                Answer(0x004b_7240, &[Sample(11)]),
                Answer(0x0045_68c0, &[Sample(13)]),
                Answer(0x0043_8220, &[Sample(14)]),
                Answer(0x00a5_9d30, &[Zero]),
                Answer(0x0040_37d0, &[Sample(17), Sample(18)]),
                Answer(0x0045_cec0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[Bits(1)]),
                Answer(0x0043_81b0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0042_8070, &[Sample(6)]),
                Answer(0x0042_80b0, &[Sample(7)]),
                Answer(0x0040_48e0, &[Zero]),
                Answer(0x0043_8220, &[Sample(14)]),
                Answer(0x00a5_9d30, &[Bits(1)]),
                Answer(0x0043_8230, &[Sample(16)]),
                Answer(0x0040_37d0, &[Sample(17), Sample(18)]),
                Answer(0x0045_cec0, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn door_teleport_data_get_teleport_world_space_paths() {
    Diff::new(
        entry!(0x0043_a320, reference_updates::door_teleport_data_get_teleport_world_space(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0054_ddd0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 0x1c),
                Set32(Member(0, 0), At(1)),
                Answer(0x008d_6f30, &[Zero]),
                SlotAt(Member(1, 0x18), 128, 0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 0x1c),
                Set32(Member(0, 0), At(1)),
                Answer(0x008d_6f30, &[Zero]),
                SlotAt(Member(1, 0x18), 128, 0, &[Bits(1)]),
                Answer(0x0054_ddd0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_tree_model_queue_me_paths() {
    Diff::new(entry!(
        0x0043_d910,
        reference_updates::queued_tree_model_queue_me(Ptr)
    ))
    .goes_by_address(&[0x0043_cc60])
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(2, 4),
                Region(1, 0x4c),
                Set32(Member(0, 0x4c), At(1)),
                Set8(Member(2, 0), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(10)),
                Answer(0x0040_8da0, &[At(2), Sample(6)]),
                SlotAt(Member(1, 0x48), 128, 0x18, &[Sample(4)]),
                Answer(0x0040_6d30, &[Sample(5)]),
                Answer(0x0040_6d50, &[Sample(7)]),
                Answer(0x00af_4200, &[Sample(8)]),
                Answer(0x0044_36c0, &[Sample(11)]),
                Answer(0x0043_cb10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Region(2, 4),
                Set32(Member(0, 0x4c), Bits(0x3431_0000)),
                Set8(Member(2, 0), Zero),
                Answer(0x0040_8da0, &[At(2)]),
                Answer(0x0043_cb10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_release_model_paths() {
    Diff::new(entry!(
        0x0044_5300,
        reference_updates::model_loader_release_model(Ptr, u32, u8, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 4),
                Region(4, 4),
                Set32(Member(0, 0), At(4)),
                Slot(4, 8, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 4),
                Region(4, 4),
                Set32(Member(0, 0), At(4)),
                Slot(4, 8, &[Bits(1)]),
                Answer(0x0043_b410, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Bits(1)]),
                Region(0, 4),
                Region(4, 4),
                Set32(Member(0, 0), At(4)),
                Slot(4, 8, &[Bits(1)]),
                Answer(0x0043_acb0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Zero]),
                Region(0, 4),
                Region(4, 4),
                Set32(Member(0, 0), At(4)),
                Slot(4, 8, &[Bits(1)]),
                Answer(0x0043_b410, &[Sample(7)]),
                Answer(0x0044_8920, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_queue_creature_parts_paths() {
    Diff::new(entry!(
        0x0044_57d0,
        reference_updates::model_loader_queue_creature_parts(Ptr, Ptr, u32, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2), Sample(3), Bits(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Zero]),
                Region(1, 4),
                Region(9, 4),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
                Answer(0x0071_7e50, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(7)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_ab30, &[At(9)]),
                Answer(0x0048_d150, &[Sample(11)]),
                Answer(0x0044_63b0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Zero]),
                Region(1, 4),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
                Answer(0x0071_7e50, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(7)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_ab30, &[Zero]),
                Answer(0x0048_d150, &[Sample(11)]),
                Answer(0x0044_63b0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Bits(0x0001_0000)]),
                Region(1, 4),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
                Answer(0x0071_7e50, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(7)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_ab30, &[Zero]),
                Answer(0x0048_d150, &[Sample(11)]),
                Answer(0x0044_63b0, &[Sample(12)]),
                Answer(0x004b_f220, &[Sample(13)]),
                Answer(0x004c_7400, &[Zero]),
                Answer(0x004c_6f60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Bits(0x0001_0000)]),
                Region(1, 4),
                Region(14, 0xc),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
                Answer(0x0071_7e50, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(7)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_ab30, &[Zero]),
                Answer(0x0048_d150, &[Sample(11)]),
                Answer(0x0044_63b0, &[Sample(12)]),
                Answer(0x004b_f220, &[Sample(13)]),
                Answer(0x004c_7400, &[At(14)]),
                Answer(0x0044_4d40, &[Sample(16)]),
                Answer(0x0044_59e0, &[Sample(17)]),
                Answer(0x004c_6f60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Bits(0x0001_0000)]),
                Region(1, 4),
                Region(14, 0xc),
                Region(18, 0xc),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
                Answer(0x0071_7e50, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(7)]),
                Answer(0x0040_6d30, &[Sample(8)]),
                Answer(0x0040_ab30, &[Zero]),
                Answer(0x0048_d150, &[Sample(11)]),
                Answer(0x0044_63b0, &[Sample(12)]),
                Answer(0x004b_f220, &[Sample(13)]),
                Answer(0x004c_7400, &[At(14)]),
                Answer(0x0044_4d40, &[Sample(16), Sample(20)]),
                Answer(0x0044_59e0, &[Sample(17), Sample(21)]),
                Answer(0x004c_6f60, &[At(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(
        0x0049_fc80,
        reference_updates::destruct(Ptr, Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[
                Arguments(&[Sample(0), At(1), Bits(2)]),
                Region(1, 0x14),
                Slot(1, 0, &[Sample(3)]),
                SlotAt(Member(1, 0x10), 128, 0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn rag_doll_data_update_reference_from_data_paths() {
    Diff::new(
        entry!(0x004d_9910, reference_updates::rag_doll_data_update_reference_from_data(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(2), Zero]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x004d_9dc0, &[Zero]),
                Answer(0x00c6_a350, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set8(Member(0, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(4, 4),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(2), At(4)]),
                Slot(4, 0xc, &[Sample(5)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Answer(0x004d_a230, &[Sample(7)]),
                Answer(0x004d_9dc0, &[Zero]),
                Slot(1, 0x1f4, &[Sample(9), Sample(15)]),
                Answer(0x0043_c490, &[Sample(10)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0056_fa00, &[Sample(12), Sample(17)]),
                Answer(0x006a_9540, &[Sample(13)]),
                Answer(0x004d_9ab0, &[Bits(1)]),
                Answer(0x0044_0460, &[Sample(16)]),
                Answer(0x0043_fa80, &[Sample(18)]),
                Answer(0x00c6_bd00, &[Sample(19)]),
                Answer(0x0043_d410, &[Sample(20)]),
                Answer(0x00a5_9c60, &[Sample(21)]),
                Answer(0x00c6_a350, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(4, 4),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(2), At(4)]),
                Slot(4, 0xc, &[Sample(5)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Answer(0x004d_a230, &[Sample(7)]),
                Answer(0x004d_9dc0, &[Zero]),
                Slot(1, 0x1f4, &[Sample(9), Sample(15)]),
                Answer(0x0043_c490, &[Sample(10)]),
                Answer(0x0043_9090, &[Bits(0x80)]),
                Answer(0x0044_0460, &[Sample(16)]),
                Answer(0x0056_fa00, &[Sample(17)]),
                Answer(0x0043_fa80, &[Sample(18)]),
                Answer(0x00c6_bd00, &[Sample(19)]),
                Answer(0x0043_d410, &[Sample(20)]),
                Answer(0x00a5_9c60, &[Sample(21)]),
                Answer(0x00c6_a350, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(4, 4),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(2), At(4)]),
                Slot(4, 0xc, &[Sample(5)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Answer(0x004d_a230, &[Sample(7)]),
                Answer(0x004d_9dc0, &[Zero]),
                Slot(1, 0x1f4, &[Sample(9)]),
                Answer(0x0043_c490, &[Sample(10)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0056_fa00, &[Sample(12)]),
                Answer(0x006a_9540, &[Sample(13)]),
                Answer(0x004d_9ab0, &[Zero]),
                Answer(0x00c6_a350, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(4, 4),
                Region(1, 4),
                Set8(Member(0, 0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(2), At(4)]),
                Slot(4, 0xc, &[Sample(5)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Answer(0x004d_a230, &[Sample(7)]),
                Answer(0x004d_9dc0, &[Bits(2)]),
                Slot(1, 0x1f4, &[Sample(9)]),
                Answer(0x0043_c490, &[Sample(10)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0056_fa00, &[Sample(12)]),
                Answer(0x006a_9540, &[Sample(13)]),
                Answer(0x004d_9ab0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 4),
                Set8(Member(0, 0), Zero),
                Answer(0x0043_fcd0, &[Bits(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_copy_paths() {
    Diff::new(entry!(
        0x0054_3ab0,
        reference_updates::tes_object_cell_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(2, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_10d0, &[Sample(4), Sample(5)]),
                Answer(0x0041_1ec0, &[Sample(6)]),
                Answer(0x0042_5fd0, &[Sample(7), Zero]),
                Answer(0x0040_1030, &[Sample(9)]),
                Answer(0x0054_3c30, &[Sample(10)]),
                Answer(0x0046_1310, &[Sample(11)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_45d0, &[Bits(0x8000_0000), Zero]),
                Answer(0x0055_8b40, &[Sample(22)]),
                Answer(0x0055_8b60, &[Sample(23)]),
                Answer(0x0049_7280, &[Sample(24)]),
                SlotAt(Member(0, 0x58), 128, 8, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(2, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_10d0, &[Sample(4), Sample(5)]),
                Answer(0x0041_1ec0, &[Sample(6)]),
                Answer(0x0042_5fd0, &[Sample(7), Bits(4)]),
                Answer(0x0040_1030, &[Sample(9)]),
                Answer(0x0054_3c30, &[Sample(10)]),
                Answer(0x0046_1310, &[Sample(11)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4600, &[Bits(1), Bits(1)]),
                Answer(0x0040_1460, &[Sample(18)]),
                Answer(0x0055_8b40, &[Sample(22)]),
                Answer(0x0055_8b60, &[Sample(23)]),
                Answer(0x0049_7280, &[Sample(24)]),
                SlotAt(Member(0, 0x58), 128, 8, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(2, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_10d0, &[Sample(4), Sample(5)]),
                Answer(0x0041_1ec0, &[Sample(6)]),
                Answer(0x0042_5fd0, &[Sample(7), Bits(4)]),
                Answer(0x0040_1030, &[Sample(9)]),
                Answer(0x0054_3c30, &[Sample(10)]),
                Answer(0x0046_1310, &[Sample(11)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_4600, &[Zero, Bits(1)]),
                Answer(0x0055_8b40, &[Sample(22)]),
                Answer(0x0055_8b60, &[Sample(23)]),
                Answer(0x0049_7280, &[Sample(24)]),
                SlotAt(Member(0, 0x58), 128, 8, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(2, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_10d0, &[Sample(4), Sample(5)]),
                Answer(0x0041_1ec0, &[Sample(6)]),
                Answer(0x0042_5fd0, &[Sample(7), Zero]),
                Answer(0x0040_1030, &[Sample(9)]),
                Answer(0x0054_3c30, &[Sample(10)]),
                Answer(0x0046_1310, &[Sample(11)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_45d0, &[Zero, Zero]),
                Answer(0x0055_8b40, &[Sample(22)]),
                Answer(0x0055_8b60, &[Sample(23)]),
                Answer(0x0049_7280, &[Sample(24)]),
                SlotAt(Member(0, 0x58), 128, 8, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe0),
                Region(2, 0x54),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_10d0, &[Sample(4), Sample(5)]),
                Answer(0x0041_1ec0, &[Sample(6)]),
                Answer(0x0042_5fd0, &[Sample(7), Zero]),
                Answer(0x0040_1030, &[Sample(9)]),
                Answer(0x0054_3c30, &[Sample(10)]),
                Answer(0x0046_1310, &[Sample(11)]),
                Answer(0x0054_4630, &[Sample(14)]),
                Answer(0x0054_45d0, &[Bits(0x8000_0000), Bits(0x0400_0000)]),
                Answer(0x0040_1460, &[Sample(21)]),
                Answer(0x0055_8b40, &[Sample(22)]),
                Answer(0x0055_8b60, &[Sample(23)]),
                Answer(0x0049_7280, &[Sample(24)]),
                SlotAt(Member(0, 0x58), 128, 8, &[Sample(26)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_test_form_belongs_in_group_interior_paths() {
    Diff::new(entry!(0x0054_3df0, reference_updates::tesobjectcell_test_form_belongs_in_group_interior(Ptr, Ptr, u8, u8) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Zero, Bits(1), Sample(3)])], &[Arguments(&[Sample(0), At(1), Bits(1), Sample(3)]), Region(1,4), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Zero)], &[Arguments(&[Sample(0), At(1), Bits(1), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(1)), Answer(0x0054_ddd0, &[Zero]), Answer(0x0042_5fd0, &[Zero]), Answer(0x0048_5be0, &[Zero])], &[Arguments(&[Sample(0), At(1), Bits(1), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Zero), Answer(0x0054_ddd0, &[Zero]), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0048_54e0, &[Sample(10)])], &[Arguments(&[Sample(0), At(1), Zero, Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Zero), Answer(0x0054_ddd0, &[Zero])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Region(6,4), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Zero), Answer(0x0054_ddd0, &[At(6)]), Answer(0x0042_5fd0, &[Zero]), Slot(6,0x110, &[Sample(11)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(1)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0042_5fd0, &[Bits(1)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(1)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0042_5fd0, &[Zero]), Answer(0x0048_5be0, &[Bits(1)])], &[Arguments(&[Sample(0), At(1), Zero, Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(1)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0042_5fd0, &[Zero]), Answer(0x0048_5be0, &[Bits(1)]), Answer(0x0055_16c0, &[Sample(14)])], &[Arguments(&[Sample(0), At(1), Zero, Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(2)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0055_16c0, &[Zero])], &[Arguments(&[Sample(0), At(1), Zero, Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(2)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0055_16c0, &[Bits(1)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(2)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0055_16c0, &[Zero]), Answer(0x0054_41b0, &[Sample(16)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(3)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0055_16c0, &[Zero]), Answer(0x0054_4210, &[Sample(18)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(3)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)]), Answer(0x0055_16c0, &[Bits(1)])], &[Arguments(&[Sample(0), At(1), Bits(0x80), Sample(3)]), Region(1,0x10), Set32(Member(1,0),Bits(1)), Set32(Global(0x0118_7020),Bits(1)), Set32(Member(1,0xc),Bits(0x8000_0003)), Answer(0x0054_ddd0, &[Bits(0x3436_0000)])]], false).run().assert_same();
}

#[test]
fn tesobjectrefr_invoke_slot_paths() {
    Diff::new(entry!(
        0x0055_d420,
        reference_updates::tesobjectrefr_invoke_slot(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0048_4730, &[Sample(5)]),
            ],
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
                Answer(0x0048_4730, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x1c),
                Answer(0x0040_77c0, &[Zero]),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_4730, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x1c),
                Region(3, 4),
                Answer(0x0040_77c0, &[Zero]),
                SlotAt(Member(0, 0x18), 128, 0, &[At(3)]),
                Slot(3, 0xc8, &[Sample(4)]),
                Answer(0x0048_4730, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_test_get_ref_persists_paths() {
    Diff::new(
        entry!(0x0055_e4d0, reference_updates::tesobjectrefr_test_get_ref_persists(Ptr, Ptr, u8, u8) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero, Bits(1)])],
            &[
                Arguments(&[Zero, At(1), Zero, Bits(1)]),
                Region(1, 4),
                Set32(Member(1, 0), Bits(1)),
                Set32(Global(0x0118_7020), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, Bits(1)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Zero),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(1)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(6)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(1)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(8)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, Bits(1)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(6)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Zero]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(6)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(0x80)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(6)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(0x80)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(8)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Bits(0x80)]),
                Answer(0x0056_53d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(0x80)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(8)),
                SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                Answer(0x0048_5be0, &[Bits(0x80)]),
                Answer(0x0056_53d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x80), Bits(0x80)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Region(6, 4),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x0118_7020), Zero),
                Set32(Member(1, 0xc), Bits(0xc)),
                SlotAt(Member(0, 0x18), 128, 0, &[At(6)]),
                Slot(6, 0x110, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_frame_bytes_paths() {
    Diff::new(
        entry!(0x0057_62b0, reference_updates::tesobjectrefr_query_frame_bytes(Ptr, Ptr) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Set32(Global(0x0101_62c0), Sample(4)),
            Slot(0, 0x1dc, &[Sample(2)]),
            Slot(0, 0x1d8, &[Sample(3)]),
            Answer(0x0043_9e90, &[Sample(5), Sample(8)]),
            Answer(0x0053_d280, &[Sample(6)]),
            Slot(0, 0x1f4, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_get_extra_list_paths() {
    Diff::new(
        entry!(0x0057_7250, reference_updates::tesobjectrefr_query_get_extra_list(Ptr, u8) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0055_d310, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(1)]),
                Answer(0x004d_0900, &[Zero]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0055_d310, &[Zero]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0055_d310, &[Bits(0x8000_0000), Sample(6)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0048_1e10, &[Zero]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0055_d310, &[Bits(0x8000_0000), Sample(6)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0048_1e10, &[Zero]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x008a_0c20, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3430_0000)),
                Answer(0x0055_d310, &[Bits(0x8000_0000), Sample(6)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0048_1e10, &[Zero]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x0057_7310, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0055_d310, &[Bits(0x8000), Sample(6)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(0x0048_1e10, &[Bits(0x0010_9400)]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x008a_0c20, &[Bits(0x000a_2002), Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_is_owner_evil_paths() {
    Diff::new(
        entry!(0x0057_8790, reference_updates::tes_object_refr_is_owner_evil(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0004_0000)]),
                Answer(0x0040_1170, &[Zero, Zero]),
            ],
            &[Arguments(&[Sample(0), Zero]), Answer(0x0056_7790, &[Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Answer(0x0040_1170, &[Bits(8)]),
                Answer(0x0047_d7c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Answer(0x0040_1170, &[Bits(8)]),
                Answer(0x0047_d7c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Region(7, 0x104),
                Answer(0x0040_1170, &[Bits(9), Bits(0x2a)]),
                Answer(0x0097_0a20, &[Bits(1)]),
                Answer(0x0041_81e0, &[At(7)]),
                SlotAt(Member(7, 0x100), 128, 0xc, &[Sample(8)]),
                Answer(0x0047_e040, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Answer(0x0040_1170, &[Bits(9), Bits(0x2a)]),
                Answer(0x0097_0a20, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Region(7, 0x104),
                Answer(0x0040_1170, &[Bits(9), Bits(0x2a)]),
                Answer(0x0097_0a20, &[Bits(0x8000_0000)]),
                Answer(0x0041_81e0, &[At(7)]),
                SlotAt(Member(7, 0x100), 128, 0xc, &[Sample(8)]),
                Answer(0x0047_e040, &[Bits(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn multibound_matrix_get_axis_paths() {
    Diff::new(entry!(
        0x0043_9f50,
        reference_updates::multibound_matrix_get_axis(Ptr, u32, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4), At(2)]),
            Region(0, 0x2c),
            Region(2, 0xc),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_set_tls_queued_value_paths() {
    Diff::new(entry!(
        0x0043_c3f0,
        reference_updates::modelloader_set_tls_queued_value(u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(ThreadLocal(0x29c), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_tls_queued_flag_2_paths() {
    Diff::new(
        entry!(0x0044_1290, reference_updates::modelloader_get_tls_queued_flag_2(Ptr, u8) -> u8),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set8(ThreadLocal(0x25c), Sample(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_initialize_tls_clone_reference_paths() {
    Diff::new(entry!(
        0x0044_1780,
        reference_updates::modelloader_initialize_tls_clone_reference(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(ThreadLocal(0x264), Sample(2)),
            Set32(ThreadLocal(0x260), Sample(3)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_clear_tls_clone_reference_paths() {
    Diff::new(entry!(
        0x0044_17c0,
        reference_updates::modelloader_clear_tls_clone_reference()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(ThreadLocal(0x264), Sample(0)),
            Set32(ThreadLocal(0x260), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_construct_paths() {
    Diff::new(entry!(0x004a_4ac0, reference_updates::bgsprimitive_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Answer(0x0041_4430, &[Sample(2)]),
                Answer(0x0063_3c90, &[Sample(3), Sample(4), Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6), Sample(7), Sample(8)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsprimitive_initialize_offset_paths() {
    Diff::new(entry!(0x004a_4f40, reference_updates::bgsprimitive_initialize_offset(Ptr, Ptr, f32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 8),
                Region(1, 8),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn divide_point_components_paths() {
    Diff::new(entry!(0x004e_7530, reference_updates::divide_point_components(u32, f32) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 8)]], true)
        .run()
        .assert_same();
}

#[test]
fn teswater_get_offset_2_paths() {
    Diff::new(entry!(0x004e_8880, reference_updates::teswater_get_offset_2(u32, u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 8),
                Region(2, 8),
                Region(1, 8),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_get_offset_3_paths() {
    Diff::new(entry!(0x004e_88d0, reference_updates::teswater_get_offset_3(u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 8), Region(1, 8)]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_get_offset_4_paths() {
    Diff::new(entry!(0x004e_8910, reference_updates::teswater_get_offset_4(u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 8), Region(1, 8)]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn model_mod_manual_ref_count_paths() {
    Diff::new(entry!(
        0x0043_b410,
        reference_updates::model_mod_manual_ref_count(Ptr, i32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00fd_f1bc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00fd_f1bc, &[Bits(1), Bits(0x4000), Zero]),
                Answer(0x0040_fca0, &[Sample(4), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_anim_idle_queue_me_paths() {
    Diff::new(entry!(
        0x0043_e690,
        reference_updates::queued_anim_idle_queue_me(Ptr)
    ))
    .goes_by_address(&[0x0043_cc60])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 0x24),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 0x1c), Zero),
                Set32(Member(1, 0x20), Zero),
                Answer(0x0044_1e10, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x0044_1e10, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(1, 0x24),
                Region(2, 0x20),
                Region(3, 0x20),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Member(1, 0x1c), At(2)),
                Set32(Member(1, 0x20), At(3)),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Answer(0x0044_3d30, &[Sample(6), Sample(10)]),
                Answer(0x0044_1e10, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_update_grid_lights_paths() {
    Diff::new(entry!(
        0x0045_1cf0,
        reference_updates::tes_update_grid_lights(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
                Set32(Global(0x011f_91c8), Sample(36)),
                Answer(0x0043_d4d0, &[At(1)]),
                Answer(0x00b5_ddb0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(18, 4),
                Region(20, 4),
                Region(0, 0xc),
                Region(22, 4),
                Region(26, 4),
                Region(28, 4),
                Region(32, 4),
                Region(34, 4),
                Set32(Member(1, 0), Bits(0x0008_0000)),
                Set32(Member(3, 0), Zero),
                Set32(Member(18, 0), Bits(3)),
                Set32(Member(20, 0), Bits(1)),
                Set32(Member(22, 0), Zero),
                Set32(Member(26, 0), Bits(3)),
                Set32(Member(28, 0), Zero),
                Set32(Member(32, 0), Bits(1)),
                Set32(Member(34, 0), Bits(1)),
                Set32(Global(0x011f_91c8), Sample(36)),
                Answer(
                    0x0043_d4d0,
                    &[At(1), At(3), At(18), At(20), At(26), At(32), At(34)],
                ),
                Answer(0x004b_a490, &[At(22), At(28)]),
                Answer(0x00b5_ddb0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(18, 4),
                Region(20, 4),
                Region(0, 0xc),
                Region(22, 4),
                Region(26, 4),
                Region(28, 4),
                Region(32, 4),
                Region(34, 4),
                Set32(Member(1, 0), Bits(0x0008_0000)),
                Set32(Member(3, 0), Zero),
                Set32(Member(18, 0), Bits(3)),
                Set32(Member(20, 0), Bits(1)),
                Set32(Member(22, 0), Zero),
                Set32(Member(26, 0), Bits(3)),
                Set32(Member(28, 0), Bits(0x8000_0000)),
                Set32(Member(32, 0), Bits(1)),
                Set32(Member(34, 0), Bits(1)),
                Set32(Global(0x011f_91c8), Sample(36)),
                Answer(
                    0x0043_d4d0,
                    &[At(1), At(3), At(18), At(20), At(26), At(32), At(34)],
                ),
                Answer(0x004b_a490, &[At(22), At(28)]),
                Answer(0x0045_0ff0, &[Zero]),
                Answer(0x00b5_ddb0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(18, 4),
                Region(20, 4),
                Region(0, 0xc),
                Region(22, 4),
                Region(26, 4),
                Region(28, 4),
                Region(32, 4),
                Region(34, 4),
                Set32(Member(1, 0), Bits(0x0008_0000)),
                Set32(Member(3, 0), Zero),
                Set32(Member(18, 0), Bits(3)),
                Set32(Member(20, 0), Bits(1)),
                Set32(Member(22, 0), Zero),
                Set32(Member(26, 0), Bits(3)),
                Set32(Member(28, 0), Bits(0x8000_0000)),
                Set32(Member(32, 0), Bits(1)),
                Set32(Member(34, 0), Bits(1)),
                Set32(Global(0x011f_91c8), Sample(36)),
                Answer(
                    0x0043_d4d0,
                    &[At(1), At(3), At(18), At(20), At(26), At(32), At(34)],
                ),
                Answer(0x004b_a490, &[At(22), At(28)]),
                Answer(0x0045_0ff0, &[Bits(0x80)]),
                Answer(0x0054_ba80, &[Sample(31)]),
                Answer(0x00b5_ddb0, &[Sample(37)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprimitive_query_point3_scaled_paths() {
    Diff::new(entry!(0x004a_4e90, reference_updates::bgsprimitive_query_point3_scaled(u32, Ptr, u32) -> u32))
        .family_with_doubles(&CELL_REFS)
.family(&engine_typed::dispatch::DISPATCH)
.family(&LEAVES)
.with_paths(
            &[
                &[
                    Arguments(&[Bits(1), At(1), Sample(2)]), Region(1,0xc),
                    Set32(Global(0x0101_62c0), Sample(3)),
                    Answer(0x004a_5040, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Bits(2), At(1), Sample(2)]),
                    Region(1, 4),
                    Set32(Global(0x0101_62c0), Sample(3)),
                    Answer(0x004a_5100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(3), At(1), Sample(2)]),
                    Region(1, 0xc),
                    Set32(Global(0x0101_62c0), Sample(3)),
                    Answer(0x004a_4f80, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0003), Bits(0x3431_0000), Sample(2)]),
                    Set32(Global(0x0101_62c0), Sample(3)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bipedanim_get_slot_count_paths() {
    Diff::new(entry!(0x004a_af30, reference_updates::bipedanim_get_slot_count(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x0040_0000)]),
                    Region(0, 0x160),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(0, 0x3c), Bits(1)),
                    Set32(Member(0, 0x4c), Bits(1)),
                    Set32(Member(0, 0x5c), Bits(1)),
                    Set32(Member(0, 0x6c), Bits(1)),
                    Set32(Member(0, 0x7c), Bits(1)),
                    Set32(Member(0, 0x8c), Bits(1)),
                    Set32(Member(0, 0x9c), Bits(1)),
                    Set32(Member(0, 0xac), Bits(1)),
                    Set32(Member(0, 0xbc), Bits(1)),
                    Set32(Member(0, 0xcc), Bits(1)),
                    Set32(Member(0, 0xdc), Bits(1)),
                    Set32(Member(0, 0xec), Bits(1)),
                    Set32(Member(0, 0xfc), Bits(1)),
                    Set32(Member(0, 0x10c), Bits(1)),
                    Set32(Member(0, 0x11c), Bits(1)),
                    Set32(Member(0, 0x12c), Bits(1)),
                    Set32(Member(0, 0x13c), Bits(1)),
                    Set32(Member(0, 0x14c), Bits(1)),
                    Set32(Member(0, 0x15c), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1001)]),
                    Region(0, 0x120),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(0, 0x3c), Bits(1)),
                    Set32(Member(0, 0x4c), Bits(1)),
                    Set32(Member(0, 0x5c), Bits(0x4000_0001)),
                    Set32(Member(0, 0x6c), Bits(1)),
                    Set32(Member(0, 0x7c), Bits(1)),
                    Set32(Member(0, 0x8c), Bits(1)),
                    Set32(Member(0, 0x9c), Bits(1)),
                    Set32(Member(0, 0xac), Bits(1)),
                    Set32(Member(0, 0xbc), Bits(1)),
                    Set32(Member(0, 0xcc), Bits(1)),
                    Set32(Member(0, 0xdc), Bits(1)),
                    Set32(Member(0, 0xec), Bits(1)),
                    Set32(Member(0, 0xfc), Bits(1)),
                    Set32(Member(0, 0x10c), Bits(1)),
                    Set32(Member(0, 0x11c), Bits(0x1001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bipedanim_invoke_slot_count_paths() {
    Diff::new(entry!(
        0x004a_af90,
        reference_updates::bipedanim_invoke_slot_count(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x160),
                Set32(Member(0, 0x2c), Bits(5)),
                Set32(Member(0, 0x3c), Bits(5)),
                Set32(Member(0, 0x4c), Bits(3)),
                Set32(Member(0, 0x5c), Bits(3)),
                Set32(Member(0, 0x6c), Bits(1)),
                Set32(Member(0, 0x7c), Bits(0x21)),
                Set32(Member(0, 0x8c), Bits(0x81)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0xac), Zero),
                Set32(Member(0, 0xbc), Bits(1)),
                Set32(Member(0, 0xcc), Bits(0x1000_0001)),
                Set32(Member(0, 0xdc), Bits(1)),
                Set32(Member(0, 0xec), Bits(0x8000_0001)),
                Set32(Member(0, 0xfc), Bits(0x0004_0001)),
                Set32(Member(0, 0x10c), Bits(1)),
                Set32(Member(0, 0x11c), Bits(0x4000_0001)),
                Set32(Member(0, 0x12c), Bits(1)),
                Set32(Member(0, 0x13c), Bits(0x4000_0001)),
                Set32(Member(0, 0x14c), Bits(0x0020_0001)),
                Set32(Member(0, 0x15c), Zero),
                Answer(
                    0x004a_aff0,
                    &[
                        Sample(11),
                        Sample(17),
                        Sample(21),
                        Sample(25),
                        Sample(31),
                        Sample(35),
                    ],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn test_string_copy_into_paths() {
    Diff::new(entry!(0x004d_5ad0, reference_updates::test_string_copy_into(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .goes_by_address(&[0x0040_6f60])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_6d30, &[Sample(2)]),
                    Answer(0x0040_ab30, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(3, 4),
                    Answer(0x0040_6d30, &[Sample(2)]),
                    Answer(0x0040_ab30, &[At(3)]),
                    Answer(0x0040_6f60, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_matrix3_operator_eq_paths() {
    Diff::new(entry!(0x004d_9ae0, reference_updates::ni_matrix3_operator_eq(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 0x20),
                Set32(Member(0, 0), Bits(0x0100_0002)),
                Set32(Member(1, 0), Bits(0x0100_0002)),
                Set32(Member(0, 4), Bits(0x0080_0800)),
                Set32(Member(1, 4), Bits(0x0080_0800)),
                Set32(Member(0, 8), Bits(0x0400_0001)),
                Set32(Member(1, 8), Bits(0x0400_0001)),
                Set32(Member(0, 0xc), Bits(0x0080_0001)),
                Set32(Member(1, 0xc), Bits(0x0080_0001)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(1, 0x10), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(0x00c0_0000)),
                Set32(Member(1, 0x14), Bits(0x00c0_0000)),
                Set32(Member(0, 0x18), Bits(0x0400_0000)),
                Set32(Member(1, 0x18), Bits(0x0400_0000)),
                Set32(Member(0, 0x1c), Bits(0x4140_0000)),
                Set32(Member(1, 0x1c), Bits(0x8080_8000)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn renderer_initialize_gamma_paths() {
    Diff::new(entry!(
        0x004d_c2d0,
        reference_updates::renderer_initialize_gamma(f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x4000_0000)]),
                Set32(Global(0x0118_945c), Bits(0x8100_0080)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set8(Global(0x011c_6fb8), Sample(4)),
                Set32(Global(0x011a_d83c), Sample(5)),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Set32(Global(0x0118_945c), Zero),
            ],
            &[
                Arguments(&[Bits(0x7f80_0042)]),
                Set32(Global(0x0118_945c), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x0001_8000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn renderer_get_case_paths() {
    Diff::new(entry!(0x004d_cbe0, reference_updates::renderer_get_case(u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(8)])],
                &[Arguments(&[Bits(0xc)])],
                &[Arguments(&[Bits(0xd)])],
                &[Arguments(&[Bits(0xe)])],
                &[Arguments(&[Bits(0x12)])],
                &[Arguments(&[Bits(0x8000_0012)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_wrap_paths() {
    Diff::new(entry!(
        0x004e_44f0,
        reference_updates::bs_wrap(Ptr, f32, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x00c0_8001), Bits(0x9440_0000)])],
            &[
                Arguments(&[At(0), Bits(0x7fc0_8001), Bits(0x5c40_0000)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x4940_8000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x7fc0_8001), Bits(0x1540_0000)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x5180_8000)),
                Answer(0x004b_1520, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1500_0001), Bits(0x1500_0001)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xd180_8000)),
                Answer(0x004b_1520, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn teswater_unitize_paths() {
    Diff::new(entry!(0x004e_7560, reference_updates::teswater_unitize(u32) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Global(0x0101_7cf8), Zero),
                    Set32(Global(0x0101_7cfc), Bits(0xbff3_0800)),
                    Answer(0x0058_9850, &[Bits(0xbf98_4000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Global(0x0101_7cf8), Zero),
                    Set32(Global(0x0101_7cfc), Bits(0xbff3_0800)),
                    Answer(0x0058_9850, &[Bits(0x3f98_4000)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn exteriorcellloader_update_offset_paths() {
    Diff::new(entry!(
        0x0052_8620,
        reference_updates::exteriorcellloader_update_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(12)),
                Set8(Member(20, 0), Zero),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Bits(1), Sample(16)]),
                Answer(0x0053_5b90, &[Sample(11)]),
                Answer(0x0052_8790, &[Sample(13)]),
                Answer(0x0053_fa40, &[Sample(14)]),
                Answer(0x0045_1cd0, &[Zero]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011d_ea10), Sample(12)),
                Set8(Member(20, 0), Zero),
                Answer(0x0058_5b30, &[Bits(4)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Bits(1), Sample(16)]),
                Answer(0x0053_5b90, &[Sample(11)]),
                Answer(0x0052_8790, &[Sample(13)]),
                Answer(0x0053_fa40, &[Sample(14)]),
                Answer(0x0045_1cd0, &[Zero]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Global(0x011d_ea10), Sample(12)),
                Set8(Member(20, 0), Zero),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Sample(8)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Bits(1), Sample(16)]),
                Answer(0x0053_5b90, &[Sample(11)]),
                Answer(0x0052_8790, &[Sample(13)]),
                Answer(0x0053_fa40, &[Sample(14)]),
                Answer(0x0045_1cd0, &[Zero]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set8(Member(20, 0), Zero),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Sample(8)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Zero, Sample(16)]),
                Answer(0x0045_1cd0, &[Zero]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Sample(8)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Zero]),
                Answer(0x0045_1cd0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set8(Member(20, 0), Bits(0x20)),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Sample(8)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Zero, Sample(16)]),
                Answer(0x0045_1cd0, &[Zero, Bits(8)]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x11),
                Region(20, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set8(Member(20, 0), Bits(0x20)),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Sample(8)]),
                Answer(0x0054_5cf0, &[Sample(9)]),
                Answer(0x0054_6fb0, &[Zero, Sample(16)]),
                Answer(0x0045_1cd0, &[Zero, Zero]),
                Answer(0x0053_f440, &[Sample(17)]),
                Answer(0x0054_71e0, &[Sample(18)]),
                Answer(0x0045_1250, &[Sample(19)]),
                Answer(0x0040_8d60, &[At(20)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0049_c860, &[Sample(24)]),
                Answer(0x0096_1f30, &[Sample(25)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00a7_1c40, 0x00a6_9e00, 0x00a6_a150, 0x00a6_aa40])
    .run()
    .assert_same();
}

#[test]
fn tesland_test_coord_data_size_paths() {
    Diff::new(
        entry!(0x0053_d2e0, reference_updates::tesland_test_coord_data_size(Ptr, Ptr, Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0053_a510, &[Sample(4)]),
                Answer(0x0053_b550, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0053_a510, &[Sample(4)]),
                Answer(0x0053_b550, &[Bits(1)]),
                Answer(0x0053_caf0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesland_query_coord_data_size_paths() {
    Diff::new(
        entry!(0x0053_e210, reference_updates::tesland_query_coord_data_size(Ptr, Ptr) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0053_a510, &[Sample(2)]),
                Answer(0x0053_b550, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0053_a510, &[Sample(2)]),
                Answer(0x0053_b550, &[Bits(1)]),
                Answer(0x0053_e260, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_get_water_height_paths() {
    Diff::new(entry!(0x0054_71e0, reference_updates::tes_object_cell_get_water_height(Ptr) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x0101_5f5c), Sample(3)),
                    Answer(0x0045_18e0, &[Zero]),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x0101_5f5c), Sample(3)),
                    Answer(0x0045_18e0, &[Bits(0x80)]),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                    Set32(Global(0x0102_31b0), Zero),
                    Set32(Global(0x0102_31b4), Zero),
                    Answer(0x0045_18e0, &[Bits(0x80)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0054_ddd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(0x8204_0100)),
                    Set32(Global(0x0102_31b0), Zero),
                    Set32(Global(0x0102_31b4), Bits(0x0018_0000)),
                    Answer(0x0045_18e0, &[Bits(0x80)]),
                    Answer(0x0042_5fd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Bits(0x3f80_06c4)),
                    Set32(Global(0x0102_31b0), Bits(0x8000_0000)),
                    Set32(Global(0x0102_31b4), Bits(0x3ff0_00d8)),
                    Answer(0x0045_18e0, &[Bits(0x80)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0054_ddd0, &[Bits(1)]),
                    Answer(0x0045_36e0, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_invoke_memory_manager_get_paths() {
    Diff::new(entry!(
        0x0055_3380,
        reference_updates::tesobjectcell_invoke_memory_manager_get(u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Prefix(0, 1),
                Answer(0x0040_1020, &[Sample(2)]),
                Answer(0x00aa_4060, &[Sample(3)]),
            ],
            &[Arguments(&[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_test_get_data_paths() {
    Diff::new(
        entry!(0x0055_d230, reference_updates::tesobjectrefr_test_get_data(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0089_1170, &[Sample(4)]),
                Answer(0x00ec_4835, &[Zero]),
                Answer(0x008d_6f30, &[Zero, Zero]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_27e0, &[Zero]),
                Answer(0x0059_8040, &[Sample(10), Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0089_1170, &[Sample(4)]),
                Answer(0x00ec_4835, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0089_1170, &[Sample(4)]),
                Answer(0x00ec_4835, &[Zero]),
                Answer(0x008d_6f30, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0089_1170, &[Sample(4)]),
                Answer(0x00ec_4835, &[Zero]),
                Answer(0x008d_6f30, &[Zero, Zero]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_27e0, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_set_zero_double_paths() {
    Diff::new(entry!(
        0x0055_e230,
        reference_updates::tesobjectrefr_set_zero_double(f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x8030_009b)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xf5f0_0000)),
                Set32(Global(0x0126_7bc4), Sample(3)),
            ],
            &[
                Arguments(&[Bits(0xc000_6010)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x8014_0000)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_manager_has_sequences_paths() {
    Diff::new(entry!(0x0055_fdb0, reference_updates::tesobjectrefr_query_manager_has_sequences(Ptr) -> u16))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Answer(0x004f_05a0, &[Zero])],
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(0x0200_0000)]),
                    Answer(0x004f_05a0, &[Bits(8)]),
                    Answer(0x0049_5d00, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x0200_0000)]),
                    Answer(0x004f_05a0, &[Bits(8)]),
                    Answer(0x0049_5d00, &[Bits(0x8000_0000), Bits(0x101), Bits(1)]),
                    Answer(0x0049_5d20, &[Bits(0x8000_0000), Bits(0x8000_0000)]),
                    Answer(0x0080_41a0, &[Bits(0x0800_0000), Zero]),
                    Answer(0x0041_3f40, &[Sample(5)]),
                    Answer(0x0043_b1b0, &[Sample(6)]),
                    Answer(0x0044_a670, &[Sample(7)]),
                    Answer(0x004e_fb10, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(0x0200_0000)]),
                    Answer(0x004f_05a0, &[Bits(8)]),
                    Answer(0x0049_5d00, &[Bits(0x8000_0000), Bits(0x101), Bits(1)]),
                    Answer(0x0049_5d20, &[Bits(0x8000_0000), Zero]),
                    Answer(0x0080_41a0, &[Bits(0x0800_0000)]),
                    Answer(0x0041_3f40, &[Sample(5)]),
                    Answer(0x0043_b1b0, &[Sample(6)]),
                    Answer(0x0044_a670, &[Sample(7)]),
                    Answer(0x004e_fb10, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_test_extra_get_last_sequence_paths() {
    Diff::new(
        entry!(0x0056_3530, reference_updates::tesobjectrefr_test_extra_get_last_sequence(Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Zero),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Global(0x0119_77d8), Sample(11)),
                Set32(Global(0x0119_7820), Sample(15)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Bits(1)]),
                Answer(0x004f_05a0, &[Bits(1)]),
                Answer(0x0049_5d00, &[Bits(7)]),
                Answer(0x0049_5d20, &[Sample(9)]),
                Answer(0x0080_41a0, &[Bits(1)]),
                Answer(0x0041_3f40, &[Sample(12), Sample(16)]),
                Answer(0x0043_b1b0, &[Sample(13), Sample(17)]),
                Answer(0x0040_4dc0, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Bits(0x8000_0000)]),
                Answer(0x004f_05a0, &[Bits(1)]),
                Answer(0x0049_5d00, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Global(0x0119_77d8), Sample(11)),
                Set32(Global(0x0119_7820), Sample(15)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Bits(0x8000_0000)]),
                Answer(0x004f_05a0, &[Bits(1)]),
                Answer(0x0049_5d00, &[Bits(0x8000_0000)]),
                Answer(0x0049_5d20, &[Sample(9), Sample(19)]),
                Answer(0x0080_41a0, &[Bits(1), Bits(1)]),
                Answer(0x0041_3f40, &[Sample(12), Sample(21), Sample(24)]),
                Answer(0x0043_b1b0, &[Sample(13), Sample(22), Sample(25)]),
                Answer(0x0040_4dc0, &[Zero, Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Global(0x0119_77d8), Sample(11)),
                Set32(Global(0x0119_7820), Sample(15)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Bits(0x8000_0000)]),
                Answer(0x004f_05a0, &[Bits(1)]),
                Answer(0x0049_5d00, &[Bits(0x8000_0000)]),
                Answer(0x0049_5d20, &[Sample(9), Sample(19)]),
                Answer(0x0080_41a0, &[Zero, Bits(1)]),
                Answer(0x0041_3f40, &[Sample(21), Sample(24)]),
                Answer(0x0043_b1b0, &[Sample(22), Sample(25)]),
                Answer(0x0040_4dc0, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(3, 0x18),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0x14), Bits(0x8000_0000)),
                Set32(Global(0x0119_77d8), Sample(11)),
                Set32(Global(0x0119_7820), Sample(15)),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_28f0, &[Zero]),
                Answer(0x0043_b230, &[Sample(5)]),
                Answer(0x0065_3270, &[Bits(0x8000_0000)]),
                Answer(0x004f_05a0, &[Bits(1)]),
                Answer(0x0049_5d00, &[Bits(0x8000_0000)]),
                Answer(0x0049_5d20, &[Sample(9), Sample(19)]),
                Answer(0x0080_41a0, &[Bits(0x8000_0000), Bits(1)]),
                Answer(
                    0x0041_3f40,
                    &[Sample(12), Sample(16), Sample(21), Sample(24)],
                ),
                Answer(
                    0x0043_b1b0,
                    &[Sample(13), Sample(17), Sample(22), Sample(25)],
                ),
                Answer(0x0040_4dc0, &[Bits(0x8000_0000), Zero, Bits(1), Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_world_space_get_key_for_world_coord_paths() {
    Diff::new(
        entry!(0x0058_7440, reference_updates::tes_world_space_get_key_for_world_coord(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00ec_7595, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Bits(1), Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00ec_7595, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x00ec_75b1, &[Zero, Zero, Zero]),
                Answer(0x0040_6d90, &[Sample(10), Sample(11)]),
                Answer(0x0058_7410, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn extradataobjects_construct_paths() {
    Diff::new(entry!(0x0043_5fa0, reference_updates::extradataobjects_construct(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(4, 0xc),
                    Region(1, 4),
                    Region(11, 0xc),
                    Answer(0x0040_ec80, &[Sample(2)]),
                    Answer(0x0043_0830, &[At(4)]),
                    Slot(1, 0x1f4, &[At(11)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x0040_ec80, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ragdolldata_invoke_compare_439090_paths() {
    Diff::new(entry!(
        0x004d_a230,
        reference_updates::ragdolldata_invoke_compare_439090(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0043_9090, &[Zero])],
            &[Arguments(&[Zero, Zero]), Answer(0x0043_9090, &[Bits(0x80)])],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Answer(0x0043_9090, &[Bits(0x80)]),
                Slot(1, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Region(4, 4),
                Answer(0x0043_9090, &[Bits(0x80)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(4)]),
                Slot(4, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Region(4, 4),
                Answer(0x0043_9090, &[Bits(0x80)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(4)]),
                Slot(4, 0xc, &[Bits(0x8000_0000)]),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(4, 4),
                Region(0, 0x14),
                Region(6, 4),
                Answer(0x0043_9090, &[Bits(0x80)]),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(4)]),
                Slot(4, 0xc, &[Bits(0x8000_0000)]),
                Answer(0x0045_bc00, &[At(6)]),
                Answer(0x00a5_9540, &[Sample(10)]),
                Answer(0x0043_fa80, &[Sample(11)]),
                Answer(0x0043_d410, &[Sample(12)]),
                Slot(6, 0xb8, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn rag_doll_data_update_rag_doll_data_from_bip01_node_paths() {
    Diff::new(entry!(
        0x004d_a340,
        reference_updates::rag_doll_data_update_rag_doll_data_from_bip01_node(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(3)]),
                Slot(3, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(3)]),
                Slot(3, 0xc, &[Bits(1)]),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(3, 4),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x1d0, &[At(3)]),
                Slot(3, 0xc, &[Bits(1)]),
                Answer(0x0045_bc00, &[Bits(1)]),
                Answer(0x006a_9540, &[Sample(6)]),
                Answer(0x00a5_92c0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teswater_update_node_world_translate_paths() {
    Diff::new(entry!(
        0x004e_52f0,
        reference_updates::teswater_update_node_world_translate(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Region(3, 0xc),
            Region(8, 0x24),
            Slot(1, 0x1d0, &[Sample(2), Sample(7)]),
            Answer(0x0045_bb80, &[At(3)]),
            Answer(0x0046_1130, &[At(8)]),
            Answer(0x004e_5370, &[Sample(18)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_prepare_unload_paths() {
    Diff::new(entry!(
        0x0054_b750,
        reference_updates::tesobjectcell_invoke_cell_prepare_unload(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0054_5c10, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(7, 4),
                Region(4, 4),
                Region(5, 8),
                Set32(Member(3, 0), At(4)),
                Set32(Member(3, 4), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x8000)),
                Set32(Member(5, 0), Bits(0x8000)),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0054_5c10, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0043_fcd0, &[At(7)]),
                Slot(7, 0x10, &[Zero]),
                Slot(4, 0x1cc, &[Sample(10)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(5, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x8000)),
                Set32(Member(5, 0), Bits(0x8000)),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0054_5c10, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(5, 8),
                Region(11, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x8000)),
                Set32(Member(5, 0), At(11)),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0054_5c10, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0043_fcd0, &[Zero]),
                Slot(11, 0x1cc, &[Sample(16)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 8),
                Region(5, 8),
                Region(13, 4),
                Region(11, 4),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x8000)),
                Set32(Member(5, 0), At(11)),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0054_5c10, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0043_fcd0, &[At(13)]),
                Slot(13, 0x10, &[Bits(1)]),
                Answer(0x0054_b800, &[Sample(15)]),
                Slot(11, 0x1cc, &[Sample(16)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_detach_havok_paths() {
    Diff::new(entry!(
        0x0055_3700,
        reference_updates::tesobjectcell_detach_havok(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0042_5fd0, &[Bits(2)]),
                Answer(0x0045_43c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(13, 8),
                Region(15, 4),
                Set32(Member(11, 0), Zero),
                Set32(Member(11, 4), At(13)),
                Set32(Member(13, 0), At(15)),
                Set32(Member(13, 4), Zero),
                Set32(Global(0x011d_e134), Sample(21)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0053_7b30, &[Bits(1)]),
                Answer(0x0062_1e80, &[Sample(9)]),
                Answer(0x0054_1ac0, &[Sample(10)]),
                Answer(0x0096_04f0, &[At(11)]),
                Slot(15, 0x1c0, &[Sample(17)]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0055_2da0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x2c),
                Set32(Member(2, 0x28), Bits(1)),
                Answer(0x0042_5fd0, &[Bits(0x40)]),
                Answer(0x0045_43c0, &[At(2)]),
                Answer(0x0045_4380, &[Sample(3)]),
                Answer(0x00c6_a640, &[Sample(4)]),
                Answer(0x0061_f8e0, &[Sample(6)]),
                Answer(0x0048_93c0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x2c),
                Set32(Member(2, 0x28), Zero),
                Answer(0x0042_5fd0, &[Bits(0x40)]),
                Answer(0x0045_43c0, &[At(2)]),
                Answer(0x0045_4380, &[Sample(3)]),
                Answer(0x00c6_a640, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(11, 8),
                Region(12, 4),
                Region(13, 8),
                Region(15, 4),
                Set32(Member(11, 0), At(12)),
                Set32(Member(11, 4), At(13)),
                Set32(Member(13, 0), At(15)),
                Set32(Member(13, 4), Zero),
                Set32(Global(0x011d_e134), Sample(21)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0053_7b30, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(10)]),
                Answer(0x0096_04f0, &[At(11)]),
                Slot(12, 0x1c0, &[Sample(14)]),
                Slot(15, 0x1c0, &[Sample(17)]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0055_2da0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e134), Sample(21)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0053_7b30, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(10)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0055_2da0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(18, 0x2c),
                Set32(Global(0x011d_e134), Sample(21)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0053_7b30, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(10)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0045_43c0, &[At(18)]),
                Answer(0x0048_93c0, &[Sample(20)]),
                Answer(0x0055_2da0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(24)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(18, 0x2c),
                Set32(Global(0x011d_e134), Sample(21)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0053_7b30, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(10)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0045_43c0, &[At(18)]),
                Answer(0x0048_93c0, &[Sample(20)]),
                Answer(0x0055_2da0, &[Bits(2)]),
                Answer(0x00c6_8a00, &[Sample(23)]),
                Answer(0x0054_1ae0, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_test_cell_reference_nodes_paths() {
    Diff::new(entry!(0x0055_3bf0, reference_updates::tesobjectcell_test_cell_reference_nodes(Ptr, Ptr, u32, u32, f32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Zero, Sample(2), Sample(3), Bits(0xff80_1bb0)])], &[Arguments(&[Sample(0), Bits(0x2000_0000), Sample(2), Sample(3), Bits(0xff80_1bb0)]), Answer(0x0054_5710, &[Zero])], &[Arguments(&[Sample(0), Bits(0x2000_0000), Sample(2), Sample(3), Bits(0xff80_1bb0)]), Region(5,8), Region(7,4), Region(6,8), Set32(Member(5,4),At(6)), Set32(Member(5,0),At(7)), Set32(Member(6,4),Zero), Set32(Member(6,0),Zero), Answer(0x0054_5710, &[At(5)]), Slot(7,0x1d0, &[Bits(1), Sample(9)]), Answer(0x004b_2800, &[Zero])], &[Arguments(&[Sample(0), Bits(0x2000_0000), Sample(2), Sample(3), Bits(0xff80_1bb0)]), Region(5,8), Region(7,4), Region(6,8), Region(20,4), Set32(Member(5,4),At(6)), Set32(Member(5,0),At(7)), Set32(Member(6,4),Zero), Set32(Member(6,0),At(20)), Answer(0x0054_5710, &[At(5)]), Slot(7,0x1d0, &[Bits(1), Sample(9)]), Answer(0x004b_2800, &[Zero]), Slot(20,0x1d0, &[Zero])], &[Arguments(&[Sample(0), Bits(0x2000_0000), Sample(2), Sample(3), Bits(0xff80_1bb0)]), Region(5,8), Region(7,4), Region(6,8), Region(20,4), Region(26,0xc), Set32(Member(5,4),At(6)), Set32(Member(5,0),At(7)), Set32(Member(6,4),Zero), Set32(Member(6,0),At(20)), Answer(0x0054_5710, &[At(5)]), Slot(7,0x1d0, &[Bits(1), Sample(9)]), Answer(0x004b_2800, &[Zero, Bits(1)]), Slot(20,0x1d0, &[Bits(0x100), Sample(22)]), Answer(0x0050_0940, &[Sample(24)]), Answer(0x0096_8670, &[Sample(25)]), Answer(0x0041_3f40, &[At(26)]), Answer(0x0043_9ef0, &[Sample(30)]), Answer(0x0045_7990, &[Bits(0xff80_1bb0)])], &[Arguments(&[Sample(0), Bits(0x2000_0000), Sample(2), Sample(3), Bits(0xef80_1bb0)]), Region(5,8), Region(7,4), Region(6,8), Region(20,4), Region(26,0xc), Set32(Member(5,4),At(6)), Set32(Member(5,0),At(7)), Set32(Member(6,4),Bits(0x3436_0000)), Set32(Member(6,0),At(20)), Answer(0x0054_5710, &[At(5)]), Slot(7,0x1d0, &[Bits(1), Sample(9)]), Answer(0x004b_2800, &[Zero, Bits(1)]), Slot(20,0x1d0, &[Bits(0x100), Sample(22)]), Answer(0x0050_0940, &[Sample(24)]), Answer(0x0096_8670, &[Sample(25)]), Answer(0x0041_3f40, &[At(26)]), Answer(0x0043_9ef0, &[Sample(30)]), Answer(0x0045_7990, &[Bits(0xfb80_1bb0)])]], true).run().assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_references_2_paths() {
    Diff::new(entry!(
        0x0055_8c90,
        reference_updates::tesobjectcell_invoke_cell_references_2(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0096_04f0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x24),
                Region(10, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(10)),
                Set32(Member(10, 0), Zero),
                Answer(0x0096_04f0, &[At(1)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x24),
                Region(10, 8),
                Region(11, 4),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(10)),
                Set32(Member(10, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Answer(0x0096_04f0, &[At(1)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Slot(11, 0x100, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x24),
                Region(10, 8),
                Region(11, 0x24),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(10)),
                Set32(Member(10, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Answer(0x0096_04f0, &[At(1)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c), Zero]),
                Slot(11, 0x100, &[Zero]),
                Answer(0x0054_9580, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x24),
                Region(10, 8),
                Region(11, 0x24),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(10)),
                Set32(Member(10, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Answer(0x0096_04f0, &[At(1)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c), Zero]),
                Slot(11, 0x100, &[Zero]),
                Answer(0x0054_9580, &[Bits(0x40)]),
                Answer(0x0054_5cb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 8),
                Region(2, 0x24),
                Region(10, 8),
                Region(11, 0x24),
                Set32(Member(1, 0), At(2)),
                Set32(Member(1, 4), At(10)),
                Set32(Member(10, 0), At(11)),
                Set32(Member(10, 4), Zero),
                Answer(0x0096_04f0, &[At(1)]),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c), Zero]),
                Slot(11, 0x100, &[Zero]),
                Answer(0x0054_9580, &[Bits(0x40)]),
                Answer(0x0054_5cb0, &[Bits(0x8000_0000), Sample(17)]),
                Answer(0x00c6_a270, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_queued_attach_destruct_paths() {
    Diff::new(entry!(
        0x0055_9260,
        reference_updates::tesobjectcell_update_queued_attach_destruct(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x10),
                Region(6, 0x14),
                Region(18, 4),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0x10), Zero),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 0x14, &[At(18)]),
                Answer(0x0054_adb0, &[Sample(19)]),
                Slot(0, 0xc, &[Sample(20)]),
                Answer(0x0062_08d0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0xc),
                Region(6, 0x14),
                Region(7, 8),
                Region(12, 8),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(7, 0), At(12)),
                Slot(0, 4, &[Bits(4)]),
                Slot(0, 8, &[Zero, Bits(1)]),
                Answer(0x0055_9900, &[Sample(15)]),
                Answer(0x0062_08d0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_clear_m_ui_hash_size_paths() {
    Diff::new(entry!(
        0x0055_9bc0,
        reference_updates::tesobjectcell_clear_m_ui_hash_size(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 4),
                Region(8, 4),
                Region(10, 4),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(2, 4), At(8)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(10, 0), Zero),
                Slot(0, 0x10, &[Sample(4), Sample(9), Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 8),
                Region(8, 4),
                Region(10, 4),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), At(8)),
                Set32(Member(8, 0), At(10)),
                Set32(Member(10, 0), Zero),
                Slot(0, 0x10, &[Sample(9), Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_get_slot_paths() {
    Diff::new(entry!(0x0056_9620, reference_updates::tesobjectrefr_get_slot(Ptr, Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(2, 0xc),
                Region(1, 4),
                Slot(0, 0x1f4, &[At(2)]),
                Slot(1, 0x8c, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_get_slot_2_paths() {
    Diff::new(
        entry!(0x0057_c850, reference_updates::tesobjectrefr_get_slot_2(Ptr, u32, u32) -> bool),
    )
    .family(&CELL_REFS)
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
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 8),
                Region(10, 9),
                Region(2, 4),
                Set32(Member(0, 8), At(4)),
                Set32(Member(4, 0x10), At(5)),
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
fn extra_faction_changes_get_is_in_faction_paths() {
    Diff::new(
        entry!(0x0043_7010, reference_updates::extra_faction_changes_get_is_in_faction(Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 5),
                Region(6, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set8(Member(3, 4), Bits(0x80)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 5),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set8(Member(3, 4), Bits(0x80)),
                Set32(Member(2, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 5),
                Region(6, 8),
                Region(7, 4),
                Region(10, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set8(Member(3, 4), Bits(0x80)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0), Bits(0x40)),
                Set32(Member(6, 4), At(10)),
                Set32(Member(10, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 5),
                Region(6, 8),
                Region(7, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Set8(Member(3, 4), Bits(0x80)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0), Bits(0x40)),
                Set32(Member(6, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Region(2, 8),
                Region(3, 4),
                Region(6, 4),
                Region(7, 5),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 0), Bits(0x0008_0000)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(7, 0), Zero),
                Set8(Member(7, 4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn extra_faction_changes_get_is_expelled_paths() {
    Diff::new(entry!(0x0043_7080, reference_updates::extra_faction_changes_get_is_expelled(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 5),
                    Region(6, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set8(Member(3, 4), Bits(0xdf)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 5),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set8(Member(3, 4), Bits(0xdf)),
                    Set32(Member(2, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 5),
                    Region(6, 8),
                    Region(7, 5),
                    Region(10, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set8(Member(3, 4), Bits(0xdf)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 0), Zero),
                    Set8(Member(7, 4), Bits(0xfe)),
                    Set32(Member(6, 4), At(10)),
                    Set32(Member(10, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 5),
                    Region(6, 8),
                    Region(7, 5),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set8(Member(3, 4), Bits(0xdf)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 0), Zero),
                    Set8(Member(7, 4), Bits(0xfe)),
                    Set32(Member(6, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 4),
                    Region(6, 8),
                    Region(7, 5),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 0), Zero),
                    Set8(Member(7, 4), Bits(0xfe)),
                    Set32(Member(6, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(2, 8),
                    Region(3, 4),
                    Region(6, 4),
                    Region(7, 5),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(2, 4), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 0), Zero),
                    Set8(Member(7, 4), Bits(0xff)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn xtel_update_data_prepare_paths() {
    Diff::new(entry!(
        0x0043_a420,
        reference_updates::xtel_update_data_prepare(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1d),
                Region(1, 0x10),
                Set32(Member(0, 0), At(1)),
                Answer(0x0055_a400, &[Sample(2)]),
                Answer(0x0040_3d30, &[Sample(3)]),
                Answer(0x0040_1500, &[Zero, Zero]),
                Answer(0x0048_5990, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1d),
                Region(1, 0x10),
                Set32(Member(0, 0), At(1)),
                Answer(0x0055_a400, &[Sample(2)]),
                Answer(0x0040_3d30, &[Sample(3)]),
                Answer(0x0040_1500, &[Bits(1), Zero]),
                Answer(0x0041_4030, &[Sample(13)]),
                Answer(0x0048_5990, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1d),
                Region(1, 0x10),
                Set32(Member(0, 0), At(1)),
                Answer(0x0055_a400, &[Sample(2)]),
                Answer(0x0040_3d30, &[Sample(3)]),
                Answer(0x0040_1500, &[Bits(1), Bits(1)]),
                Answer(0x0041_4030, &[Sample(13), Sample(16)]),
                Answer(0x0048_5990, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teswater_set_render_state_counters_paths() {
    Diff::new(entry!(
        0x004e_cb10,
        reference_updates::teswater_set_render_state_counters(u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1)]), Set32(Global(0x011f_f9dc), Bits(1))],
            &[Arguments(&[Bits(1)]), Set32(Global(0x011f_f9dc), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_update_reference_get_3_d_paths() {
    Diff::new(entry!(
        0x0054_abd0,
        reference_updates::tesobjectcell_update_reference_get_3_d(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[Bits(1), Zero]), Answer(0x0043_fcd0, &[Zero])],
            &[
                Arguments(&[Bits(1), Zero]),
                Set32(Global(0x011c_a1e0), Zero),
                Answer(0x0043_fcd0, &[Bits(1), Sample(7)]),
                Answer(0x0054_ad60, &[Sample(4)]),
                Answer(0x00ec_658f, &[Sample(5)]),
                Answer(0x0044_24e0, &[Sample(6)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0040_5430, &[Sample(9)]),
                Answer(0x0044_2550, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(1), Zero]),
                Set32(Global(0x011c_a1e0), Bits(1)),
                Answer(0x0043_fcd0, &[Bits(1), Sample(7)]),
                Answer(0x0044_24e0, &[Sample(6)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0040_5430, &[Sample(9)]),
                Answer(0x0044_2550, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(1), Zero]),
                Set32(Global(0x011c_a1e0), Zero),
                Answer(0x0043_fcd0, &[Bits(1), Sample(7)]),
                Answer(0x0054_ad60, &[Sample(4)]),
                Answer(0x00ec_658f, &[Sample(5)]),
                Answer(0x0044_24e0, &[Sample(6)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Answer(0x0054_acf0, &[Sample(10)]),
                Answer(0x0066_b0d0, &[Sample(11), Sample(12)]),
                Answer(0x0054_adb0, &[Sample(13)]),
                Answer(0x0055_9260, &[Sample(14)]),
                Answer(0x0062_08d0, &[Sample(15)]),
                Answer(0x0044_2550, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_data_handler_flag_4226_e0_paths() {
    Diff::new(entry!(
        0x0054_b950,
        reference_updates::tesobjectcell_invoke_data_handler_flag_4226_e0(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0042_26e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_df38), Sample(4)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_df38), Sample(4)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(6)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(7, 8),
                Region(9, 8),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_df38), Sample(4)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(6)]),
                Answer(0x0096_04f0, &[At(7)]),
                Answer(0x0057_a2f0, &[Bits(1), Bits(1)]),
                Answer(0x0057_a370, &[Bits(1), Bits(1)]),
                Answer(0x0057_9ac0, &[Sample(12), Sample(17)]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(7, 8),
                Region(9, 8),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_df38), Sample(4)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), At(9)),
                Set32(Member(9, 0), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(6)]),
                Answer(0x0096_04f0, &[At(7)]),
                Answer(0x0057_a2f0, &[Bits(1)]),
                Answer(0x0057_a370, &[Bits(1)]),
                Answer(0x0057_9ac0, &[Sample(12)]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(7, 8),
                Region(9, 8),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Set32(Global(0x011d_df38), Sample(4)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(7, 4), At(9)),
                Set32(Member(9, 0), Zero),
                Set32(Member(9, 4), Zero),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0054_1ac0, &[Sample(6)]),
                Answer(0x0096_04f0, &[At(7)]),
                Answer(0x0057_a2f0, &[Bits(1)]),
                Answer(0x0057_9ac0, &[Sample(12)]),
                Answer(0x0054_1ae0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_reference_test_57_a2_f0_paths() {
    Diff::new(entry!(
        0x0054_ba00,
        reference_updates::tesobjectcell_invoke_reference_test_57_a2_f0(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0057_a2f0, &[Bits(1), Bits(1)]),
                Answer(0x0057_a370, &[Sample(6), Sample(11)]),
                Answer(0x0057_9ac0, &[Sample(7), Sample(12)]),
                Answer(0x0054_1ae0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(4, 8),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0057_a2f0, &[Bits(1)]),
                Answer(0x0057_a370, &[Sample(6)]),
                Answer(0x0057_9ac0, &[Sample(7)]),
                Answer(0x0054_1ae0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_attach_lights_paths() {
    Diff::new(entry!(
        0x0054_ba80,
        reference_updates::tes_object_cell_attach_lights(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(3, 8),
                Region(5, 8),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0054_1ae0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(3, 8),
                Region(5, 8),
                Set32(Member(3, 0), Bits(0x8000_0000)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0057_28c0, &[Sample(6)]),
                Answer(0x0054_1ae0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(3, 8),
                Region(5, 8),
                Set32(Member(3, 0), Bits(0x8000_0000)),
                Set32(Member(3, 4), At(5)),
                Set32(Member(5, 0), Bits(0x8000_0000)),
                Set32(Member(5, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(2)]),
                Answer(0x0096_04f0, &[At(3)]),
                Answer(0x0057_29e0, &[Sample(7), Sample(11)]),
                Answer(0x0054_1ae0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_extra_list_get_entry_29_paths() {
    Diff::new(entry!(
        0x0054_baf0,
        reference_updates::tesobjectcell_invoke_extra_list_get_entry_29(Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(3, 0x24),
                Region(4, 8),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(4, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0040_1170, &[Bits(0x1e)]),
                Answer(0x005d_43c0, &[Sample(7)]),
                Answer(0x0041_8250, &[Bits(1)]),
                Answer(0x0050_de20, &[Sample(9)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(3, 0x24),
                Region(4, 8),
                Region(10, 0x24),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), At(10)),
                Set32(Member(4, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0040_1170, &[Bits(0x1e), Zero]),
                Answer(0x005d_43c0, &[Sample(7)]),
                Answer(0x0041_8250, &[Bits(1)]),
                Answer(0x0050_de20, &[Sample(9)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Region(3, 0x24),
                Region(4, 8),
                Region(10, 0x24),
                Set32(Member(2, 0), At(3)),
                Set32(Member(2, 4), At(4)),
                Set32(Member(4, 0), At(10)),
                Set32(Member(4, 4), Zero),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0040_1170, &[Bits(0x1e), Bits(0x1e)]),
                Answer(0x005d_43c0, &[Sample(7), Sample(14)]),
                Answer(0x0041_8250, &[Bits(1), Zero]),
                Answer(0x0050_de20, &[Sample(9)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_query_form_type_1e_paths() {
    Diff::new(entry!(0x0054_bb90, reference_updates::tesobjectcell_query_form_type_1e(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0054_1ac0, &[Sample(1)]),
                    Answer(0x0096_04f0, &[Zero]),
                    Answer(0x0054_1ae0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(4, 8),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(4, 4), Zero),
                    Answer(0x0054_1ac0, &[Sample(1)]),
                    Answer(0x0096_04f0, &[At(2)]),
                    Answer(0x0054_1ae0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(4, 8),
                    Region(7, 0x24),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), At(7)),
                    Set32(Member(4, 4), Zero),
                    Answer(0x0054_1ac0, &[Sample(1)]),
                    Answer(0x0096_04f0, &[At(2)]),
                    Answer(0x0040_1170, &[Bits(0x1e)]),
                    Answer(0x0054_1ae0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 8),
                    Region(4, 8),
                    Region(7, 0x24),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), At(4)),
                    Set32(Member(4, 0), At(7)),
                    Set32(Member(4, 4), Zero),
                    Answer(0x0054_1ac0, &[Sample(1)]),
                    Answer(0x0096_04f0, &[At(2)]),
                    Answer(0x0040_1170, &[Bits(0x8000_001e)]),
                    Answer(0x0054_1ae0, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_query_in_order_paths() {
    Diff::new(
        entry!(0x0054_cf20, reference_updates::tesobjectcell_query_in_order(Ptr, Ptr, u8) -> Ptr),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Bits(1)])],
            &[
                Arguments(&[Sample(0), Bits(0x2000_0000), Bits(1)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x2000_0000), Bits(1)]),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3000_0000), Bits(1)]),
                Region(4, 8),
                Region(6, 0x24),
                Region(5, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(6, 0x20), Bits(1)),
                Set32(Member(6, 8), Bits(0x20)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3000_0000), Bits(1)]),
                Region(4, 8),
                Region(6, 0x24),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), At(6)),
                Set32(Member(6, 0x20), Bits(1)),
                Set32(Member(6, 8), Bits(0x20)),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3000_0000), Zero]),
                Region(4, 8),
                Region(6, 0x24),
                Region(5, 8),
                Region(11, 0x24),
                Region(10, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(6, 0x20), Zero),
                Set32(Member(5, 4), At(10)),
                Set32(Member(5, 0), At(11)),
                Set32(Member(11, 0x20), Bits(0x0100_0000)),
                Set32(Member(10, 4), Zero),
                Set32(Member(10, 0), Zero),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3000_0000), Zero]),
                Region(4, 8),
                Region(6, 0x24),
                Region(5, 8),
                Region(11, 0x24),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(6, 0x20), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), At(11)),
                Set32(Member(11, 0x20), Bits(0x0100_0000)),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0100_0000), Zero]),
                Region(4, 8),
                Region(6, 0x24),
                Region(5, 8),
                Region(11, 0x24),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(6, 0x20), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), At(11)),
                Set32(Member(11, 0x20), Bits(0x0100_0000)),
                Answer(0x0054_1ac0, &[Sample(3)]),
                Answer(0x0096_04f0, &[At(4)]),
                Answer(0x0054_1ae0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_reference_update_for_flag_paths() {
    Diff::new(entry!(
        0x0055_49d0,
        reference_updates::tesobjectcell_invoke_reference_update_for_flag(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(0xffff_ff54), Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xb4),
                Region(4, 4),
                Set32(Member(0, 0xac), Bits(1)),
                Set32(Member(0, 0xb0), At(4)),
                Set32(Member(4, 0), Zero),
                Answer(0x0057_7390, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_references_paths() {
    Diff::new(entry!(
        0x0055_8ba0,
        reference_updates::tesobjectcell_invoke_cell_references(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Answer(0x0096_04f0, &[Zero]),
                Answer(0x0055_8c30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 8),
                Region(6, 8),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0055_8c30, &[Bits(1), Zero, Zero]),
                Answer(0x0055_8c60, &[Sample(9), Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 8),
                Region(6, 4),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0055_8c30, &[Bits(1), Zero]),
                Answer(0x0055_8c60, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn remove_all_update_m_ui_count_paths() {
    Diff::new(entry!(
        0x0055_9c30,
        reference_updates::remove_all_update_m_ui_count(Ptr)
    ))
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
                Answer(0x0055_9c90, &[Sample(3), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_clean_up_traps_paths() {
    Diff::new(entry!(
        0x0057_6760,
        reference_updates::tes_object_refr_clean_up_traps(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0045_43c0, &[Zero]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x008d_6f30, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x24),
                Set32(Member(2, 0x20), Zero),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0045_43c0, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x24),
                Set32(Member(2, 0x20), Bits(1)),
                Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                Answer(0x0045_43c0, &[At(2)]),
                Answer(0x0057_6800, &[Sample(4)]),
                Answer(0x0062_0130, &[Sample(5)]),
                Answer(0x0062_de90, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_get_paths() {
    Diff::new(entry!(0x0057_c400, reference_updates::tesobjectrefr_get(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(0x0002_0000)),
                    Set32(Member(0, 4), Zero),
                ],
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(3, 0x10),
                    Set32(Member(0, 0xc), Bits(0x0002_0000)),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(3, 0x10),
                    Region(5, 0x10),
                    Set32(Member(0, 0xc), Bits(0x0002_0000)),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0xc), Bits(0x0080_0000)),
                    Set32(Member(3, 4), At(5)),
                    Set32(Member(5, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Region(3, 0x10),
                    Set32(Member(0, 0xc), Bits(0x0002_0000)),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0xc), Bits(0x0080_0000)),
                    Set32(Member(3, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesworldspace_test_region_point_build_xy_paths() {
    Diff::new(
        entry!(0x0058_8d10, reference_updates::tesworldspace_test_region_point_build_xy(Ptr, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0058_6260, &[Zero])],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 8),
                Region(7, 0xc),
                Region(8, 0x24),
                Region(12, 8),
                Region(20, 8),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), At(8)),
                Set32(Member(8, 8), Zero),
                Set32(Member(8, 0x20), Zero),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), Zero),
                Set32(Member(7, 8), At(20)),
                Set32(Member(20, 0), Bits(1)),
                Set32(Member(20, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
                Answer(0x0054_9580, &[Bits(1), Zero]),
                Answer(0x0044_1110, &[At(12)]),
                Answer(0x004f_8360, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 8),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 8),
                Region(7, 8),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
            ],
            &[
                Arguments(&[Bits(0x80), At(1)]),
                Region(1, 8),
                Region(7, 0xc),
                Region(20, 8),
                Region(21, 0x24),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), Bits(0x4000_0000)),
                Set32(Member(7, 8), At(20)),
                Set32(Member(20, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(21, 0x20), Bits(0x80)),
                Set32(Member(20, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
                Answer(0x0054_9580, &[Zero, Bits(2)]),
                Answer(0x0044_1110, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x80), At(1)]),
                Region(1, 8),
                Region(7, 0xc),
                Region(20, 8),
                Region(21, 0x24),
                Region(25, 8),
                Region(28, 4),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), Bits(0x4000_0000)),
                Set32(Member(7, 8), At(20)),
                Set32(Member(20, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(21, 0x20), Bits(0x80)),
                Set32(Member(25, 0), Bits(1)),
                Set32(Member(25, 4), At(28)),
                Set32(Member(28, 0), Zero),
                Set32(Member(20, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
                Answer(0x0054_9580, &[Zero, Bits(2)]),
                Answer(0x0044_1110, &[At(25)]),
                Answer(0x004f_8360, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x80), At(1)]),
                Region(1, 8),
                Region(7, 0xc),
                Region(20, 8),
                Region(21, 0x24),
                Region(25, 8),
                Region(28, 8),
                Region(31, 4),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), Bits(0x4000_0000)),
                Set32(Member(7, 8), At(20)),
                Set32(Member(20, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(21, 0x20), Bits(0x80)),
                Set32(Member(25, 0), Bits(1)),
                Set32(Member(25, 4), At(28)),
                Set32(Member(28, 0), Bits(0x8000_0000)),
                Set32(Member(28, 4), At(31)),
                Set32(Member(31, 0), Zero),
                Set32(Member(20, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
                Answer(0x0054_9580, &[Zero, Bits(2)]),
                Answer(0x0044_1110, &[At(25)]),
                Answer(0x004f_8360, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x80), At(1)]),
                Region(1, 8),
                Region(7, 0xc),
                Region(20, 8),
                Region(21, 0x24),
                Region(25, 8),
                Region(28, 8),
                Set32(Global(0x011c_3f2c), Sample(5)),
                Set32(Member(7, 4), Bits(0x4000_0000)),
                Set32(Member(7, 8), At(20)),
                Set32(Member(20, 0), At(21)),
                Set32(Member(21, 8), Zero),
                Set32(Member(21, 0x20), Bits(0x80)),
                Set32(Member(25, 0), Bits(1)),
                Set32(Member(25, 4), At(28)),
                Set32(Member(28, 0), Bits(0x8000_0000)),
                Set32(Member(28, 4), Zero),
                Set32(Member(20, 4), Zero),
                Answer(0x0058_6260, &[Bits(8)]),
                Answer(0x004f_7070, &[Sample(6)]),
                Answer(0x0041_69d0, &[At(7)]),
                Answer(0x0054_9580, &[Zero, Bits(2)]),
                Answer(0x0044_1110, &[At(25)]),
                Answer(0x004f_8360, &[Bits(1), Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teleportdata_initialize_offset_paths() {
    Diff::new(entry!(
        0x0043_a280,
        reference_updates::teleportdata_initialize_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0x1c)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_world_location_bgs_world_location_paths() {
    Diff::new(
        entry!(0x0043_a3c0, reference_updates::bgs_world_location_bgs_world_location(Ptr, Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0xc),
            Region(0, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_set_record_paths() {
    Diff::new(entry!(
        0x0045_0470,
        reference_updates::tes_set_record(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Bits(1), Sample(1)]),
            Set32(Global(0x011a_fe8c), Sample(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_set_record_2_paths() {
    Diff::new(entry!(
        0x0045_04f0,
        reference_updates::tes_set_record_2(u32, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Bits(1), Sample(1)]),
            Set32(Global(0x011a_d7bc), Sample(2)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsdecalmanager_initialize_decal_origin_paths() {
    Diff::new(entry!(0x004a_0d30, reference_updates::bgsdecalmanager_initialize_decal_origin(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x40), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsdecalmanager_initialize_decal_vector_paths() {
    Diff::new(entry!(0x004a_0d60, reference_updates::bgsdecalmanager_initialize_decal_vector(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x4c), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn copy_water_matrix_paths() {
    Diff::new(entry!(0x004e_75d0, reference_updates::copy_water_matrix(u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x68), Region(1, 0x24)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_point2_construct_paths() {
    Diff::new(entry!(0x004e_8e40, reference_updates::ni_point2_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011f_4980), Sample(1)),
                Set32(Global(0x011f_4984), Sample(3)),
                Set32(Global(0x011f_426c), Sample(7)),
                Set32(Global(0x011f_4270), Sample(9)),
                Set32(Global(0x011f_4274), Sample(11)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn teswater_initialize_offset_paths() {
    Diff::new(entry!(
        0x004e_a880,
        reference_updates::teswater_initialize_offset(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x10),
            Region(0, 0x164),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teswater_update_d3_dx_matrix_multiply_paths() {
    Diff::new(
        entry!(0x004e_d140, reference_updates::teswater_update_d3_dx_matrix_multiply(u32, u32, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 0x40),
            Answer(0x00ee_6de0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modelloader_get_c_form_type_paths() {
    Diff::new(entry!(0x0044_0e30, reference_updates::modelloader_get_c_form_type(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 5),
                Set8(Member(0, 4), Bits(1)),
                Set32(Global(0x0118_7010), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_u_float8_get_ufloat8_table_paths() {
    Diff::new(entry!(0x0057_7bf0, reference_updates::hk_u_float8_get_ufloat8_table(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set8(Member(0, 0), Bits(1)),
                Set32(Global(0x010c_794c), Sample(2)),
            ]],
            true,
        )
        .run()
        .assert_same();
}
