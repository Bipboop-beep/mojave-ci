//! Exercise each path separately, retaining the object graph, callback results,
//! and virtual slots that make that path reachable.
use engine_core::typed::diff::{Diff, Input};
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

use engine_typed::dispatch::{runtime_objects, DISPATCH};

#[test]
fn query_compare_paths() {
    Diff::new(entry!(0x0080_2a20, runtime_objects::query_compare(Ptr, u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(3)),
                    Answer(0x0045_64f0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0001)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(1)),
                    Answer(0x0045_64f0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(2)),
                    Answer(0x0045_64f0, &[Bits(0x0200_0000), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn trespass_package_update_package_init_load_game_paths() {
    Diff::new(entry!(
        0x009f_98e0,
        runtime_objects::trespass_package_update_package_init_load_game(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x90),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Member(0, 0x8c), Bits(1)),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x90),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Member(0, 0x8c), Zero),
                Answer(0x0067_9a90, &[Sample(2)]),
                Answer(0x0048_39c0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn e_pointer_get_e_pointer_paths() {
    Diff::new(entry!(0x009f_9d60, runtime_objects::e_pointer_get_e_pointer(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), At(1)]), Region(0, 0x2c), Region(1, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_media_sample_query_interface_id_paths() {
    Diff::new(entry!(0x009f_a580, runtime_objects::c_media_sample_query_interface_id(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x009f_9980, &[Zero, Zero, Bits(1)]),
                Answer(0x009f_ceb0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn wait_for_multiple_objects_update_wait_for_multiple_objects_paths() {
    Diff::new(entry!(0x009f_e500, runtime_objects::wait_for_multiple_objects_update_wait_for_multiple_objects(Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x80), Answer(0x00fd_f108, &[Zero])], &[Arguments(&[At(0)]), Region(0,0x80), Answer(0x00fd_f108, &[Bits(1), Bits(1), Zero]), Answer(0x009f_e420, &[Sample(4), Sample(6)])]], false).run().assert_same();
}

#[test]
fn clear_paths() {
    Diff::new(entry!(0x00a2_5810, runtime_objects::clear(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b89),
                    Set8(Member(0, 0x1b88), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b89),
                    Region(2, 0x24),
                    Set8(Member(0, 0x1b88), Bits(0x80)),
                    Set32(Member(0, 0x1b80), At(2)),
                    Answer(0x00ee_820a, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn x_input_set_state_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x00a2_69f0,
        runtime_objects::x_input_set_state_update_frame_bytes(u32, i32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x4000_0000)]),
                Region(0, 4),
                Answer(0x00a2_6520, &[Sample(2), Sample(3)]),
                Answer(0x00ee_820a, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_make_handle_paths() {
    Diff::new(entry!(
        0x00a3_0640,
        runtime_objects::update_make_handle(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Set32(Member(0, 0), Bits(2)),
            Set32(Global(0x0109_b220), Bits(1)),
            Set32(Member(0, 4), Bits(1)),
            Set32(Member(0, 8), Bits(1)),
            Set32(Member(0, 0xc), Zero),
            Set32(Member(0, 0x10), Zero),
            Answer(0x00a5_b690, &[Sample(2), Sample(6), Sample(9)]),
            Answer(0x00fd_f1c4, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_array_update_array_set_size_paths() {
    Diff::new(
        entry!(0x00a5_b4b0, runtime_objects::ni_t_array_update_array_set_size(Ptr, Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xe),
                Region(4, 8),
                Set32(Member(1, 0), Bits(0x4000_0000)),
                Set16(Member(0, 0xa), Bits(2)),
                Set32(Member(0, 4), At(4)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xc),
                Set32(Member(1, 0), Bits(0x4000_0000)),
                Set16(Member(0, 0xa), Zero),
                Set32(Member(0, 4), Bits(0x3434_0000)),
                Set16(Member(0, 8), Bits(3)),
                Answer(0x0096_ae90, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x10),
                Set32(Member(1, 0), Bits(0x4000_0000)),
                Set16(Member(0, 0xa), Zero),
                Set32(Member(0, 4), Bits(0x3434_0000)),
                Set16(Member(0, 8), Zero),
                Answer(0x0096_ad30, &[Sample(10)]),
                Answer(0x0096_ae90, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_2_paths() {
    Diff::new(entry!(0x00a9_6800, runtime_objects::destruct_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x44), Bits(1)),
                    Set32(Member(0, 0x48), Bits(1)),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x68), Zero),
                    Answer(0x00aa_10f0, &[Sample(3), Sample(5), Sample(9)]),
                    Answer(
                        0x00aa_4060,
                        &[Sample(7), Sample(11), Sample(13), Sample(15)],
                    ),
                    Answer(0x00a6_7c70, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x44), Bits(1)),
                    Set32(Member(0, 0x48), Zero),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x68), Zero),
                    Answer(0x00aa_10f0, &[Sample(3), Sample(5), Sample(9)]),
                    Answer(0x00aa_4060, &[Sample(7), Sample(11), Sample(13)]),
                    Answer(0x00a6_7c70, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x44), Zero),
                    Set32(Member(0, 0x48), Zero),
                    Set32(Member(0, 0x64), Bits(1)),
                    Set32(Member(0, 0x68), Bits(2)),
                    Answer(
                        0x00aa_10f0,
                        &[Sample(3), Sample(5), Sample(9), Sample(17), Sample(19)],
                    ),
                    Answer(0x00aa_4060, &[Sample(7), Sample(11)]),
                    Answer(0x00a6_7c70, &[Sample(20)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_string_size_paths() {
    Diff::new(entry!(0x00ad_66e0, runtime_objects::query_string_size(u32, u32, u32, u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[
                        Bits(0xffff_ffe0),
                        Bits(0xffff_ffe0),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                    ]),
                    Answer(0x0044_a730, &[Sample(6), Sample(11)]),
                ],
                &[
                    Arguments(&[
                        Bits(0xffff_ffc4),
                        Bits(0xffff_fffc),
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                    ]),
                    Answer(0x0044_a730, &[Sample(6), Sample(11)]),
                    Answer(0x00ad_6990, &[Sample(7), Sample(9)]),
                    Answer(0x00ad_6bb0, &[Sample(8), Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_string_size_2_paths() {
    Diff::new(
        entry!(0x00ad_68c0, runtime_objects::query_string_size_2(u32, u32, u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[
                Bits(0xffff_ffe0),
                Bits(0xffff_ffe0),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ])],
            &[
                Arguments(&[
                    Bits(0xffff_ffc4),
                    Bits(0xffff_fffc),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Answer(0x00ad_6990, &[Sample(6), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn swap_strings_paths() {
    Diff::new(entry!(0x00ad_6bb0, runtime_objects::swap_strings(u32, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), At(1)]), Region(0, 0x1c), Region(1, 0x1c)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x00b4_3db0, runtime_objects::get_offset(u32) -> i32))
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
                    Region(0, 0x20),
                    Region(1, 0x68),
                    Set32(Member(0, 0x1c), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_data_checksum_paths() {
    Diff::new(entry!(0x00b4_7c50, runtime_objects::update_data_checksum(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(2)]),
                    Region(0, 0x20),
                    Region(4, 0x1c),
                    Set32(Member(0, 4), Bits(0x0400_0003)),
                    Set32(Member(0, 0x1c), At(4)),
                    Set32(Member(4, 0x18), Zero),
                    Answer(0x00ec_44d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0002)]),
                    Region(0, 0x20),
                    Region(4, 0x1c),
                    Set32(Member(0, 4), Bits(0x0400_0003)),
                    Set32(Member(0, 0x1c), At(4)),
                    Set32(Member(4, 0x18), Zero),
                    Answer(0x00ec_44d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0xc000_0000)]),
                    Region(0, 0x34),
                    Region(4, 0x1c),
                    Set32(Member(0, 4), Bits(0x4000_0000)),
                    Set32(Member(0, 0x1c), At(4)),
                    Set32(Member(4, 0x18), Bits(1)),
                    Answer(0x00b4_9e20, &[Sample(8)]),
                    Answer(0x00ec_44d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0xc000_0000)]),
                    Region(0, 0x34),
                    Region(4, 0x1c),
                    Set32(Member(0, 4), Bits(0x4000_0000)),
                    Set32(Member(0, 0x1c), At(4)),
                    Set32(Member(4, 0x18), Bits(2)),
                    Answer(0x00b4_a070, &[Sample(9)]),
                    Answer(0x00ec_44d0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn reverse_code_bits_paths() {
    Diff::new(entry!(0x00b4_dab0, runtime_objects::reverse_code_bits(u32, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[Arguments(&[Sample(0), Bits(2)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_viewer_strings_update_base_get_viewer_strings_paths() {
    Diff::new(entry!(0x00ba_8780, runtime_objects::get_viewer_strings_update_base_get_viewer_strings(Ptr, Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,0x10), Set32(Global(0x0120_043c),Sample(3)), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(0x200)), Set16(Member(1,0xe),Zero), Answer(0x00b6_90d0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ad30, &[Sample(8)]), Answer(0x0096_ae90, &[Sample(9)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0xc), Set32(Global(0x0120_043c),Sample(3)), Set16(Member(1,0xa),Bits(0x200)), Set16(Member(1,8),Bits(0x4200)), Answer(0x00b6_90d0, &[Sample(2)]), Answer(0x00a7_d330, &[Sample(4)]), Answer(0x0096_ae90, &[Sample(9)])]], false).goes_by_address(&[0x00a7_d330]).run().assert_same();
}

#[test]
fn bs_material_emittance_mult_controller_create_clone_paths() {
    Diff::new(entry!(0x00bc_3110, runtime_objects::bs_material_emittance_mult_controller_create_clone(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00aa_13e0, &[Zero]), Answer(0x00a5_7620, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Answer(0x00aa_13e0, &[At(2)]), Answer(0x00a5_7640, &[Sample(3)]), Answer(0x00a5_7620, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn bs_refraction_fire_period_controller_create_clone_paths() {
    Diff::new(entry!(0x00bc_3370, runtime_objects::bs_refraction_fire_period_controller_create_clone(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00aa_13e0, &[Zero]), Answer(0x00a5_7620, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Answer(0x00aa_13e0, &[At(2)]), Answer(0x00a5_7640, &[Sample(3)]), Answer(0x00a5_7620, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn bs_refraction_strength_controller_create_clone_paths() {
    Diff::new(entry!(0x00bc_3620, runtime_objects::bs_refraction_strength_controller_create_clone(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00aa_13e0, &[Zero]), Answer(0x00a5_7620, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Answer(0x00aa_13e0, &[At(2)]), Answer(0x00a5_7640, &[Sample(3)]), Answer(0x00a5_7620, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn set_offset_paths() {
    Diff::new(entry!(
        0x00c0_bba0,
        runtime_objects::set_offset(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 0x28),
                Region(3, 4),
                Region(2, 0xb4),
                Region(5, 4),
                Region(4, 0xc),
                Set32(Member(1, 0x24), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(2, 0xb0), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Global(0x011f_9510), Sample(7)),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 0x28),
                Region(3, 4),
                Region(2, 0xb4),
                Region(5, 4),
                Region(4, 0xc),
                Set32(Member(1, 0x24), At(3)),
                Set32(Member(3, 0), At(4)),
                Set32(Member(2, 0xb0), At(5)),
                Set32(Member(5, 0), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_stage_setup_2_paths() {
    Diff::new(
        entry!(0x00c0_bcf0, runtime_objects::update_stage_setup_2(Ptr, u32, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2), Bits(4)]),
                Region(1, 0x28),
                Region(4, 0x14),
                Region(2, 0xb4),
                Region(6, 4),
                Region(5, 0xc),
                Set32(Member(1, 0x24), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(2, 0xb0), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(2, 0x20), Zero),
                Set32(Global(0x011f_9510), Sample(10)),
                Answer(0x00bb_9640, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), Bits(4)]),
                Region(1, 0x28),
                Region(4, 0x14),
                Region(2, 0xb4),
                Region(6, 4),
                Region(5, 0xc),
                Set32(Member(1, 0x24), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(2, 0xb0), At(6)),
                Set32(Member(6, 0), Bits(1)),
                Answer(0x00bb_9640, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), Bits(4)]),
                Region(1, 0x28),
                Region(4, 0x14),
                Region(2, 0xb4),
                Region(6, 4),
                Region(5, 0xc),
                Set32(Member(1, 0x24), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(2, 0xb0), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(2, 0x20), Bits(0x80)),
                Set32(Global(0x011f_9518), Sample(9)),
                Answer(0x00bb_9640, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_attach_points_add_pair_paths() {
    Diff::new(entry!(
        0x00c6_5490,
        runtime_objects::bs_attach_points_add_pair(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00c4_c8d0])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00aa_3e40, &[Bits(1)]),
                Answer(0x00c6_4d10, &[Sample(4)]),
                Answer(0x00c4_c8d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00aa_3e40, &[Zero]),
                Answer(0x00c4_c8d0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_3_paths() {
    Diff::new(entry!(0x00cb_c4a0, runtime_objects::destruct_3(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set32(Member(0, 0x10), Bits(2)),
                    Set32(Member(0, 0x14), Bits(1)),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set32(Member(0, 0x28), Bits(1)),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(0, 0x30), Bits(1)),
                    Answer(
                        0x00c9_05b0,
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
                            Sample(23),
                        ],
                    ),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x14), Bits(1)),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set32(Member(0, 0x28), Bits(1)),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Set32(Member(0, 0x30), Bits(1)),
                    Answer(
                        0x00c9_05b0,
                        &[
                            Sample(3),
                            Sample(5),
                            Sample(7),
                            Sample(9),
                            Sample(13),
                            Sample(15),
                            Sample(17),
                            Sample(19),
                            Sample(21),
                            Sample(23),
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
fn bhk_pose_array_create_paths() {
    Diff::new(entry!(0x00cc_1290, runtime_objects::bhk_pose_array_create() -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x18),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a5_d3a0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_fixed_string_update_body_paths() {
    Diff::new(entry!(
        0x00e7_ecd0,
        runtime_objects::ni_fixed_string_update_body(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Set8(Member(0, 0x5f), Zero),
                Answer(0x00e7_de30, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Set8(Member(0, 0x5f), Bits(0x10)),
                Set32(Member(0, 0x18), Zero),
                Set32(Global(0x0126_f6cc), Sample(19)),
                Answer(0x00e8_91f0, &[Sample(6)]),
                Answer(0x00e8_9220, &[Sample(7)]),
                Answer(0x00e7_ec00, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Region(8, 0xc),
                Set8(Member(0, 0x5f), Bits(0x10)),
                Set32(Member(0, 0x18), At(8)),
                Set32(Member(8, 8), Zero),
                Set32(Global(0x0109_b220), Zero),
                Set32(Global(0x0126_f6cc), Sample(19)),
                Answer(0x00e8_91f0, &[Sample(6)]),
                Answer(0x00e8_9220, &[Sample(7)]),
                Answer(0x00aa_04e0, &[Sample(12)]),
                Answer(0x00e7_ec00, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Region(8, 0xc),
                Set8(Member(0, 0x5f), Bits(0x10)),
                Set32(Member(0, 0x18), At(8)),
                Set32(Member(8, 8), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Set32(Global(0x0126_f6cc), Sample(19)),
                Answer(0x00e8_91f0, &[Sample(6)]),
                Answer(0x00e8_9220, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(11)]),
                Answer(0x00aa_04e0, &[Sample(12)]),
                Answer(0x00fd_f1c4, &[Sample(13)]),
                Answer(0x00e7_ec00, &[Sample(20)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00aa_04e0, 0x00e8_91f0, 0x00e8_9220])
    .run()
    .assert_same();
}

#[test]
fn get_limit_paths() {
    Diff::new(entry!(0x00eb_fc80, runtime_objects::get_limit(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x31)])],
                &[Arguments(&[Bits(1)])],
                &[Arguments(&[Bits(0xd2)])],
                &[Arguments(&[Bits(0x52)])],
                &[Arguments(&[Bits(0x0002_01d2)])],
                &[Arguments(&[Bits(0x1d2)])],
                &[Arguments(&[Bits(0x12)])],
                &[Arguments(&[Bits(6)])],
                &[Arguments(&[Bits(0x10)])],
                &[Arguments(&[Bits(4)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn cxx_throw_exception_paths() {
    Diff::new(entry!(
        0x00ec_7894,
        runtime_objects::cxx_throw_exception(u32, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 1),
                Set32(Global(0x010f_1f80), Sample(2)),
                Set32(Global(0x010f_1f84), Sample(3)),
                Set32(Global(0x010f_1f88), Sample(4)),
                Set32(Global(0x010f_1f8c), Sample(5)),
                Set32(Global(0x010f_1f90), Sample(6)),
                Set32(Global(0x010f_1f94), Sample(7)),
                Set32(Global(0x010f_1f98), Sample(8)),
                Set32(Global(0x010f_1f9c), Sample(9)),
                Set8(Member(1, 0), Zero),
                Answer(0x00fd_f154, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(Global(0x010f_1f80), Sample(2)),
                Set32(Global(0x010f_1f84), Sample(3)),
                Set32(Global(0x010f_1f88), Sample(4)),
                Set32(Global(0x010f_1f8c), Sample(5)),
                Set32(Global(0x010f_1f90), Sample(6)),
                Set32(Global(0x010f_1f94), Sample(7)),
                Set32(Global(0x010f_1f98), Sample(8)),
                Set32(Global(0x010f_1f9c), Sample(9)),
                Answer(0x00fd_f154, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 1),
                Set32(Global(0x010f_1f80), Sample(2)),
                Set32(Global(0x010f_1f84), Sample(3)),
                Set32(Global(0x010f_1f88), Sample(4)),
                Set32(Global(0x010f_1f8c), Sample(5)),
                Set32(Global(0x010f_1f90), Sample(6)),
                Set32(Global(0x010f_1f94), Sample(7)),
                Set32(Global(0x010f_1f98), Sample(8)),
                Set32(Global(0x010f_1f9c), Sample(9)),
                Set8(Member(1, 0), Bits(8)),
                Answer(0x00fd_f154, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn close_handle_read_global_paths() {
    Diff::new(entry!(
        0x00ee_628e,
        runtime_objects::close_handle_read_global()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_2f74), Zero),
                Set32(Global(0x011c_2f70), Zero),
                Answer(0x00fd_f07c, &[Sample(1), Sample(3)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_2f74), Bits(u32::MAX)),
                Set32(Global(0x011c_2f70), Zero),
                Answer(0x00fd_f07c, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x008c_71d0, runtime_objects::destruct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Answer(0x00ec_782f, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_named_filter_paths() {
    Diff::new(entry!(0x009f_c5a0, runtime_objects::construct_named_filter(Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), At(4), Sample(5)]),
                Region(0, 0x4c),
                Region(4, 0x10),
                Answer(0x009f_cee0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_color_key_initialize_offset_paths() {
    Diff::new(entry!(
        0x00a2_9690,
        runtime_objects::ni_color_key_initialize_offset(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
            Region(3, 0x10),
            Set32(Global(0x011a_9bd0), Sample(4)),
            Set32(Global(0x011a_9bd4), Sample(6)),
            Set32(Global(0x011a_9bd8), Sample(8)),
            Set32(Global(0x011a_9bdc), Sample(10)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_count_paths() {
    Diff::new(entry!(
        0x00a6_2110,
        runtime_objects::initialize_globals_count()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011a_a2a0), Sample(0)),
            Set32(Global(0x011f_4600), Sample(1)),
            Set32(Global(0x011a_a2a4), Sample(2)),
            Set32(Global(0x011f_4604), Sample(3)),
            Set32(Global(0x011a_a2a8), Sample(4)),
            Set32(Global(0x011f_4608), Sample(5)),
            Set32(Global(0x011a_a2ac), Sample(6)),
            Set32(Global(0x011f_460c), Sample(7)),
            Set32(Global(0x011a_a2b0), Sample(8)),
            Set32(Global(0x011f_4610), Sample(9)),
            Set32(Global(0x011a_a2b4), Sample(10)),
            Set32(Global(0x011f_4614), Sample(11)),
            Set32(Global(0x011a_a2b8), Sample(12)),
            Set32(Global(0x011f_4618), Sample(13)),
            Set32(Global(0x011a_a2bc), Sample(14)),
            Set32(Global(0x011f_461c), Sample(15)),
            Set32(Global(0x011a_a2c0), Sample(16)),
            Set32(Global(0x011f_4620), Sample(17)),
            Set32(Global(0x011a_a2c4), Sample(18)),
            Set32(Global(0x011f_4624), Sample(19)),
            Set32(Global(0x011a_a2c8), Sample(20)),
            Set32(Global(0x011f_4628), Sample(21)),
            Set32(Global(0x011a_a2cc), Sample(22)),
            Set32(Global(0x011f_462c), Sample(23)),
            Set32(Global(0x011a_a2d0), Sample(24)),
            Set32(Global(0x011f_4630), Sample(25)),
            Set32(Global(0x011a_a2d4), Sample(26)),
            Set32(Global(0x011f_4634), Sample(27)),
            Set32(Global(0x011a_a2d8), Sample(28)),
            Set32(Global(0x011f_4638), Sample(29)),
            Set32(Global(0x011a_a2dc), Sample(30)),
            Set32(Global(0x011f_463c), Sample(31)),
            Set32(Global(0x011a_a2e0), Sample(32)),
            Set32(Global(0x011f_4640), Sample(33)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_skin_data_construct_paths() {
    Diff::new(entry!(0x00a8_54c0, runtime_objects::ni_skin_data_construct(u32, u32, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(0, 0x48),
                Region(3, 0x34),
                Answer(0x00a5_d3a0, &[Sample(5)]),
                Answer(0x00a8_53c0, &[Sample(36)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a8_53c0]).run()
        .assert_same();
}

#[test]
fn volumetric_fog_shader_property_construct_paths() {
    Diff::new(
        entry!(0x00bc_37b0, runtime_objects::volumetric_fog_shader_property_construct(Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x70),
            Set32(Global(0x0101_6410), Sample(7)),
            Set32(Global(0x011a_9be0), Sample(8)),
            Set32(Global(0x011a_9be4), Sample(9)),
            Set32(Global(0x011a_9be8), Sample(10)),
            Answer(0x00ba_8e50, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn return_textures_update_effect_return_paths() {
    Diff::new(
        entry!(0x00c0_4960, runtime_objects::return_textures_update_effect_return(Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00b4_f510, &[Sample(1)]),
            Answer(0x00ba_3aa0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn effect_motion_blur_construct_paths() {
    Diff::new(entry!(0x00c0_49c0, runtime_objects::effect_motion_blur_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .goes_by_address(&[0x00a9_0180])
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Set32(Global(0x0101_6248), Sample(14)),
                Answer(0x00ba_4080, &[Sample(1)]),
                Answer(0x00a9_0180, &[Sample(13)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn borrow_textures_update_borrow_rendered_texture_paths() {
    Diff::new(entry!(0x00c0_5370, runtime_objects::borrow_textures_update_borrow_rendered_texture(Ptr, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ba_3840, &[Sample(2), Sample(4)]), Answer(0x00ba_3aa0, &[Sample(3), Sample(5)])]], false).run().assert_same();
}

#[test]
fn effect_volumetric_fog_construct_paths() {
    Diff::new(entry!(0x00c0_5680, runtime_objects::effect_volumetric_fog_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Answer(0x00ba_4080, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_water_listener_paths() {
    Diff::new(entry!(0x00cb_75d0, runtime_objects::construct_water_listener(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn bhk_liquid_action_ctor_paths() {
    Diff::new(entry!(0x00cb_c550, runtime_objects::bhk_liquid_action_ctor(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x3d),
                Set32(Global(0x0126_8154), Sample(4)),
                Set32(Global(0x0126_8118), Sample(5)),
                Set32(Global(0x011f_426c), Sample(11)),
                Set32(Global(0x011f_4270), Sample(13)),
                Set32(Global(0x011f_4274), Sample(15)),
                Set32(Global(0x0126_841c), Sample(21)),
                Answer(0x00c8_7c30, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_local_and_return_descriptor_paths() {
    Diff::new(entry!(0x00d2_c8a0, runtime_objects::construct_local_and_return_descriptor() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_16bc), Sample(1)),
                Answer(0x00d2_c7e0, &[Sample(0)]),
                Answer(0x00ec_408c, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(0x00d5_4d80, runtime_objects::initialize_count(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tidy_global_paths() {
    Diff::new(entry!(0x00ec_34a8, runtime_objects::tidy_global()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_fb98), Sample(2)),
                Answer(0x00ec_32e3, &[Sample(0)]),
                Answer(0x00ec_3487, &[Sample(1)]),
                Answer(0x00ec_330b, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn call_catch_block2_paths() {
    Diff::new(
        entry!(0x00ec_402c, runtime_objects::call_catch_block2(Ptr, u32, u32, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Set32(Global(0x011c_16bc), Sample(5)),
            Answer(0x00ed_1550, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_material_resource_construct_paths() {
    Diff::new(entry!(0x00ee_a580, runtime_objects::ni_material_resource_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Set32(Global(0x0109_b220), Sample(4)),
                Answer(0x00fd_f1c0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_fader_data_paths() {
    Diff::new(entry!(
        0x00f8_c180,
        runtime_objects::initialize_fader_data()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set8(Global(0x011d_8828), Sample(0)),
            Set32(Global(0x011d_882c), Sample(1)),
            Set32(Global(0x011d_8830), Sample(2)),
            Set32(Global(0x011d_8834), Sample(3)),
            Set32(Global(0x011d_8838), Sample(4)),
            Set32(Global(0x011d_883c), Sample(5)),
            Set8(Global(0x011d_8844), Sample(7)),
            Set32(Global(0x011d_8848), Sample(8)),
            Set32(Global(0x011d_884c), Sample(9)),
            Set32(Global(0x011d_8850), Sample(10)),
            Set32(Global(0x011d_8854), Sample(11)),
            Set32(Global(0x011d_8858), Sample(12)),
            Set8(Global(0x011d_8860), Sample(14)),
            Set32(Global(0x011d_8864), Sample(15)),
            Set32(Global(0x011d_8868), Sample(16)),
            Set32(Global(0x011d_886c), Sample(17)),
            Set32(Global(0x011d_8870), Sample(18)),
            Set32(Global(0x011d_8874), Sample(19)),
            Answer(0x0063_3c90, &[Sample(6), Sample(13), Sample(20)]),
            Answer(0x00ec_658f, &[Sample(21)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_empty_pointer_table_paths() {
    Diff::new(entry!(
        0x00fb_5820,
        runtime_objects::initialize_empty_pointer_table()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_4514), Sample(0)),
            Set32(Global(0x011f_4518), Sample(1)),
            Set32(Global(0x011f_451c), Sample(2)),
            Set32(Global(0x011f_4520), Sample(3)),
            Set32(Global(0x011f_4524), Sample(4)),
            Set32(Global(0x011f_4528), Sample(5)),
            Set32(Global(0x011f_452c), Sample(6)),
            Set32(Global(0x011f_4530), Sample(7)),
            Set32(Global(0x011f_4534), Sample(8)),
            Set32(Global(0x011f_4538), Sample(9)),
            Answer(0x00ec_658f, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_4_paths() {
    Diff::new(entry!(0x00fb_59a0, runtime_objects::initialize_globals_4()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0109_b220), Sample(0)),
                Set32(Global(0x011f_49b0), Sample(1)),
                Set32(Global(0x011f_49b4), Sample(2)),
                Set32(Global(0x011f_49b8), Sample(3)),
                Set32(Global(0x011f_49bc), Sample(4)),
                Set32(Global(0x011f_49c0), Sample(5)),
                Set32(Global(0x011f_49c4), Sample(6)),
                Set32(Global(0x011f_49c8), Sample(7)),
                Set32(Global(0x011f_49cc), Sample(8)),
                Set32(Global(0x011f_49d0), Sample(9)),
                Set32(Global(0x011f_49d4), Sample(10)),
                Answer(0x00ec_658f, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_globals_5_paths() {
    Diff::new(entry!(0x00fb_6270, runtime_objects::initialize_globals_5()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0109_b220), Sample(0)),
                Set32(Global(0x011f_5e9c), Sample(1)),
                Set32(Global(0x011f_5ea0), Sample(2)),
                Set32(Global(0x011f_5ea4), Sample(3)),
                Set32(Global(0x011f_5ea8), Sample(4)),
                Answer(0x00ec_658f, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_globals_6_paths() {
    Diff::new(entry!(0x00fc_02b0, runtime_objects::initialize_globals_6()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0104_da48), Sample(1)),
                Set32(Global(0x011b_889c), Sample(2)),
                Answer(0x00ca_9360, &[Sample(0)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_member_count_paths() {
    Diff::new(entry!(
        0x0098_7820,
        runtime_objects::invoke_member_count(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0099_0890, &[Zero]),
                Slot(1, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 4),
                Region(6, 4),
                Region(1, 4),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(3), At(6)]),
                Slot(3, 0x428, &[Zero]),
                Slot(6, 0x428, &[Bits(1)]),
                Answer(0x0098_0a30, &[Sample(8)]),
                Slot(1, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 4),
                Region(6, 4),
                Region(1, 4),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0090_3600, &[At(3), At(6)]),
                Slot(3, 0x428, &[Zero]),
                Slot(6, 0x428, &[Bits(1)]),
                Answer(0x0098_0a30, &[Sample(8)]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0098_6500, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn copy_media_type_paths() {
    Diff::new(entry!(0x009f_9bb0, runtime_objects::copy_media_type(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x48),
                    Region(0, 0x48),
                    Set32(Member(1, 0x3c), Bits(1)),
                    Set32(Member(1, 0x40), Bits(1)),
                    Answer(0x00fd_f460, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x48),
                    Region(0, 0x48),
                    Region(32, 4),
                    Set32(Member(1, 0x3c), At(32)),
                    Set32(Member(1, 0x40), Zero),
                    Slot(32, 4, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x48),
                    Region(0, 0x48),
                    Region(32, 4),
                    Set32(Member(1, 0x3c), At(32)),
                    Set32(Member(1, 0x40), Bits(0x8000_0000)),
                    Answer(0x00fd_f460, &[Bits(0x2000_0000)]),
                    Answer(0x00ec_44d0, &[Sample(39)]),
                    Slot(32, 4, &[Sample(40)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x48),
                    Region(0, 0x48),
                    Set32(Member(1, 0x3c), Zero),
                    Set32(Member(1, 0x40), Bits(0x8000_0000)),
                    Answer(0x00fd_f460, &[Bits(0x2000_0000)]),
                    Answer(0x00ec_44d0, &[Sample(39)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_enum_media_types_update_argument_paths() {
    Diff::new(
        entry!(0x009f_be40, runtime_objects::c_enum_media_types_update_argument(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x1000_0000)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set32(Member(0, 0xc), Zero),
                Slot(2, 0x10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0000)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set32(Member(0, 0xc), Bits(1)),
                Slot(2, 0x10, &[Bits(1)]),
                Answer(0x009f_9c70, &[Sample(6)]),
                Slot(2, 0x34, &[Sample(7)]),
                Answer(0x009f_9c60, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_enum_pins_update_operator_new_paths() {
    Diff::new(
        entry!(0x009f_c6d0, runtime_objects::c_enum_pins_update_operator_new(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(1, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), Zero),
                Slot(2, 0x14, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(1, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), Zero),
                Slot(2, 0x14, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(1, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), Zero),
                Slot(2, 0x14, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x009f_c600, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(1, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), Zero),
                Slot(2, 0x14, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x009f_c600, &[Bits(0x2000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_enum_media_types_update_operator_new_paths() {
    Diff::new(entry!(0x009f_c7e0, runtime_objects::c_enum_media_types_update_operator_new(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(0, 0xc), Zero),
                    Slot(2, 0x10, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(0, 0xc), Zero),
                    Slot(2, 0x10, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(0, 0xc), Zero),
                    Slot(2, 0x10, &[Zero]),
                    Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                    Answer(0x009f_c780, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Region(1, 4),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(0, 0xc), Zero),
                    Slot(2, 0x10, &[Zero]),
                    Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                    Answer(0x009f_c780, &[Bits(0x2000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_offset_paths() {
    Diff::new(entry!(0x00a2_2bf0, runtime_objects::invoke_offset(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b88),
                    Region(9, 4),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 8), At(9)),
                    Set32(Member(0, 0x1b84), Zero),
                    Answer(0x00a2_52d0, &[Sample(2)]),
                    Slot(9, 8, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b88),
                    Region(9, 4),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 8), At(9)),
                    Set32(Member(0, 0x1b84), Zero),
                    Slot(9, 8, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b88),
                    Region(3, 4),
                    Region(9, 4),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0x2c), At(3)),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 8), At(9)),
                    Set32(Member(0, 0x1b84), Zero),
                    Slot(3, 0x20, &[Sample(4)]),
                    Slot(3, 8, &[Sample(5)]),
                    Slot(9, 8, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1b88),
                    Region(3, 4),
                    Region(9, 4),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0x2c), At(3)),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 8), At(9)),
                    Set32(Member(0, 0x1b84), Bits(1)),
                    Slot(3, 0x20, &[Sample(4)]),
                    Slot(3, 8, &[Sample(5)]),
                    Slot(9, 8, &[Sample(10)]),
                    Answer(0x00aa_4060, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn controls_clear_keystrokes_paths() {
    Diff::new(entry!(0x00a2_37b0, runtime_objects::controls_clear_keystrokes(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(1, 4),
                    Set32(Member(0, 0x2c), At(1)),
                    Slot(1, 0x28, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn delete_this_release_paths() {
    Diff::new(entry!(
        0x00a3_0700,
        runtime_objects::delete_this_release(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0), Zero),
                Answer(0x00fd_f1c4, &[Bits(0x0001_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(4, 4),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0), At(4)),
                Answer(0x00fd_f1c4, &[Bits(0x0001_0000), Zero]),
                Slot(4, 4, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn allocate_bytes_paths() {
    Diff::new(entry!(0x00aa_1070, runtime_objects::allocate_bytes(u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Global(0x011f_6080), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Slot(2, 4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hair_shader_property_update_pp_lighting_copy_members_paths() {
    Diff::new(entry!(
        0x00bc_3db0,
        runtime_objects::hair_shader_property_update_pp_lighting_copy_members(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x180),
                Region(0, 0x180),
                Set32(Member(1, 0x17c), Bits(0x0001_0000)),
                Set32(Member(0, 0x17c), Zero),
                Answer(0x00b6_65d0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x180),
                Region(0, 0x180),
                Set32(Member(1, 0x17c), Bits(0x40)),
                Set32(Member(0, 0x17c), Bits(0x40)),
                Answer(0x00b6_65d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x180),
                Region(0, 0x180),
                Set32(Member(1, 0x17c), Zero),
                Set32(Member(0, 0x17c), Bits(0x40)),
                Answer(0x00b6_65d0, &[Sample(3)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x180),
                Region(0, 0x180),
                Region(4, 4),
                Set32(Member(1, 0x17c), At(4)),
                Set32(Member(0, 0x17c), Bits(0x40)),
                Answer(0x00b6_65d0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(4, 4, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_stage_setup_paths() {
    Diff::new(entry!(0x00c0_bae0, runtime_objects::update_stage_setup(Ptr, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), At(2), Bits(4)]),
                Region(1, 0x28),
                Region(4, 0x14),
                Region(2, 4),
                Region(5, 0xc),
                Set32(Member(1, 0x24), At(4)),
                Set32(Member(4, 0x10), At(5)),
                Slot(2, 0xf4, &[Sample(6)]),
                Answer(0x00bb_9640, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_offset_2_paths() {
    Diff::new(entry!(
        0x00c0_bb50,
        runtime_objects::initialize_offset_2(Ptr, u32, u32, u8)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), At(2), Bits(1)]),
                Region(2, 0xb4),
                Region(4, 8),
                Region(1, 0x28),
                Region(6, 0x1c),
                Region(7, 0xc),
                Region(9, 8),
                Region(10, 0xc),
                Region(13, 0xc),
                Set32(Member(2, 0xac), At(4)),
                Set32(Member(1, 0x24), At(6)),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(2, 0xb0), At(9)),
                Set32(Member(6, 0x14), At(10)),
                Set32(Member(6, 0x18), At(13)),
                Slot(2, 0xf4, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2), Zero]),
                Region(2, 0xb4),
                Region(4, 8),
                Region(1, 0x28),
                Region(6, 0x18),
                Region(7, 0xc),
                Region(9, 8),
                Region(10, 0xc),
                Set32(Member(2, 0xac), At(4)),
                Set32(Member(1, 0x24), At(6)),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(2, 0xb0), At(9)),
                Set32(Member(6, 0x14), At(10)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_pose_array_register_streamables_paths() {
    Diff::new(
        entry!(0x00cc_1310, runtime_objects::bhk_pose_array_register_streamables(Ptr, Ptr) -> u8),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00a5_d2f0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x00a5_d2f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x00a5_d2f0, &[Bits(0x80)]),
                Slot(1, 0x20, &[Sample(5), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_name_buffer_paths() {
    Diff::new(entry!(0x00af_3bd0, runtime_objects::query_name_buffer(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00af_4070, &[Sample(2), Sample(3)]),
                Answer(0x00af_3c40, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn initialize_paths() {
    Diff::new(entry!(0x00fb_8f80, runtime_objects::initialize()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x00b3_b770, &[Sample(0)]),
                Answer(0x00ec_658f, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_timer_read_paths() {
    Diff::new(entry!(
        0x0080_0650,
        runtime_objects::update_timer_read(Ptr, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x2ac),
            Answer(0x0082_5c00, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_timer_read_2_paths() {
    Diff::new(entry!(
        0x0080_06b0,
        runtime_objects::update_timer_read_2(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x290),
            Answer(0x0082_5c00, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_wave_paths() {
    Diff::new(entry!(0x0080_07b0, runtime_objects::update_wave(Ptr, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 4),
                Region(5, 4),
                Region(0, 0x2b4),
                Region(8, 4),
                Answer(0x0040_3e20, &[At(2), At(5), At(8)]),
                Answer(0x00c5_d320, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_wave_2_paths() {
    Diff::new(entry!(
        0x0080_0820,
        runtime_objects::update_wave_2(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 4),
            Region(0, 0x2c4),
            Set32(Global(0x0101_2070), Sample(5)),
            Set32(Global(0x0101_2074), Sample(6)),
            Set32(Global(0x0101_1588), Sample(7)),
            Set32(Global(0x0101_158c), Sample(8)),
            Answer(0x0040_3e20, &[At(2)]),
            Answer(0x004e_44d0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_object_construct_paths() {
    Diff::new(entry!(0x00a3_16a0, runtime_objects::ni_object_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x73),
                Set32(Global(0x0109_b220), Sample(3)),
                Set32(Global(0x0109_6548), Sample(12)),
                Set32(Global(0x0101_5f5c), Sample(16)),
                Answer(0x00a5_d3a0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_transform_element_paths() {
    Diff::new(entry!(0x00a3_62f0, runtime_objects::construct_transform_element(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Global(0x011a_8400), Sample(1)),
                Set32(Global(0x011a_8404), Sample(3)),
                Set32(Global(0x011a_8408), Sample(5)),
                Set32(Global(0x011f_3704), Sample(7)),
                Set32(Global(0x011f_3708), Sample(9)),
                Set32(Global(0x011f_370c), Sample(11)),
                Set32(Global(0x011f_3710), Sample(13)),
                Set32(Global(0x0109_6b8c), Sample(15)),
                Set32(Global(0x0101_5f5c), Sample(25)),
                Set32(Global(0x011a_9448), Sample(27)),
                Set32(Global(0x011a_944c), Sample(29)),
                Set32(Global(0x011a_9450), Sample(31)),
                Set32(Global(0x011a_9454), Sample(33)),
                Set32(Global(0x011a_9458), Sample(35)),
                Set32(Global(0x011a_945c), Sample(37)),
                Set32(Global(0x011a_9460), Sample(39)),
                Set32(Global(0x011a_9464), Sample(41)),
                Set32(Global(0x011a_9468), Sample(43)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_persistent_src_texture_renderer_data_construct_paths() {
    Diff::new(
        entry!(0x00a9_81d0, runtime_objects::ni_persistent_src_texture_renderer_data_construct(u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x94),
            Answer(0x00a5_d3a0, &[Sample(1)]),
            Answer(0x00a7_cca0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_member_clear_paths() {
    Diff::new(entry!(
        0x00b0_4420,
        runtime_objects::update_member_clear(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Answer(0x00aa_4060, &[Sample(2), Sample(4), Sample(6)]),
            Answer(0x0044_a730, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn install_table_and_call_paths() {
    Diff::new(entry!(
        0x00b4_aad0,
        runtime_objects::install_table_and_call(u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x16b8),
            Answer(0x00b4_ab70, &[Sample(1)]),
            Answer(0x00b4_ab80, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn hkp_character_state_manager_destruct_paths() {
    Diff::new(
        entry!(0x00cb_c460, runtime_objects::hkp_character_state_manager_destruct(Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], false)
    .run()
    .assert_same();
}

#[test]
fn initialize_reciprocal_setting_paths() {
    Diff::new(entry!(
        0x00f5_87a0,
        runtime_objects::initialize_reciprocal_setting()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 4),
            Set32(Global(0x011c_cc60), Sample(2)),
            Answer(0x0040_3e20, &[At(0)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_record_paths() {
    Diff::new(entry!(
        0x00fa_9220,
        runtime_objects::initialize_globals_record()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011a_9448), Sample(0)),
            Set32(Global(0x011e_09ec), Sample(1)),
            Set32(Global(0x011a_944c), Sample(2)),
            Set32(Global(0x011e_09f0), Sample(3)),
            Set32(Global(0x011a_9450), Sample(4)),
            Set32(Global(0x011e_09f4), Sample(5)),
            Set32(Global(0x011a_9454), Sample(6)),
            Set32(Global(0x011e_09f8), Sample(7)),
            Set32(Global(0x011a_9458), Sample(8)),
            Set32(Global(0x011e_09fc), Sample(9)),
            Set32(Global(0x011a_945c), Sample(10)),
            Set32(Global(0x011e_0a00), Sample(11)),
            Set32(Global(0x011a_9460), Sample(12)),
            Set32(Global(0x011e_0a04), Sample(13)),
            Set32(Global(0x011a_9464), Sample(14)),
            Set32(Global(0x011e_0a08), Sample(15)),
            Set32(Global(0x011a_9468), Sample(16)),
            Set32(Global(0x011e_0a0c), Sample(17)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_reciprocal_integer_paths() {
    Diff::new(entry!(
        0x00fb_49d0,
        runtime_objects::initialize_reciprocal_integer()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011a_7ed4), Sample(0)),
            Set32(Global(0x011f_3658), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_record_2_paths() {
    Diff::new(entry!(
        0x00fb_8d00,
        runtime_objects::initialize_globals_record_2()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x010a_578c), Sample(0)),
            Set32(Global(0x0103_4208), Sample(1)),
            Set32(Global(0x0103_420c), Sample(2)),
            Set32(Global(0x011f_8d98), Sample(3)),
            Set32(Global(0x0106_5770), Sample(4)),
            Set32(Global(0x0106_5774), Sample(5)),
            Set32(Global(0x011f_8d9c), Sample(6)),
            Set32(Global(0x0102_40b8), Sample(7)),
            Set32(Global(0x0102_40bc), Sample(8)),
            Set32(Global(0x011f_8da0), Sample(9)),
            Set32(Global(0x010a_57d0), Sample(10)),
            Set32(Global(0x010a_57d4), Sample(11)),
            Set32(Global(0x011f_8da4), Sample(12)),
            Set32(Global(0x011f_8da8), Sample(13)),
            Set32(Global(0x010a_57c8), Sample(14)),
            Set32(Global(0x010a_57cc), Sample(15)),
            Set32(Global(0x011f_8dac), Sample(16)),
            Set32(Global(0x0107_2fd0), Sample(17)),
            Set32(Global(0x0107_2fd4), Sample(18)),
            Set32(Global(0x011f_8db0), Sample(19)),
            Set32(Global(0x0101_2060), Sample(20)),
            Set32(Global(0x0101_2064), Sample(21)),
            Set32(Global(0x011f_8db4), Sample(22)),
            Set32(Global(0x010a_57c0), Sample(23)),
            Set32(Global(0x010a_57c4), Sample(24)),
            Set32(Global(0x011f_8db8), Sample(25)),
            Set32(Global(0x0102_0758), Sample(26)),
            Set32(Global(0x0102_075c), Sample(27)),
            Set32(Global(0x011f_8dbc), Sample(28)),
            Set32(Global(0x010a_57b8), Sample(29)),
            Set32(Global(0x010a_57bc), Sample(30)),
            Set32(Global(0x011f_8dc0), Sample(31)),
            Set32(Global(0x0102_40b0), Sample(32)),
            Set32(Global(0x0102_40b4), Sample(33)),
            Set32(Global(0x011f_8dc4), Sample(34)),
            Set32(Global(0x0101_db80), Sample(35)),
            Set32(Global(0x0101_db84), Sample(36)),
            Set32(Global(0x011f_8dc8), Sample(37)),
            Set32(Global(0x0106_d4c8), Sample(38)),
            Set32(Global(0x0106_d4cc), Sample(39)),
            Set32(Global(0x011f_8dcc), Sample(40)),
            Set32(Global(0x0103_5700), Sample(41)),
            Set32(Global(0x0103_5704), Sample(42)),
            Set32(Global(0x011f_8dd0), Sample(43)),
            Set32(Global(0x010a_57b0), Sample(44)),
            Set32(Global(0x010a_57b4), Sample(45)),
            Set32(Global(0x011f_8dd4), Sample(46)),
            Set32(Global(0x011f_8dd8), Sample(47)),
            Set32(Global(0x010a_57a8), Sample(48)),
            Set32(Global(0x010a_57ac), Sample(49)),
            Set32(Global(0x011f_8ddc), Sample(50)),
            Set32(Global(0x011f_8de0), Sample(51)),
            Set32(Global(0x011f_8de4), Sample(52)),
            Set32(Global(0x0103_5708), Sample(53)),
            Set32(Global(0x0103_570c), Sample(54)),
            Set32(Global(0x011f_8de8), Sample(55)),
            Set32(Global(0x0102_e438), Sample(56)),
            Set32(Global(0x0102_e43c), Sample(57)),
            Set32(Global(0x011f_8dec), Sample(58)),
            Set32(Global(0x0103_56f8), Sample(59)),
            Set32(Global(0x0103_56fc), Sample(60)),
            Set32(Global(0x011f_8df0), Sample(61)),
            Set32(Global(0x010a_57a0), Sample(62)),
            Set32(Global(0x010a_57a4), Sample(63)),
            Set32(Global(0x011f_8df4), Sample(64)),
            Set32(Global(0x0102_1928), Sample(65)),
            Set32(Global(0x0102_192c), Sample(66)),
            Set32(Global(0x011f_8df8), Sample(67)),
            Set32(Global(0x010a_5798), Sample(68)),
            Set32(Global(0x010a_579c), Sample(69)),
            Set32(Global(0x011f_8dfc), Sample(70)),
            Set32(Global(0x010a_5790), Sample(71)),
            Set32(Global(0x010a_5794), Sample(72)),
            Set32(Global(0x011f_8e00), Sample(73)),
            Set32(Global(0x0101_5a40), Sample(74)),
            Set32(Global(0x0101_5a44), Sample(75)),
            Set32(Global(0x011f_8e04), Sample(76)),
            Set32(Global(0x0107_2f80), Sample(77)),
            Set32(Global(0x0107_2f84), Sample(78)),
            Set32(Global(0x011f_8e08), Sample(79)),
            Set32(Global(0x0101_5a38), Sample(80)),
            Set32(Global(0x0101_5a3c), Sample(81)),
            Set32(Global(0x011f_8e0c), Sample(82)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_globals_limit_paths() {
    Diff::new(entry!(
        0x00fb_dde0,
        runtime_objects::initialize_globals_limit()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011b_1c50), Sample(0)),
            Set32(Global(0x0126_8370), Sample(1)),
            Set32(Global(0x011b_1c54), Sample(2)),
            Set32(Global(0x0126_8374), Sample(3)),
            Set32(Global(0x011b_1c58), Sample(4)),
            Set32(Global(0x0126_8378), Sample(5)),
            Set32(Global(0x011b_1c5c), Sample(6)),
            Set32(Global(0x0126_837c), Sample(7)),
            Set32(Global(0x011b_1c60), Sample(8)),
            Set32(Global(0x0126_8380), Sample(9)),
            Set32(Global(0x011b_1c64), Sample(10)),
            Set32(Global(0x0126_8384), Sample(11)),
            Set32(Global(0x011b_1c68), Sample(12)),
            Set32(Global(0x0126_8388), Sample(13)),
            Set32(Global(0x011b_1c6c), Sample(14)),
            Set32(Global(0x0126_838c), Sample(15)),
            Set32(Global(0x011b_1c70), Sample(16)),
            Set32(Global(0x0126_8390), Sample(17)),
            Set32(Global(0x011b_1c74), Sample(18)),
            Set32(Global(0x0126_8394), Sample(19)),
            Set32(Global(0x011b_1c78), Sample(20)),
            Set32(Global(0x0126_8398), Sample(21)),
            Set32(Global(0x011b_1c7c), Sample(22)),
            Set32(Global(0x0126_839c), Sample(23)),
            Set32(Global(0x011b_1c80), Sample(24)),
            Set32(Global(0x0126_83a0), Sample(25)),
            Set32(Global(0x011b_1c84), Sample(26)),
            Set32(Global(0x0126_83a4), Sample(27)),
            Set32(Global(0x011b_1c88), Sample(28)),
            Set32(Global(0x0126_83a8), Sample(29)),
            Set32(Global(0x011b_1c8c), Sample(30)),
            Set32(Global(0x0126_83ac), Sample(31)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_enum_pins_destruct_paths() {
    Diff::new(entry!(
        0x009f_9f70,
        runtime_objects::c_enum_pins_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Region(2, 0x10),
            Set32(Member(0, 0xc), At(2)),
            SlotAt(Member(2, 0xc), 128, 8, &[Sample(3)]),
            Answer(0x009f_d320, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_enum_media_types_destruct_paths() {
    Diff::new(entry!(
        0x009f_a100,
        runtime_objects::c_enum_media_types_destruct(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Region(2, 0x10),
            Set32(Member(0, 8), At(2)),
            SlotAt(Member(2, 0xc), 128, 8, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_u32_paths() {
    Diff::new(entry!(0x009f_a2f0, runtime_objects::get_u32(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x10),
                Set32(Member(0, 0x28), At(1)),
                SlotAt(Member(1, 0xc), 128, 4, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_u32_2_paths() {
    Diff::new(entry!(0x009f_a310, runtime_objects::get_u32_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x10),
                Set32(Member(0, 0x28), At(1)),
                SlotAt(Member(1, 0xc), 128, 8, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn e_pointer_update_e_pointer_paths() {
    Diff::new(entry!(0x009f_a400, runtime_objects::e_pointer_update_e_pointer(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x20),
                    Region(1, 8),
                    Set32(Member(0, 0x1c), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x009f_cff0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x20),
                    Region(1, 8),
                    Region(2, 0x10),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(0, 8), Bits(1)),
                    SlotAt(Member(2, 0xc), 128, 4, &[Sample(4)]),
                    Answer(0x009f_cff0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x20),
                    Region(1, 0xa),
                    Region(2, 0x10),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(0, 8), Zero),
                    SlotAt(Member(2, 0xc), 128, 4, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_async_output_pin_get_e_pointer_paths() {
    Diff::new(
        entry!(0x009f_a4a0, runtime_objects::c_async_output_pin_get_e_pointer(Ptr, Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 4),
                Prefix(0, 0xc),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 4),
                Prefix(0, 0xc),
                SlotAt(Before(0, 0xc), 128, 0x20, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_mem_allocator_get_step_paths() {
    Diff::new(entry!(0x009f_b230, runtime_objects::c_mem_allocator_get_step(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(3)),
                Slot(3, 0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_mem_allocator_get_step_2_paths() {
    Diff::new(entry!(0x009f_b250, runtime_objects::c_mem_allocator_get_step_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(1)),
                Slot(1, 4, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_mem_allocator_get_step_3_paths() {
    Diff::new(entry!(0x009f_b270, runtime_objects::c_mem_allocator_get_step_3(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 4),
                Prefix(0, 8),
                Set32(Before(0, 8), At(1)),
                Slot(1, 8, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_argument_paths() {
    Diff::new(entry!(0x009f_b6f0, runtime_objects::update_argument(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Bits(0x800)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(0x8000_0001)]),
                    Answer(0x00fd_f100, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x1c),
                    Region(8, 0x1c),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Bits(0x1000_0000)),
                    Set32(Member(5, 0x18), Bits(0x80)),
                    Set32(Member(8, 0x18), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x1c, &[At(5), At(8)]),
                    Slot(5, 0x18, &[Bits(0x0001_0000)]),
                    Answer(0x00fd_f100, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x1c),
                    Region(8, 0x1c),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Bits(0x1000_0000)),
                    Set32(Member(5, 0x18), Zero),
                    Set32(Member(8, 0x18), Bits(0x8000_0000)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x1c, &[At(5), At(8)]),
                    Slot(8, 0x18, &[Bits(0x8000_0000)]),
                    Answer(0x00fd_f100, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_argument_2_paths() {
    Diff::new(entry!(0x009f_b7a0, runtime_objects::update_argument_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(0x8000_0001)]),
                    Answer(0x00fd_f100, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Bits(2)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x1c),
                    Region(9, 0x1c),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(5, 0x18), Bits(1)),
                    Set32(Member(9, 0x18), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(3)]),
                    SlotAt(Before(0, 0xc), 128, 0x1c, &[At(5), At(9)]),
                    Slot(5, 0x14, &[Zero]),
                    Slot(9, 0x14, &[Bits(0x8000_0000)]),
                    Answer(0x00fd_f100, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x1c),
                    Region(9, 0x1c),
                    Prefix(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(5, 0x18), Zero),
                    Set32(Member(9, 0x18), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(3)]),
                    SlotAt(Before(0, 0xc), 128, 0x1c, &[At(5), At(9)]),
                    Slot(9, 0x14, &[Bits(0x8000_0000)]),
                    Answer(0x00fd_f100, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_async_reader_update_e_pointer_paths() {
    Diff::new(
        entry!(0x009f_b960, runtime_objects::c_async_reader_update_e_pointer(Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Zero])],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 0x30),
                Region(6, 0x18),
                Region(12, 0x18),
                Region(2, 4),
                Prefix(0, 0xc),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(3)]),
                SlotAt(Before(0, 0xc), 128, 0x1c, &[At(6), At(12)]),
                Answer(0x009f_d030, &[Bits(2), Zero]),
                SlotAt(Member(12, 0xc), 129, 4, &[Sample(15)]),
                Answer(0x00fd_f100, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(0, 0x30),
                Region(2, 4),
                Prefix(0, 0xc),
                Answer(0x00fd_f05c, &[Sample(4)]),
                SlotAt(Before(0, 0xc), 128, 0x18, &[Bits(0x8000_0002)]),
                Answer(0x00fd_f100, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn c_enum_pins_construct_paths() {
    Diff::new(entry!(0x009f_c600, runtime_objects::c_enum_pins_construct(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Zero]),
                    Region(0, 0x18),
                    Region(1, 0x10),
                    Answer(0x009f_d120, &[Sample(8)]),
                    SlotAt(Member(1, 0xc), 128, 4, &[Sample(9)]),
                    Slot(1, 0x14, &[Sample(10)]),
                    Slot(1, 0x18, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(0, 0x18),
                    Region(1, 0x10),
                    Region(2, 0x14),
                    Answer(0x009f_d120, &[Sample(8)]),
                    SlotAt(Member(1, 0xc), 128, 4, &[Sample(9)]),
                    Answer(0x009f_d2d0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn c_enum_media_types_construct_paths() {
    Diff::new(
        entry!(0x009f_c780, runtime_objects::c_enum_media_types_construct(Ptr, Ptr, Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x14),
                Region(1, 0x10),
                SlotAt(Member(1, 0xc), 128, 4, &[Sample(7)]),
                Slot(1, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0x14),
                Region(1, 0x10),
                Region(2, 0x10),
                SlotAt(Member(1, 0xc), 128, 4, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn e_pointer_query_e_pointer_paths() {
    Diff::new(
        entry!(0x009f_c990, runtime_objects::e_pointer_query_e_pointer(Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2)])],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(1)),
                Set8(Member(0, 0x19), Bits(1)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x009f_c0b0, &[Bits(0x8000_0000)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(12)]),
                Answer(0x00fd_f100, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Zero),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x009f_c0b0, &[Bits(0x8000_0000)]),
                SlotAt(Before(0, 0xc), 128, 0x2c, &[Sample(12)]),
                Answer(0x00fd_f100, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x4000_0000)),
                Set8(Member(0, 0x19), Zero),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x20),
                Region(7, 0x18),
                Prefix(0, 0xc),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0x1c), At(7)),
                Set32(Member(7, 0x14), Bits(0x4000_0000)),
                Set8(Member(0, 0x19), Bits(0x80)),
                Answer(0x00fd_f05c, &[Sample(4)]),
                Answer(0x009f_c0b0, &[Zero]),
                Answer(0x00fd_f100, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn get_u32_3_paths() {
    Diff::new(entry!(0x009f_df20, runtime_objects::get_u32_3(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0x14), Zero),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Zero]),
                    Slot(1, 8, &[Zero]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Bits(2)]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Region(11, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x1c), At(11)),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Zero]),
                    Slot(1, 8, &[Bits(0x0004_0000)]),
                    Slot(11, 0x40, &[Sample(12)]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(0, 0x1c), Zero),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Zero]),
                    Slot(1, 8, &[Bits(0x0004_0000)]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0x14), Zero),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Zero]),
                    Slot(1, 8, &[Bits(0x8000_0000)]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0x14), Bits(0x4000_0000)),
                    Slot(1, 0x14, &[Sample(2)]),
                    Slot(1, 4, &[Zero]),
                    Slot(1, 8, &[Zero]),
                    Slot(1, 0x18, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn e_pointer_update_e_pointer_2_paths() {
    Diff::new(entry!(0x009f_dfe0, runtime_objects::e_pointer_update_e_pointer_2(Ptr, u32, u32, u32, u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Zero, Bits(u32::MAX), Sample(2), Bits(u32::MAX), Bits(0xffff_efff), Zero, Sample(6)])], &[Arguments(&[At(0), Bits(u32::MAX), Sample(2), Bits(u32::MAX), Bits(0xffff_efff), Bits(1), Sample(6)]), Region(0,0x1c), Region(7,4), Set32(Member(0,0x18),At(7)), Slot(7,0x10, &[Zero])], &[Arguments(&[At(0), Bits(0x00ff_ffff), Sample(2), Bits(u32::MAX), Bits(0xffff_efff), Bits(1), Sample(6)]), Region(0,0x1c), Region(7,4), Set32(Member(0,0x18),At(7)), Slot(7,0x10, &[Bits(0xff00_0001), Zero])], &[Arguments(&[At(0), Bits(0x00ff_ffff), Sample(2), Bits(0x0010_0001), Bits(0xffff_efff), Bits(1), Sample(6)]), Region(0,0x1c), Region(7,4), Set32(Member(0,0x18),At(7)), Slot(7,0x10, &[Bits(0xff00_0001), Bits(0xffef_ffff), Bits(0xffff_f000)])], &[Arguments(&[At(0), Bits(0x00ff_ffff), Sample(2), Bits(0x0010_0001), Bits(1), Bits(1), Sample(6)]), Region(0,0x1c), Region(7,4), Set32(Member(0,0x18),At(7)), Slot(7,0x10, &[Bits(0xff00_0001), Bits(0xffef_ffff), Bits(0xffff_efff)]), Answer(0x009f_ded0, &[Bits(0x8000_0000)])], &[Arguments(&[At(0), Bits(0x00ff_ffff), Sample(2), Bits(0x0010_0001), Bits(1), At(5), Sample(6)]), Region(0,0x1c), Region(7,4), Region(5,4), Set32(Member(0,0x18),At(7)), Slot(7,0x10, &[Bits(0xff00_0001), Bits(0xffef_ffff), Bits(0xffff_efff)]), Answer(0x009f_ded0, &[Zero]), Answer(0x009f_df20, &[Sample(12)])]], false).run().assert_same();
}

#[test]
fn update_frame_bytes_paths() {
    Diff::new(
        entry!(0x009f_e100, runtime_objects::update_frame_bytes(Ptr, u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2), Zero, Zero]),
                Region(0, 0x1c),
                Region(5, 4),
                Set32(Member(0, 0x18), At(5)),
                Slot(5, 0x10, &[Bits(0x8000_0000), Zero, Zero]),
                Answer(0x009f_dfe0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(u32::MAX), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x1c),
                Region(5, 4),
                Set32(Member(0, 0x18), At(5)),
                Slot(5, 0x10, &[Zero]),
                Answer(0x009f_ded0, &[Zero]),
                Answer(0x009f_df20, &[Sample(11)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(u32::MAX),
                    Sample(2),
                    Bits(u32::MAX),
                    Bits(u32::MAX),
                ]),
                Region(0, 0x1c),
                Region(5, 4),
                Set32(Member(0, 0x18), At(5)),
                Slot(5, 0x10, &[Zero]),
                Answer(0x009f_ded0, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_ftol_paths() {
    Diff::new(entry!(0x00a2_3750, runtime_objects::update_ftol(Ptr, i32, f32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x20),
                Region(3, 4),
                Set32(Member(0, 0x1c), At(3)),
                Set32(Global(0x0102_f078), Sample(4)),
                Set32(Global(0x0102_f07c), Sample(5)),
                Answer(0x00ec_62c0, &[Sample(6)]),
                Slot(3, 0x18, &[Sample(7)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_attach_points_register_streamables_paths() {
    Diff::new(
        entry!(0x00c6_5180, runtime_objects::bs_attach_points_register_streamables(Ptr, Ptr) -> u8),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1a),
                Set16(Member(0, 0x18), Zero),
                Answer(0x00a7_b290, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x00a7_b290, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1a),
                Region(4, 8),
                Region(1, 4),
                Set16(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x10), At(4)),
                Answer(0x00a7_b290, &[Bits(0x80)]),
                Slot(1, 0x20, &[Sample(6), Sample(7), Sample(9), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_add_reference_paths() {
    Diff::new(entry!(
        0x00d4_ded0,
        runtime_objects::update_add_reference(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
                Slot(1, 0x24, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn i_direct3_d_device9_set_slot_paths() {
    Diff::new(entry!(
        0x00ec_0460,
        runtime_objects::i_direct3_d_device9_set_slot(u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Slot(0, 0xe4, &[Sample(1)]),
            Slot(0, 0x10c, &[Sample(2), Sample(3), Sample(4), Sample(5)]),
            Slot(
                0,
                0x114,
                &[Sample(6), Sample(7), Sample(8), Sample(9), Sample(10)],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_movie_manager_paths() {
    Diff::new(
        entry!(0x00ec_0cd0, runtime_objects::update_movie_manager(Ptr, u32, u32, u32, u32) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3), Sample(4)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x00ec_0ac0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3), Sample(4)]),
                Region(0, 0x24),
                Region(7, 4),
                Region(5, 8),
                Set32(Member(0, 0), At(5)),
                Set32(Global(0x0126_fac4), At(7)),
                Slot(7, 0x1c, &[Sample(8)]),
                Answer(0x00ec_2aa0, &[Sample(12)]),
                Answer(0x00ec_2b20, &[Sample(14)]),
                Answer(0x00ec_2bb0, &[Sample(16)]),
                Answer(0x00eb_f8e0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3), Sample(4)]),
                Region(0, 0x20),
                Region(7, 4),
                Region(5, 8),
                Set32(Member(0, 0), At(5)),
                Set32(Global(0x0126_fac4), At(7)),
                Set32(Member(0, 8), Zero),
                Slot(7, 0x1c, &[Sample(8)]),
                Answer(0x00ec_2aa0, &[Sample(12)]),
                Answer(0x00ec_2b20, &[Sample(14)]),
                Answer(0x00ec_2bb0, &[Sample(16)]),
                Answer(0x00eb_f8e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3), Sample(4)]),
                Region(0, 0x24),
                Region(7, 4),
                Region(5, 8),
                Set32(Member(0, 0), At(5)),
                Set32(Global(0x0126_fac4), At(7)),
                Set32(Member(0, 8), Bits(1)),
                Slot(7, 0x1c, &[Sample(8)]),
                Answer(0x00ec_2aa0, &[Sample(12)]),
                Answer(0x00ec_2b20, &[Sample(14)]),
                Answer(0x00ec_2bb0, &[Sample(16)]),
                Answer(0x00eb_f8e0, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn c_media_sample_update_memcpy_paths() {
    Diff::new(
        entry!(0x009f_a960, runtime_objects::c_media_sample_update_memcpy(Ptr, u32, Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(4), Bits(1)]),
                Region(0, 0x44),
                Set32(Member(0, 4), Bits(8)),
                Answer(0x00ec_44d0, &[Sample(14)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(4), Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0004), Bits(0x8000_0000)]),
                Region(0, 0x44),
                Set32(Member(0, 4), Bits(8)),
                Answer(0x00ec_44d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0004), Bits(0x8000_0000)]),
                Region(0, 0x44),
                Set32(Member(0, 4), Zero),
                Answer(0x00ec_44d0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_critical_section_construct_paths() {
    Diff::new(entry!(0x009f_cb90, runtime_objects::initialize_critical_section_construct(Ptr, Ptr, Ptr, Ptr, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Zero, Bits(1), Sample(5)]), Region(0,0x60), Answer(0x009f_cee0, &[Sample(6)]), Answer(0x00fd_f054, &[Sample(7)]), Answer(0x00fd_f0b4, &[Bits(1)])], &[Arguments(&[At(0), Sample(1), Sample(2), Zero, Zero, Sample(5)]), Region(0,0x60), Answer(0x009f_cee0, &[Sample(6)]), Answer(0x00fd_f054, &[Sample(7)])], &[Arguments(&[At(0), Sample(1), Sample(2), At(3), Bits(0x8000_0000), Sample(5)]), Region(0,0x60), Region(3,4), Answer(0x009f_cee0, &[Sample(6)]), Answer(0x00fd_f054, &[Sample(7)]), Answer(0x00fd_f0b4, &[Zero])]], false).run().assert_same();
}

#[test]
fn query_argument_paths() {
    Diff::new(entry!(0x009f_d530, runtime_objects::query_argument(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x9c),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x009f_9980, &[Bits(1), Zero, Zero]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x9c),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x009f_9980, &[Zero]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x9c),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x009f_9980, &[Bits(1), Bits(1)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn set_event_update_set_event_paths() {
    Diff::new(entry!(
        0x009f_e420,
        runtime_objects::set_event_update_set_event(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Answer(0x00fd_f05c, &[Sample(1)]),
                Answer(0x009f_e2f0, &[Zero]),
                Answer(0x00fd_f100, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x74),
                Set32(Member(0, 0x70), Bits(0x2000_0000)),
                Answer(
                    0x00fd_f05c,
                    &[Sample(1), Sample(6), Sample(12), Sample(16), Sample(20)],
                ),
                Answer(0x009f_e2f0, &[Bits(8), Bits(8), Zero]),
                Answer(
                    0x00fd_f100,
                    &[Sample(4), Sample(11), Sample(14), Sample(19), Sample(22)],
                ),
                Answer(0x009f_df20, &[Sample(5), Sample(15)]),
                Answer(0x009f_e3f0, &[Sample(7), Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Set32(Member(0, 0x70), Zero),
                Set32(Member(0, 0x74), Zero),
                Answer(
                    0x00fd_f05c,
                    &[Sample(1), Sample(6), Sample(12), Sample(16), Sample(20)],
                ),
                Answer(0x009f_e2f0, &[Bits(8), Bits(8), Zero]),
                Answer(
                    0x00fd_f100,
                    &[Sample(4), Sample(11), Sample(14), Sample(19), Sample(22)],
                ),
                Answer(0x009f_df20, &[Sample(5), Sample(15)]),
                Answer(0x009f_e3f0, &[Sample(7), Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7c),
                Set32(Member(0, 0x70), Zero),
                Set32(Member(0, 0x74), Bits(0x0080_0000)),
                Answer(
                    0x00fd_f05c,
                    &[Sample(1), Sample(6), Sample(12), Sample(16), Sample(20)],
                ),
                Answer(0x009f_e2f0, &[Bits(8), Bits(8), Zero]),
                Answer(
                    0x00fd_f100,
                    &[Sample(4), Sample(11), Sample(14), Sample(19), Sample(22)],
                ),
                Answer(0x009f_df20, &[Sample(5), Sample(15)]),
                Answer(0x009f_e3f0, &[Sample(7), Sample(17)]),
                Answer(0x00fd_f0d0, &[Sample(10), Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_ftol2_paths() {
    Diff::new(entry!(0x00a2_57c0, runtime_objects::invoke_ftol2(u32, f32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Set8(Global(0x011f_35c8), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x1b89),
                    Set8(Global(0x011f_35c8), Bits(0x80)),
                    Set8(Member(0, 0x1b88), Bits(1)),
                    Set32(Global(0x0101_7b70), Sample(4)),
                    Set32(Global(0x0101_7b74), Sample(5)),
                    Answer(0x00ec_62c0, &[Sample(6)]),
                    Answer(0x00a2_69f0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x1b89),
                    Set8(Global(0x011f_35c8), Bits(0x80)),
                    Set8(Member(0, 0x1b88), Zero),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_offset_paths() {
    Diff::new(entry!(0x00a2_6b00, runtime_objects::query_offset(u32, u32) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00a3_d520])
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x00a3_d520, &[Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Answer(0x00a3_d520, &[Bits(0x80)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn release_paths() {
    Diff::new(entry!(0x00a3_0750, runtime_objects::release(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Global(0x0109_b220), Bits(1)),
                    Set32(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                    Answer(
                        0x00fd_f1c4,
                        &[Sample(3), Sample(5), Sample(7), Sample(9), Sample(11)],
                    ),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Global(0x0109_b220), Bits(2)),
                    Set32(Member(0, 0xc), Bits(2)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00fd_f1c4, &[Sample(3), Sample(7), Sample(9), Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_transform_interpolator_construct_paths() {
    Diff::new(
        entry!(0x00a3_fa30, runtime_objects::ni_transform_interpolator_construct(Ptr, Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x45),
                Set32(Global(0x011a_8400), Sample(4)),
                Set32(Global(0x011a_8404), Sample(6)),
                Set32(Global(0x011a_8408), Sample(8)),
                Set32(Global(0x011f_3704), Sample(10)),
                Set32(Global(0x011f_3708), Sample(12)),
                Set32(Global(0x011f_370c), Sample(14)),
                Set32(Global(0x011f_3710), Sample(16)),
                Set32(Global(0x0109_6b8c), Sample(18)),
                Set32(Global(0x0101_5f5c), Sample(22)),
                Answer(0x00a3_ca10, &[Sample(2)]),
                Answer(0x00fd_f1c0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x45),
                Set32(Global(0x011a_8400), Sample(4)),
                Set32(Global(0x011a_8404), Sample(6)),
                Set32(Global(0x011a_8408), Sample(8)),
                Set32(Global(0x011f_3704), Sample(10)),
                Set32(Global(0x011f_3708), Sample(12)),
                Set32(Global(0x011f_370c), Sample(14)),
                Set32(Global(0x011f_3710), Sample(16)),
                Set32(Global(0x0109_6b8c), Sample(18)),
                Set32(Global(0x0101_5f5c), Sample(22)),
                Answer(0x00a3_ca10, &[Sample(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_enter_critical_section_paths() {
    Diff::new(entry!(
        0x00a5_b5a0,
        runtime_objects::update_enter_critical_section(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 0x1e),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set16(Member(0, 0x1c), Bits(1)),
                Set32(Global(0x011f_42c8), Sample(8)),
                Set32(Global(0x011f_42c4), Sample(10)),
                Answer(0x00a5_b270, &[Bits(1)]),
                Answer(0x00fd_f05c, &[Sample(6)]),
                Answer(0x00a5_b4b0, &[Sample(9)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 0x1e),
                Set32(ThreadLocal(0x2b4), Sample(3)),
                Set16(Member(0, 0x1c), Zero),
                Set32(Global(0x011f_42c4), Sample(10)),
                Answer(0x00a5_b270, &[Bits(1)]),
                Answer(0x00fd_f05c, &[Sample(6)]),
                Answer(0x00a5_b4b0, &[Sample(9)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn release_global_objects_paths() {
    Diff::new(entry!(
        0x00a6_2090,
        runtime_objects::release_global_objects()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011f_4468), Bits(1)),
                Set32(Global(0x011f_4464), Zero),
                Answer(0x00a6_2030, &[Sample(0)]),
                Answer(0x00a6_15c0, &[Sample(2)]),
                Answer(0x00aa_4060, &[Sample(3)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_4468), Zero),
                Set32(Global(0x011f_4464), Zero),
                Answer(0x00a6_2030, &[Sample(0)]),
            ],
            &[
                Arguments(&[]),
                Region(4, 4),
                Prefix(4, 4),
                Set32(Global(0x011f_4468), Zero),
                Set32(Global(0x011f_4464), At(4)),
                Set32(Before(4, 4), Bits(0x8000_0002)),
                Answer(0x00a6_2030, &[Sample(0)]),
                Answer(0x00aa_4060, &[Sample(8)]),
            ],
            &[
                Arguments(&[]),
                Region(4, 4),
                Prefix(4, 4),
                Set32(Global(0x011f_4468), Zero),
                Set32(Global(0x011f_4464), At(4)),
                Set32(Before(4, 4), Bits(2)),
                Answer(0x00a6_2030, &[Sample(0)]),
                Answer(0x00a6_1ec0, &[Sample(6), Sample(7)]),
                Answer(0x00aa_4060, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_high_paths() {
    Diff::new(entry!(
        0x00aa_1d60,
        runtime_objects::initialize_high(u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[At(0), Bits(2)]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn abstract_heap_update_enter_critical_section_paths() {
    Diff::new(entry!(
        0x00aa_98f0,
        runtime_objects::abstract_heap_update_enter_critical_section(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x30),
                Prefix(1, 4),
                Answer(0x00fd_f05c, &[Sample(2)]),
                Answer(0x00aa_9d30, &[Sample(5)]),
                Answer(0x00aa_9bd0, &[Sample(6)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn remove_pos_update_remove_head_paths() {
    Diff::new(entry!(0x00ae_8090, runtime_objects::remove_pos_update_remove_head(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x3432_0000)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x00ae_7f90, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 8),
                    Set32(Member(1, 0), Bits(0x3432_0000)),
                    Set32(Member(0, 0), Bits(0x1432_0000)),
                    Set32(Member(0, 4), Bits(0x3432_0000)),
                    Answer(0x00ae_8010, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(8, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x1432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3432_0200)),
                    Set32(Member(2, 4), At(8)),
                    Answer(0x0045_cee0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x1432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3432_0200)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0045_cee0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(4, 8),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x1432_0000)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(0, 4), Bits(0x3432_0200)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x0045_cee0, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn set_file_pointer_ex_update_set_file_pointer_ex_paths() {
    Diff::new(entry!(0x00af_eef0, runtime_objects::set_file_pointer_ex_update_set_file_pointer_ex(Ptr, u32, u32, u32, Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Zero]), Region(0,0xd), Set8(Member(0,0xc),Bits(1))], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), At(4)]), Region(0,0x14), Region(4,8), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Bits(1)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x3434_0000)]), Region(0,0x14), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Zero]), Answer(0x00fd_f094, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x3434_0000)]), Region(0,0x14), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Zero]), Answer(0x00fd_f094, &[Bits(2)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x3434_0000)]), Region(0,0x14), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Zero]), Answer(0x00fd_f094, &[Bits(3)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x3434_0000)]), Region(0,0x14), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Zero]), Answer(0x00fd_f094, &[Bits(0x13)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x3434_0000)]), Region(0,0x14), Set8(Member(0,0xc),Zero), Answer(0x00fd_f140, &[Zero]), Answer(0x00fd_f094, &[Bits(1)])]], false).run().assert_same();
}

#[test]
fn update_argument_3_paths() {
    Diff::new(entry!(
        0x00b4_ac50,
        runtime_objects::update_argument_3(u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x16b8),
                Region(6, 0x12),
                Set32(Member(0, 0x16b4), Bits(0xe)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 0x14), Bits(0x10)),
                Answer(0x00b4_dca0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x16b8),
                Set32(Member(0, 0x16b4), Bits(0x8000_000e)),
                Answer(0x00b4_dca0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_in_order_paths() {
    Diff::new(entry!(0x00b4_ad90, runtime_objects::update_in_order(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Region(3, 0x12),
                    Set32(Member(0, 0x16b4), Bits(0x11)),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(0, 0x14), Bits(0x10)),
                    Set32(Member(0, 0x16ac), Bits(0x4000_0000)),
                    Answer(0x00b4_daf0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Set32(Member(0, 0x16b4), Bits(0x8000_8400)),
                    Set32(Member(0, 0x16ac), Bits(0x9000_8403)),
                    Answer(0x00b4_daf0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Region(3, 0x22),
                    Set32(Member(0, 0x16b4), Bits(8)),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(0, 0x14), Bits(0x20)),
                    Set32(Member(0, 0x16ac), Bits(0x1000_0001)),
                    Answer(0x00b4_daf0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Set32(Member(0, 0x16b4), Bits(0x8be7_2008)),
                    Set32(Member(0, 0x16ac), Bits(0x3028_6c63)),
                    Answer(0x00b4_daf0, &[Sample(9), Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Region(3, 0x32),
                    Set32(Member(0, 0x16b4), Bits(6)),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(0, 0x14), Bits(0x30)),
                    Set32(Member(0, 0x16ac), Bits(0xa441_4c61)),
                    Answer(0x00b4_daf0, &[Sample(9), Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x16b8),
                    Region(3, 0x42),
                    Set32(Member(0, 0x16b4), Bits(3)),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(0, 0x14), Bits(0x40)),
                    Set32(Member(0, 0x16ac), Bits(0xa441_4c5e)),
                    Answer(0x00b4_daf0, &[Sample(9), Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn reset_effect_parameters_paths() {
    Diff::new(entry!(
        0x00c0_50b0,
        runtime_objects::reset_effect_parameters(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(0xf)]), Region(0, 0x88)],
            &[Arguments(&[At(0), Sample(1), Bits(0xe)]), Region(0, 0x88)],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_u32_4_paths() {
    Diff::new(entry!(0x00c3_3090, runtime_objects::get_u32_4(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[At(0)]), Region(0, 4), Set8(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x73)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x61)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x62)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x63)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x66)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x68)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x69)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x72)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set8(Member(0, 0), Bits(0x75)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_attach_points_copy_members_paths() {
    Diff::new(entry!(
        0x00c6_4fd0,
        runtime_objects::bs_attach_points_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1a),
                Set16(Member(0, 0x18), Zero),
                Answer(0x00a7_b330, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1a),
                Region(5, 8),
                Set16(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x10), At(5)),
                Answer(0x00a7_b330, &[Sample(3)]),
                Answer(0x00c6_5490, &[Sample(7), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_attach_points_get_viewer_strings_paths() {
    Diff::new(entry!(
        0x00c6_5350,
        runtime_objects::bs_attach_points_get_viewer_strings(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a),
                Set32(Global(0x0120_43f0), Sample(3)),
                Set16(Member(0, 0x18), Zero),
                Answer(0x00a7_b580, &[Sample(2)]),
                Answer(0x00a7_d330, &[Sample(4)]),
                Answer(0x0096_a610, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1a),
                Region(7, 8),
                Region(8, 8),
                Region(13, 8),
                Set32(Global(0x0120_43f0), Sample(3)),
                Set16(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0x10), At(7)),
                Set32(Member(7, 0), At(8)),
                Set32(Member(7, 4), At(13)),
                Answer(0x00a7_b580, &[Sample(2)]),
                Answer(0x00a7_d330, &[Sample(4)]),
                Answer(0x0096_a610, &[Sample(5), Sample(12), Sample(17)]),
                Answer(0x0040_6d00, &[Sample(11), Sample(16)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_d330])
    .run()
    .assert_same();
}

#[test]
fn greater_float_paths() {
    Diff::new(entry!(0x00c9_8210, runtime_objects::greater_float(f32, f32) -> f32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x0400_0001), Bits(0xc004_0000)])],
                &[Arguments(&[Bits(0x2800_0003), Bits(0x2900_0002)])],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn update_compute_planes_paths() {
    Diff::new(entry!(0x00cd_7f50, runtime_objects::update_compute_planes(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Global(0x010c_72bc), Sample(2)),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x00d5_a510, &[Sample(4)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00cc_e290, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Global(0x010c_72bc), Sample(2)),
                    Set32(Member(0, 4), Zero),
                    Answer(0x00cc_e290, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(ThreadLocal(0x2b4), Sample(1)),
                    Set32(Global(0x010c_72bc), Sample(2)),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x00d5_a510, &[Sample(4)]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cd_7e80, &[Sample(6)]),
                    Answer(0x00cc_e290, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn fiopen_paths() {
    Diff::new(entry!(0x00ec_33da, runtime_objects::fiopen(Ptr, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x00ec_f315, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2)]),
                    Answer(0x00ec_f315, &[Zero]),
                    Answer(0x00ec_3322, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn unwind_vector_construction_paths() {
    Diff::new(entry!(
        0x00ec_787c,
        runtime_objects::unwind_vector_construction(u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Prefix(0, 0x20),
                Set32(Before(0, 0x20), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Prefix(0, 0x20),
                Set32(Before(0, 0x20), Zero),
                Answer(0x00ec_5f70, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
