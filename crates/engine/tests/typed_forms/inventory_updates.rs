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
            Region(..) => {}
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

use engine_typed::forms::{inventory_updates, FORMS};

#[test]
fn get_offset_paths() {
    Diff::new(entry!(0x0040_e920, inventory_updates::get_offset(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(1, 4), Zero),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_offset_2_paths() {
    Diff::new(entry!(0x0040_e9c0, inventory_updates::get_offset_2(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x0101_2070), Sample(3)),
                    Set32(Global(0x0101_2074), Sample(4)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_update_float_larger_paths() {
    Diff::new(entry!(
        0x0040_eb90,
        inventory_updates::container_item_extra_update_float_larger(Ptr, f32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x4102_b05b)]),
                Region(0, 0xc),
                Answer(0x0040_4010, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf81_0000)]),
                Region(0, 0xc),
                Answer(0x0040_4010, &[Sample(2)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_clear_paths() {
    Diff::new(entry!(0x0046_23f0, inventory_updates::tesdatahandler_clear(Ptr, u8) -> u8))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Set32(ThreadLocal(0x294), Sample(3)),
                    Answer(0x0046_2480, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Set32(ThreadLocal(0x294), Sample(3)),
                    Answer(0x0046_2480, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesfile_update_list_remove_head_paths() {
    Diff::new(entry!(
        0x0047_0bc0,
        inventory_updates::tesfile_update_list_remove_head(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(15, 4),
                Region(0, 0x400),
                Set32(Member(1, 0), Zero),
                Set32(Member(15, 0), Zero),
                Answer(0x0046_4df0, &[At(1)]),
                Answer(0x0047_0b90, &[At(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(8, 4),
                Region(15, 4),
                Region(0, 0x400),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Set32(Member(8, 0), Zero),
                Set32(Member(15, 0), Zero),
                Answer(0x0046_4df0, &[At(1), At(3), Sample(6), At(8)]),
                Answer(0x0040_1030, &[Sample(5)]),
                Answer(0x0063_f7b0, &[Sample(7)]),
                Answer(0x0047_0b90, &[At(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(8, 4),
                Region(15, 4),
                Region(17, 4),
                Region(22, 4),
                Region(0, 0x400),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Set32(Member(8, 0), Zero),
                Set32(Member(15, 0), Bits(0x2000_0000)),
                Set32(Member(22, 0), Zero),
                Answer(0x0046_4df0, &[At(1), At(3), Sample(6), At(8)]),
                Answer(0x0040_1030, &[Sample(5), Sample(19)]),
                Answer(0x0063_f7b0, &[Sample(7), Sample(21)]),
                Answer(0x0047_0b90, &[At(15), At(17), Sample(20), At(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesfile_get_p_thread_safe_parent_paths() {
    Diff::new(entry!(0x0047_3c70, inventory_updates::tesfile_get_p_thread_safe_parent(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Set32(Member(2, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesfile_set_p_thread_safe_parent_paths() {
    Diff::new(entry!(
        0x0047_3cb0,
        inventory_updates::tesfile_set_p_thread_safe_parent(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 8),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(2, 8),
                Region(0, 8),
                Set32(Member(1, 4), At(2)),
                Set32(Member(2, 4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_destructible_object_form_get_model_swap_index_paths() {
    Diff::new(entry!(0x0047_5920, inventory_updates::bgs_destructible_object_form_get_model_swap_index(Ptr, u32) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0047_5400, &[Zero])], &[Arguments(&[Sample(0), Bits(1)]), Region(2,8), Set32(Member(2,4),Zero), Answer(0x0047_5400, &[At(2)])], &[Arguments(&[Sample(0), Bits(1)]), Region(2,8), Region(3,5), Set32(Member(2,4),At(3)), Set8(Member(3,4),Zero), Answer(0x0047_5400, &[At(2)])], &[Arguments(&[Sample(0), Zero]), Region(2,8), Region(3,0xc), Region(5,8), Region(6,0x18), Region(8,0x18), Set32(Member(2,4),At(3)), Set8(Member(3,4),Bits(0x20)), Set32(Member(3,8),At(5)), Set32(Member(5,0),At(6)), Set32(Member(6,0x14),Bits(0x0004_0000)), Set32(Member(5,4),At(8)), Set32(Member(8,0x14),Zero), Answer(0x0047_5400, &[At(2)])]], false).run().assert_same();
}

#[test]
fn bgs_explosion_get_radius_bs_units_paths() {
    Diff::new(
        entry!(0x0047_7900, inventory_updates::bgs_explosion_get_radius_bs_units(Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x80),
                Answer(0x0047_7950, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x80),
                Region(3, 4),
                Answer(0x0047_7950, &[Zero]),
                Answer(0x0040_3e20, &[At(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_open_close_form_get_as_open_close_form_paths() {
    Diff::new(entry!(0x0047_a3a0, inventory_updates::bgs_open_close_form_get_as_open_close_form(u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0047_a490, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0047_a490, &[Bits(1)]),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0047_a490, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x15)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0047_a490, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x1b)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_form_type_paths() {
    Diff::new(entry!(0x0047_bac0, inventory_updates::query_form_type(u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Bits(0x18)])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Bits(0x28)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_reaction_form_free_reaction_list_paths() {
    Diff::new(entry!(
        0x0048_bb10,
        inventory_updates::tes_reaction_form_free_reaction_list(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Region(1, 4),
            Region(3, 4),
            Region(8, 4),
            Set32(Member(1, 0), Bits(1)),
            Set32(Member(8, 0), Zero),
            Answer(0x0071_7e50, &[At(1), At(3), Sample(6), At(8)]),
            Answer(0x0040_1030, &[Sample(5)]),
            Answer(0x0063_f7b0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_spell_list_add_spell_ov2_paths() {
    Diff::new(
        entry!(0x0048_d210, inventory_updates::tes_spell_list_add_spell_ov2(Ptr, u32) -> bool),
    )
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(1)]),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Answer(0x0041_81e0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Bits(1)]),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Answer(0x0041_81e0, &[Bits(1)]),
                Answer(0x0048_d150, &[Sample(4), Sample(6)]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Answer(0x0041_81e0, &[Zero]),
                Answer(0x0048_d150, &[Sample(4)]),
                Answer(0x005f_65d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_spell_list_load_game_ov2_paths() {
    Diff::new(entry!(
        0x0048_e140,
        inventory_updates::tes_spell_list_load_game_ov2(Ptr, u32)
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
                Answer(0x0047_0470, &[Sample(4), Sample(5)]),
                Answer(0x0086_4a60, &[Zero, Bits(2)]),
                Answer(0x0086_48a0, &[Sample(16), Sample(20)]),
                Answer(0x0048_39c0, &[Sample(17), Sample(21)]),
                Answer(0x00ec_43fb, &[Bits(1), Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(19), Sample(23)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0042_8110, &[Sample(2)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Answer(0x0047_0470, &[Sample(4), Sample(5)]),
                Answer(0x0086_4a60, &[Zero, Bits(2)]),
                Answer(0x0086_48a0, &[Sample(16), Sample(20)]),
                Answer(0x0048_39c0, &[Sample(17), Sample(21)]),
                Answer(0x00ec_43fb, &[Zero, Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_texture_get_as_normal_file_paths() {
    Diff::new(
        entry!(0x0048_e5b0, inventory_updates::tes_texture_get_as_normal_file(Ptr, u32) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(3, 4),
                Region(0, 4),
                Answer(0x0040_6d30, &[Sample(2)]),
                Answer(0x0040_ab30, &[At(3)]),
                Answer(0x0040_6d00, &[Sample(5)]),
                Answer(0x0040_37f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)]),
                Answer(0x0040_6d30, &[Sample(2)]),
                Answer(0x0040_ab30, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_weight_form_copy_component_paths() {
    Diff::new(entry!(
        0x0048_eb10,
        inventory_updates::tes_weight_form_copy_component(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(3)]),
                Answer(0x004f_5d90, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_weight_form_compare_component_paths() {
    Diff::new(
        entry!(0x0048_eb60, inventory_updates::tes_weight_form_compare_component(Ptr, u32) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(3), Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_offset_paths() {
    Diff::new(entry!(
        0x0049_fa20,
        inventory_updates::initialize_offset(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 0xc),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 0xc),
                Region(3, 8),
                Set32(Member(0, 0), At(3)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn clamp_angle_paths() {
    Diff::new(entry!(0x004b_1480, inventory_updates::clamp_angle(f32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0x8040_0000)]),
                    Set32(Global(0x0101_ff48), Zero),
                    Set32(Global(0x0101_ff4c), Zero),
                    Set32(Global(0x0101_ff50), Sample(3)),
                    Answer(0x004b_1500, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0x7f80_0002)]),
                    Set32(Global(0x0101_ff48), Zero),
                    Set32(Global(0x0101_ff4c), Zero),
                    Set32(Global(0x0101_ff50), Sample(3)),
                    Answer(0x004b_1500, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Bits(0x7fb1_53fb)]),
                    Set32(Global(0x0101_ff48), Zero),
                    Set32(Global(0x0101_ff4c), Bits(0x5fb2_0770)),
                    Set32(Global(0x0101_ff50), Sample(3)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn globalfunc_test_pick_set_root_paths() {
    Diff::new(entry!(0x004b_2780, inventory_updates::globalfunc_test_pick_set_root(Ptr, Ptr, Ptr, f32, Ptr, bool) -> bool)).with_paths(&[&[Arguments(&[Zero, Sample(1), Sample(2), Sample(3), Sample(4), Zero])], &[Arguments(&[Bits(1), Sample(1), Sample(2), Sample(3), Zero, Zero])], &[Arguments(&[Bits(1), Sample(1), Sample(2), Zero, Bits(1), Zero])], &[Arguments(&[Bits(0x2000), Sample(1), Sample(2), Bits(0xc000_0000), Bits(0x400), Zero]), Answer(0x004b_2800, &[Sample(8)])], &[Arguments(&[Bits(1), Sample(1), Sample(2), Bits(0xff80_0002), Bits(1), Bits(1)]), Answer(0x0070_5fc0, &[Sample(6)]), Answer(0x00e9_8e20, &[Sample(7)]), Answer(0x004b_2800, &[Sample(8)])]], true).run().assert_same();
}

#[test]
fn globalfunc_test_bound_radius_paths() {
    Diff::new(entry!(0x004b_2960, inventory_updates::globalfunc_test_bound_radius(Ptr) -> bool))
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
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0084_d030, &[Sample(2)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_a_sin_paths() {
    Diff::new(entry!(0x004b_54c0, inventory_updates::ni_a_sin(f32) -> f64))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0x8000_0000)]),
                    Set32(Global(0x0101_a6b0), Zero),
                    Set32(Global(0x0101_a6b4), Bits(0x1018_0000)),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Zero),
                    Set32(Global(0x011c_627c), Sample(5)),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x0101_a6b0), Zero),
                    Set32(Global(0x0101_a6b4), Bits(0xe008_0000)),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Zero),
                    Set32(Global(0x011c_627c), Sample(5)),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x0101_a6b0), Zero),
                    Set32(Global(0x0101_a6b4), Bits(0x8018_0000)),
                    Set32(Global(0x0101_2070), Zero),
                    Set32(Global(0x0101_2074), Bits(0x0010_0100)),
                    Set32(Global(0x011c_627c), Sample(5)),
                    Answer(0x004b_5510, &[Sample(6)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_weap_get_form_health_paths() {
    Diff::new(
        entry!(0x004b_cf00, inventory_updates::tes_object_weap_get_form_health(Ptr, u8) -> i32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x9c),
                Answer(0x004b_cf60, &[Sample(2)]),
                Answer(0x00ec_62c0, &[Sample(4)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x9c)],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_weap_get_mod_effect_value_paths() {
    Diff::new(
        entry!(0x004b_cf60, inventory_updates::tes_object_weap_get_mod_effect_value(Ptr, u32, u8) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x194),
                Set32(Member(0, 0x180), Bits(8)),
                Set32(Member(0, 0x184), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000), Bits(1)]),
                Region(0, 0x1b8),
                Set32(Member(0, 0x180), Zero),
                Set32(Member(0, 0x184), Zero),
                Set32(Member(0, 0x188), Bits(0x2000_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(2)]),
                Region(0, 0x188),
                Set32(Member(0, 0x180), Zero),
                Set32(Member(0, 0x184), Bits(1)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn item_change_get_item_value_paths() {
    Diff::new(entry!(0x004b_d400, inventory_updates::item_change_get_item_value(Ptr) -> f32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(11, 0x84),
                    Set32(Global(0x0101_e2bc), Sample(13)),
                    Answer(0x004b_cdb0, &[Sample(1)]),
                    Answer(0x0048_e8a0, &[Sample(3)]),
                    Answer(0x0064_7c00, &[Sample(4)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x004b_d820, &[Bits(4)]),
                    Answer(0x004b_d570, &[At(11)]),
                    Answer(0x004b_d510, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Global(0x0101_e2bc), Sample(13)),
                    Answer(0x004b_cdb0, &[Sample(1)]),
                    Answer(0x0048_e8a0, &[Sample(3)]),
                    Answer(0x0064_7c00, &[Sample(4)]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x004b_d510, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Global(0x0101_e2bc), Sample(13)),
                    Answer(0x004b_cdb0, &[Sample(1)]),
                    Answer(0x0048_e8a0, &[Sample(3)]),
                    Answer(0x0064_7c00, &[Sample(4)]),
                    Answer(0x00ec_43fb, &[Bits(4)]),
                    Answer(0x004b_d820, &[Zero]),
                    Answer(0x004b_d510, &[Sample(14)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn item_change_get_modified_attack_damage_paths() {
    Diff::new(entry!(0x004b_df00, inventory_updates::item_change_get_modified_attack_damage(Ptr, Ptr, f32, u8) -> f32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xc), Answer(0x0040_1170, &[Bits(0x28)]), Answer(0x004b_cdb0, &[Sample(6)]), Answer(0x0048_73d0, &[Sample(7)]), Answer(0x0064_4ce0, &[Sample(8)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xc), Answer(0x0040_1170, &[Zero, Sample(9)])]], true).run().assert_same();
}

#[test]
fn inventorychanges_query_paths() {
    Diff::new(entry!(0x004b_e1a0, inventory_updates::inventorychanges_query(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0040_1170, &[Bits(0x18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0040_1170, &[Bits(0x28)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0040_1170, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_weap_get_form_weight_paths() {
    Diff::new(
        entry!(0x004b_e380, inventory_updates::tes_object_weap_get_form_weight(Ptr, u8) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x006b_9130, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x006b_9130, &[Sample(2)]),
                Answer(0x004b_cf60, &[Sample(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn inventorychanges_set_animation_minimum_double_paths() {
    Diff::new(entry!(
        0x004c_0c90,
        inventory_updates::inventorychanges_set_animation_minimum_double(Ptr, f32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xbf80_901c)]),
                Region(0, 0x114),
                Set32(Global(0x0101_ffa0), Bits(1)),
                Set32(Global(0x0101_ffa4), Bits(0x80f0_0001)),
                Set32(Global(0x0101_e2bc), Sample(4)),
            ],
            &[
                Arguments(&[At(0), Bits(0x3f80_0082)]),
                Region(0, 0x114),
                Set32(Global(0x0101_ffa0), Bits(0x4000_0001)),
                Set32(Global(0x0101_ffa4), Bits(0xeff0_2164)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_list_next_paths() {
    Diff::new(entry!(0x004d_7d70, inventory_updates::update_list_next(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0xa000_0000)]),
                    Region(0, 0xd4),
                    Set32(Member(0, 0xd0), Bits(0x8000_0001)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2000_0000)]),
                    Region(0, 0xd4),
                    Set32(Member(0, 0xd0), Bits(0x8000_0001)),
                    Set32(Member(0, 0xc8), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xd4),
                    Region(4, 4),
                    Region(6, 4),
                    Set32(Member(0, 0xd0), Bits(0x8000_0001)),
                    Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                    Answer(0x0057_cbe0, &[At(4), At(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn query_paths() {
    Diff::new(entry!(0x004f_e1d0, inventory_updates::query(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x8004_0001)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0004_0001)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0004_0000)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0001_0000)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0002_0000)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0008_0000)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004f_d4f0, &[Bits(0x0010_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgstalkingactivator_invoke_start_form_paths() {
    Diff::new(entry!(
        0x004f_ec10,
        inventory_updates::bgstalkingactivator_invoke_start_form(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x98),
            Region(6, 0x10),
            Set32(Member(0, 0x74), At(6)),
            Set32(Member(0, 0x94), Zero),
            Set32(Member(0, 0x7c), Zero),
            Answer(0x0048_55a0, &[Sample(1)]),
            Answer(0x0048_7010, &[Sample(2)]),
            Answer(0x0048_a520, &[Sample(3)]),
            Answer(0x0048_cca0, &[Sample(4)]),
            Answer(0x0047_7f20, &[Sample(5)]),
            Answer(0x0048_5910, &[Sample(8)]),
            Answer(0x0048_5680, &[Sample(15)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_step_paths() {
    Diff::new(entry!(0x0050_5b80, inventory_updates::query_step(Ptr, u32) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x5c)]),
                    Answer(0x0073_cb80, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x5d)]),
                    Answer(0x0050_5c00, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x5e)]),
                    Answer(0x0050_5c20, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x5f)]),
                    Answer(0x006a_9560, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x60)]),
                    Answer(0x009e_8670, &[Sample(6)]),
                ],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_furniture_copy_paths() {
    Diff::new(entry!(
        0x0050_92f0,
        inventory_updates::tes_furniture_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x94),
                Region(0, 0x94),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_9350, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_light_copy_from_form_paths() {
    Diff::new(entry!(
        0x0050_d060,
        inventory_updates::tes_light_copy_from_form(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(4, 0x18),
                Region(0, 0xb4),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_d100, &[At(4)]),
                Answer(0x006d_2c40, &[Sample(17)]),
                Answer(0x006e_5ee0, &[Sample(18)]),
                Answer(0x0040_36b0, &[Sample(19)]),
                Answer(0x0050_c9e0, &[Sample(20)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_light_compare_with_form_paths() {
    Diff::new(
        entry!(0x0050_d120, inventory_updates::tes_light_compare_with_form(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_5270, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Zero),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0040_36b0, &[Zero]),
                Answer(0x0050_d100, &[Sample(6)]),
                Answer(0x00ec_4835, &[Zero]),
                Answer(0x006d_2c40, &[Sample(8), Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Bits(1)),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0040_36b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Zero),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_5270, &[Zero]),
                Answer(0x0040_36b0, &[Zero]),
                Answer(0x0050_d100, &[Sample(6)]),
                Answer(0x00ec_4835, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_test_form_type_paths() {
    Diff::new(entry!(0x0051_9570, inventory_updates::tes_object_cell_test_form_type(u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x39)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0042_5fd0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x39)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Bits(0x41)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjecttree_get_bnam_lower_paths() {
    Diff::new(entry!(0x0051_d250, inventory_updates::tesobjecttree_get_bnam_lower(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x94),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3f15_04c0)),
                    Set32(Member(0, 0x8c), Bits(0x3f96_137a)),
                    Set32(Global(0x0101_79e0), Zero),
                    Set32(Global(0x0101_79e4), Zero),
                    Set32(Member(0, 0x90), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x94),
                    Set32(Global(0x0101_2060), Bits(0x4800_0000)),
                    Set32(Global(0x0101_2064), Bits(0x4010_e880)),
                    Set32(Member(0, 0x8c), Bits(0x0043_2201)),
                    Set32(Member(0, 0x90), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x90),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0xf010_2000)),
                    Set32(Member(0, 0x8c), Bits(0x8043_2e01)),
                    Set32(Global(0x0101_79e0), Zero),
                    Set32(Global(0x0101_79e4), Bits(0x0010_0100)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x94),
                    Set32(Global(0x0101_2060), Bits(1)),
                    Set32(Global(0x0101_2064), Bits(0xf710_2000)),
                    Set32(Member(0, 0x8c), Bits(0x0043_2e01)),
                    Set32(Global(0x0101_79e0), Bits(0x800)),
                    Set32(Global(0x0101_79e4), Bits(0x8100_c200)),
                    Set32(Member(0, 0x90), Bits(0xdf80_0000)),
                    Set32(Global(0x0102_c188), Sample(7)),
                    Set32(Global(0x0102_c18c), Sample(8)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectweap_query_setting_get_word_pointer_paths() {
    Diff::new(entry!(0x0052_5620, inventory_updates::tesobjectweap_query_setting_get_word_pointer(Ptr, bool, bool) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[At(0), Bits(1), Bits(1)]), Region(0,0x368), Region(4,4), Set32(Member(0,0x364),Bits(3)), Answer(0x0043_d4d0, &[At(4)])], &[Arguments(&[At(0), Zero, Bits(1)]), Region(0,0x368), Region(4,4), Set32(Member(0,0x364),Bits(3)), Answer(0x0043_d4d0, &[At(4)])], &[Arguments(&[At(0), Zero, Zero]), Region(0,0x368), Set32(Member(0,0x364),Bits(3))], &[Arguments(&[At(0), Zero, Zero]), Region(0,0x368), Region(4,4), Set32(Member(0,0x364),Zero), Answer(0x0043_d4d0, &[At(4)])], &[Arguments(&[At(0), Bits(0x80), Zero]), Region(0,0x368), Region(4,4), Set32(Member(0,0x364),Zero), Answer(0x0043_d4d0, &[At(4)])]], false).run().assert_same();
}

#[test]
fn bgs_world_location_get_cell_paths() {
    Diff::new(entry!(0x0052_7900, inventory_updates::bgs_world_location_get_cell(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x39)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0040_1170, &[Bits(0x41)]),
                    Answer(0x0040_6d90, &[Sample(4), Sample(6)]),
                    Answer(0x0058_75a0, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_world_location_get_cell_or_world_paths() {
    Diff::new(
        entry!(0x0052_7990, inventory_updates::bgs_world_location_get_cell_or_world(Ptr, Ptr, Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x0040_1170, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0x10),
                Region(2, 4),
                Region(1, 4),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x0040_1170, &[Bits(0x41)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 0x10),
                Region(1, 4),
                Region(2, 4),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x0040_1170, &[Bits(0x39)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsworldlocation_test_cell_flag_0_paths() {
    Diff::new(
        entry!(0x0052_7b20, inventory_updates::bgsworldlocation_test_cell_flag_0(u32) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Zero])],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0040_1170, &[Bits(0x39)]),
                Answer(0x0042_5fd0, &[Sample(2)]),
            ],
            &[Arguments(&[Bits(1)]), Answer(0x0040_1170, &[Bits(0x41)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesdatahandler_get_tls_flag_word_paths() {
    Diff::new(entry!(0x0046_9570, inventory_updates::tesdatahandler_get_tls_flag_word() -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[]), Set32(ThreadLocal(0x294), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesdatahandler_get_offset_paths() {
    Diff::new(entry!(0x0046_e8a0, inventory_updates::tesdatahandler_get_offset() -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[]), Set32(ThreadLocal(0x2b8), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsdestructibleobjectform_query_two_pow_32_paths() {
    Diff::new(entry!(0x0047_6b90, inventory_updates::bgsdestructibleobjectform_query_two_pow_32(Ptr, f32, f32) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0101_a6b8),Sample(4)), Set32(Global(0x0101_a6bc),Sample(5)), Answer(0x0047_6be0, &[Sample(3)])]], true).run().assert_same();
}

#[test]
fn bgsopencloseform_get_tls_index_word_offset_paths() {
    Diff::new(
        entry!(0x0047_b200, inventory_updates::bgsopencloseform_get_tls_index_word_offset() -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[]), Set32(ThreadLocal(0x264), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_first_value_paths() {
    Diff::new(entry!(0x0049_3770, inventory_updates::query_first_value(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0063_9aa0, &[Sample(1)]),
                Answer(0x0075_9450, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn globalfunc_query_crt_arc_tangent_paths() {
    Diff::new(entry!(0x004b_1460, inventory_updates::globalfunc_query_crt_arc_tangent(f32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_9010, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn globalfunc_query_crt_fmod_paths() {
    Diff::new(entry!(0x004b_1520, inventory_updates::globalfunc_query_crt_fmod(f32, f32) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_9130, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn inventorychanges_get_armor_rating_paths() {
    Diff::new(
        entry!(0x004b_e080, inventory_updates::inventorychanges_get_armor_rating(Ptr) -> f32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x17a),
            Set32(Global(0x0101_7a40), Sample(2)),
            Set32(Global(0x0101_7a44), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn get_f32_paths() {
    Diff::new(entry!(0x0050_9ac0, inventory_updates::get_f32(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x4a),
                Set32(Global(0x0102_3128), Sample(2)),
                Set32(Global(0x0102_312c), Sample(3)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_f32_2_paths() {
    Diff::new(entry!(0x0050_9af0, inventory_updates::get_f32_2(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x4b),
                Set32(Global(0x0102_3128), Sample(2)),
                Set32(Global(0x0102_312c), Sample(3)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesdatahandler_get_offset_2_paths() {
    Diff::new(entry!(0x0046_f090, inventory_updates::tesdatahandler_get_offset_2(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                SlotAt(Member(0, 0x8c), 128, 0x18, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_destructible_object_form_update_current_damage_stage_paths() {
    Diff::new(entry!(0x0047_6f50, inventory_updates::bgs_destructible_object_form_update_current_damage_stage(Ptr, Ptr, bool) -> bool)).with_paths(&[&[Arguments(&[Zero, At(1), Zero]), Region(1,4), Slot(1,0x1d0, &[Zero])], &[Arguments(&[At(0), At(1), Zero]), Region(1,4), Region(0,8), Region(8,5), Region(14,4), Set32(Global(0x0101_a6b0),Bits(0x200)), Set32(Global(0x0101_a6b4),Bits(0x4000_0002)), Set32(Member(0,4),At(8)), Set32(Global(0x0101_7a40),Sample(10)), Set32(Global(0x0101_7a44),Sample(11)), Set8(Member(8,4),Bits(1)), Set8(Member(14,1),Zero), Slot(1,0x1d0, &[Bits(0x0001_0000)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x0042_4811)]), Answer(0x0047_6b20, &[Bits(0x4080_0001)]), Answer(0x0047_6a40, &[At(14)])], &[Arguments(&[Bits(0x3430_0000), At(1), Zero]), Region(1,4), Set32(Global(0x0101_a6b0),Bits(0x4000_0000)), Set32(Global(0x0101_a6b4),Bits(0x3800_9204)), Slot(1,0x1d0, &[Bits(0x0001_0000)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x0042_4811)])], &[Arguments(&[Bits(0x3430_0000), At(1), Bits(1)]), Region(1,4), Set32(Global(0x0101_a6b0),Bits(0x4000_0000)), Set32(Global(0x0101_a6b4),Bits(0x3800_9204)), Slot(1,0x1d0, &[Bits(0x0001_0000), Sample(20)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x0042_4811)]), Answer(0x0047_6ec0, &[Sample(21)])], &[Arguments(&[At(0), At(1), Zero]), Region(1,4), Region(0,8), Region(8,5), Set32(Global(0x0101_a6b0),Bits(0x4000_0000)), Set32(Global(0x0101_a6b4),Bits(0x3800_9204)), Set32(Member(0,4),At(8)), Set32(Global(0x0101_7a40),Sample(10)), Set32(Global(0x0101_7a44),Sample(11)), Set8(Member(8,4),Zero), Slot(1,0x1d0, &[Bits(0x0001_0000)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x8042_4811)]), Answer(0x0047_6b20, &[Bits(0x4080_0001)])], &[Arguments(&[At(0), At(1), Zero]), Region(1,4), Region(0,8), Region(8,5), Region(14,4), Region(17,4), Set32(Global(0x0101_a6b0),Bits(0x4000_0000)), Set32(Global(0x0101_a6b4),Bits(0x3800_9204)), Set32(Member(0,4),At(8)), Set32(Global(0x0101_7a40),Sample(10)), Set32(Global(0x0101_7a44),Sample(11)), Set8(Member(8,4),Bits(2)), Set8(Member(14,1),Bits(0x80)), Set8(Member(14,0),Bits(0x10)), Set8(Member(17,1),Bits(0x80)), Set8(Member(17,0),Bits(0x20)), Slot(1,0x1d0, &[Bits(0x0001_0000), Sample(20)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x8042_4811)]), Answer(0x0047_6b20, &[Bits(0x4080_0001)]), Answer(0x0047_6a40, &[At(14), At(17)]), Answer(0x0047_6ec0, &[Sample(21)])], &[Arguments(&[At(0), At(1), Zero]), Region(1,4), Region(0,8), Region(8,5), Region(14,4), Region(17,4), Set32(Global(0x0101_a6b0),Bits(0x4000_0000)), Set32(Global(0x0101_a6b4),Bits(0x3800_9204)), Set32(Member(0,4),At(8)), Set32(Global(0x0101_7a40),Sample(10)), Set32(Global(0x0101_7a44),Sample(11)), Set8(Member(8,4),Bits(2)), Set8(Member(14,1),Bits(0x80)), Set8(Member(14,0),Bits(0x10)), Set8(Member(17,1),Bits(0x80)), Set8(Member(17,0),Zero), Slot(1,0x1d0, &[Bits(0x0001_0000), Sample(20)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_b6b0, &[Bits(0x8042_4811)]), Answer(0x0047_6b20, &[Bits(0x4080_0001)]), Answer(0x0047_6a40, &[At(14), At(17)]), Answer(0x0047_6ec0, &[Sample(21)])]], true).run().assert_same();
}

#[test]
fn bgs_message_icon_initialize_data_component_paths() {
    Diff::new(entry!(0x0047_a200, inventory_updates::bgs_message_icon_initialize_data_component(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                SlotAt(Member(0, 4), 128, 0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgs_message_icon_clear_data_component_paths() {
    Diff::new(
        entry!(0x0047_a220, inventory_updates::bgs_message_icon_clear_data_component(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 8),
            SlotAt(Member(0, 4), 128, 4, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_initialize_data_component_paths() {
    Diff::new(entry!(
        0x0048_04d0,
        inventory_updates::tes_biped_model_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc8),
            SlotAt(Member(0, 0xc), 128, 0, &[Sample(3)]),
            SlotAt(Member(0, 0x4c), 129, 0, &[Sample(4)]),
            SlotAt(Member(0, 0x8c), 130, 0, &[Sample(5)]),
            SlotAt(Member(0, 0x2c), 131, 0, &[Sample(6)]),
            SlotAt(Member(0, 0x6c), 132, 0, &[Sample(7)]),
            SlotAt(Member(0, 0x98), 133, 0, &[Sample(8)]),
            SlotAt(Member(0, 0xc4), 134, 0, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_clear_data_component_paths() {
    Diff::new(entry!(
        0x0048_0570,
        inventory_updates::tes_biped_model_form_clear_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc8),
            SlotAt(Member(0, 0xc), 128, 4, &[Sample(1)]),
            SlotAt(Member(0, 0x4c), 129, 4, &[Sample(2)]),
            SlotAt(Member(0, 0x8c), 130, 4, &[Sample(3)]),
            SlotAt(Member(0, 0x2c), 131, 4, &[Sample(4)]),
            SlotAt(Member(0, 0x6c), 132, 4, &[Sample(5)]),
            SlotAt(Member(0, 0x98), 133, 4, &[Sample(6)]),
            SlotAt(Member(0, 0xc4), 134, 4, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_copy_component_paths() {
    Diff::new(entry!(
        0x0048_07a0,
        inventory_updates::tes_biped_model_form_copy_component(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc8),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0040_1460, &[Sample(3)]),
                SlotAt(Member(0, 0xc), 128, 8, &[Sample(4)]),
                SlotAt(Member(0, 0x4c), 129, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x8c), 130, 8, &[Sample(6)]),
                SlotAt(Member(0, 0xa4), 131, 8, &[Sample(7)]),
                SlotAt(Member(0, 0x2c), 132, 8, &[Sample(8)]),
                SlotAt(Member(0, 0x6c), 133, 8, &[Sample(9)]),
                SlotAt(Member(0, 0x98), 134, 8, &[Sample(10)]),
                SlotAt(Member(0, 0xb4), 135, 8, &[Sample(11)]),
                SlotAt(Member(0, 0xc4), 136, 8, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_compare_component_paths() {
    Diff::new(
        entry!(0x0048_08f0, inventory_updates::tes_biped_model_form_compare_component(Ptr, u32) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x00ec_4835, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x00ec_4835, &[Zero]),
                SlotAt(Member(0, 0xc), 128, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc8),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x00ec_4835, &[Zero]),
                SlotAt(Member(0, 0xc), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x4c), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x8c), 130, 0xc, &[Zero]),
                SlotAt(Member(0, 0xa4), 131, 0xc, &[Zero]),
                SlotAt(Member(0, 0x2c), 132, 0xc, &[Zero]),
                SlotAt(Member(0, 0x6c), 133, 0xc, &[Zero]),
                SlotAt(Member(0, 0x98), 134, 0xc, &[Zero]),
                SlotAt(Member(0, 0xb4), 135, 0xc, &[Zero]),
                SlotAt(Member(0, 0xc4), 136, 0xc, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_biped_model_form_constraint_template_name_paths() {
    Diff::new(
        entry!(0x0048_0ce0, inventory_updates::tes_biped_model_form_constraint_template_name(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc8),
            SlotAt(Member(0, 0xc4), 128, 0x14, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_produce_form_init_item_paths() {
    Diff::new(entry!(
        0x0048_b720,
        inventory_updates::tes_produce_form_init_item(Ptr, u32)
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
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_4e60, &[Sample(3)]),
                Answer(0x0048_5d50, &[Sample(4)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Bits(1)),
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
                Region(0, 8),
                Region(1, 0x10),
                Set32(Member(0, 4), Bits(1)),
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
fn tes_scriptable_form_init_item_paths() {
    Diff::new(entry!(
        0x0048_cd90,
        inventory_updates::tes_scriptable_form_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 9),
                Set8(Member(0, 8), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 9),
                Set8(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Bits(0x10)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 9),
                Set8(Member(0, 8), Zero),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 9),
                Set8(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 9),
                Region(1, 4),
                Set8(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Bits(1)]),
                Slot(1, 0x130, &[Sample(10)]),
                Answer(0x005b_5e40, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 9),
                Region(1, 0x10),
                Set8(Member(0, 8), Zero),
                Set32(Member(0, 4), Bits(4)),
                Answer(0x0048_4e60, &[Sample(4)]),
                Answer(0x0048_5d50, &[Sample(5)]),
                Answer(0x0048_39c0, &[Sample(6)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0047_4cb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_value_form_get_form_value_paths() {
    Diff::new(entry!(0x0048_e8a0, inventory_updates::tes_value_form_get_form_value(Ptr) -> i32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Answer(0x00ec_43fb, &[At(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Zero, Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(6, 0x40),
                    Answer(0x00ec_43fb, &[Zero, Zero, At(6)]),
                    SlotAt(Member(6, 0x3c), 128, 8, &[Sample(7)]),
                    Answer(0x00ec_62c0, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn query_offset_paths() {
    Diff::new(entry!(0x004d_8560, inventory_updates::query_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Answer(0x004a_e750, &[At(1)]),
                    SlotAt(Member(1, 0x10), 128, 4, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_handle_object_paths() {
    Diff::new(entry!(
        0x004f_b990,
        inventory_updates::invoke_handle_object(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004f_b970, &[Zero]),
                Answer(0x0050_fbf0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 0x40),
                Set32(Global(0x011c_a284), At(4)),
                Set32(Global(0x011c_3b3c), Sample(6)),
                Answer(0x004f_b970, &[Bits(0x80)]),
                SlotAt(Member(4, 0x3c), 128, 0x14, &[Sample(5)]),
                Answer(0x0045_a5e0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_idle_manager_test_slot_paths() {
    Diff::new(entry!(0x004f_c9e0, inventory_updates::tes_idle_manager_test_slot(Ptr, u32, u32, u8, u32, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero, Zero, Sample(3), Sample(4), Sample(5)]), Region(0,4), Slot(0,0x140, &[Zero])], &[Arguments(&[At(0), Zero, Zero, Sample(3), Sample(4), Sample(5)]), Region(0,4), Region(6,4), Slot(0,0x140, &[At(6)]), Slot(6,0x124, &[Sample(30)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(0,4), Region(2,0x6c), Region(11,0xc), Region(1,4), Region(14,0xc), Region(18,4), Region(6,4), Set32(Member(2,0x68),At(18)), Set32(Global(0x011d_ea3c),Zero), Slot(0,0x140, &[At(6)]), Slot(2,0x100, &[Bits(1)]), Answer(0x0060_0900, &[Sample(8), Sample(20)]), Answer(0x0060_0940, &[Sample(9), Sample(21)]), Answer(0x008b_e940, &[Sample(10)]), Slot(2,0x1f4, &[At(11)]), Slot(2,0x380, &[Sample(13)]), Slot(1,0x1f4, &[At(14)]), Slot(1,0x218, &[Bits(1)]), Answer(0x0060_0920, &[Sample(17), Sample(22)]), Slot(18,0x44, &[Bits(1)]), Slot(6,0x124, &[Sample(30)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(0,4), Region(2,0x6c), Region(11,0xc), Region(1,4), Region(14,0xc), Region(18,4), Region(6,4), Set32(Member(2,0x68),At(18)), Set32(Global(0x011d_ea3c),Zero), Slot(0,0x140, &[At(6)]), Slot(2,0x100, &[Bits(1)]), Answer(0x0060_0900, &[Sample(8), Sample(20)]), Answer(0x0060_0940, &[Sample(9), Sample(21)]), Answer(0x008b_e940, &[Sample(10)]), Slot(2,0x1f4, &[At(11)]), Slot(2,0x380, &[Sample(13)]), Slot(1,0x1f4, &[At(14)]), Slot(1,0x218, &[Zero]), Answer(0x0060_0920, &[Sample(17), Sample(22)]), Slot(18,0x44, &[Bits(1)]), Slot(6,0x124, &[Sample(30)])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(0,4), Region(2,0x6c), Region(11,0xc), Region(1,4), Region(14,0xc), Region(18,4), Set32(Member(2,0x68),At(18)), Slot(0,0x140, &[Bits(0x3436_0000)]), Slot(2,0x100, &[Bits(1)]), Answer(0x0060_0900, &[Sample(8), Sample(20)]), Answer(0x0060_0940, &[Sample(9), Sample(21)]), Answer(0x008b_e940, &[Sample(10)]), Slot(2,0x1f4, &[At(11)]), Slot(2,0x380, &[Sample(13)]), Slot(1,0x1f4, &[At(14)]), Slot(1,0x218, &[Zero]), Answer(0x0060_0920, &[Sample(17), Sample(22)]), Slot(18,0x44, &[Zero])], &[Arguments(&[At(0), At(1), At(2), Sample(3), Sample(4), Sample(5)]), Region(0,4), Region(2,0x6c), Region(11,0xc), Region(1,4), Region(14,0xc), Region(18,4), Region(6,4), Set32(Member(2,0x68),At(18)), Set32(Global(0x011d_ea3c),Bits(0x3432_0000)), Set32(Global(0x011e_0788),Sample(24)), Slot(0,0x140, &[At(6)]), Slot(2,0x100, &[Bits(1)]), Answer(0x0060_0900, &[Sample(8), Sample(20)]), Answer(0x0060_0940, &[Sample(9), Sample(21)]), Answer(0x008b_e940, &[Sample(10)]), Slot(2,0x1f4, &[At(11)]), Slot(2,0x380, &[Sample(13)]), Slot(1,0x1f4, &[At(14)]), Slot(1,0x218, &[Zero]), Answer(0x0060_0920, &[Sample(17), Sample(22)]), Slot(18,0x44, &[Bits(0x80)]), Answer(0x004f_cbd0, &[Sample(25)]), Answer(0x0095_0a60, &[Sample(26), Sample(28)]), Answer(0x0049_6080, &[Sample(27), Sample(29)]), Slot(6,0x124, &[Sample(30)])]], true).run().assert_same();
}

#[test]
fn bgsprojectile_update_data_pointer_paths() {
    Diff::new(entry!(
        0x004f_d050,
        inventory_updates::bgsprojectile_update_data_pointer(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xd0),
            Answer(0x004e_a950, &[Sample(1)]),
            Answer(0x004f_cc20, &[Sample(2)]),
            SlotAt(Member(0, 0xb4), 128, 0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprojectile_set_muzzle_flash_model_paths() {
    Diff::new(entry!(
        0x004f_d090,
        inventory_updates::bgsprojectile_set_muzzle_flash_model(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xb8),
            SlotAt(Member(0, 0xb4), 128, 4, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprojectile_update_form_copy_all_components_paths() {
    Diff::new(entry!(
        0x004f_dcf0,
        inventory_updates::bgsprojectile_update_form_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd0),
                Region(2, 0xd0),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                SlotAt(Member(0, 0xb4), 128, 8, &[Sample(4)]),
                Answer(0x004e_a950, &[Sample(7), Sample(8)]),
                Answer(0x0040_1460, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgsprojectile_test_form_compare_all_components_paths() {
    Diff::new(entry!(0x004f_dd80, inventory_updates::bgsprojectile_test_form_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Bits(2)]), Answer(0x0048_5270, &[Bits(1)])], &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Bits(2)]), Answer(0x0048_5270, &[Zero]), Answer(0x004e_a950, &[Sample(4)]), Answer(0x00ec_4835, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0xb8), Answer(0x00ec_43fb, &[Bits(2)]), Answer(0x0048_5270, &[Zero]), Answer(0x004e_a950, &[Sample(4)]), Answer(0x00ec_4835, &[Zero]), SlotAt(Member(0,0xb4),128,0xc, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0xd0), Answer(0x00ec_43fb, &[Bits(2)]), Answer(0x0048_5270, &[Zero]), Answer(0x004e_a950, &[Sample(4)]), Answer(0x00ec_4835, &[Zero]), SlotAt(Member(0,0xb4),128,0xc, &[Zero]), Answer(0x009a_d610, &[Sample(7)])]], false).run().assert_same();
}

#[test]
fn bgs_preloadable_invoke_model_path_length_paths() {
    Diff::new(entry!(
        0x004f_dfb0,
        inventory_updates::bgs_preloadable_invoke_model_path_length(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Region(10, 0x68),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0048_cee0, &[Bits(1), Bits(0x0001_0000)]),
                Answer(0x0045_c6b0, &[Sample(5)]),
                Answer(0x0044_3d30, &[Sample(6), Sample(8)]),
                Answer(0x004f_d3c0, &[Bits(1), At(10)]),
                SlotAt(Member(10, 0x64), 128, 0x10, &[Sample(11)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Region(10, 0x68),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0048_cee0, &[Zero, Bits(0x0001_0000)]),
                Answer(0x0044_3d30, &[Sample(8)]),
                Answer(0x004f_d3c0, &[Bits(1), At(10)]),
                SlotAt(Member(10, 0x64), 128, 0x10, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x54), Sample(1), Sample(2)]),
                Region(10, 0x68),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0048_cee0, &[Bits(1), Bits(0x0001_0000)]),
                Answer(0x0045_c6b0, &[Sample(5)]),
                Answer(0x0044_3d30, &[Sample(6), Sample(8)]),
                Answer(0x004f_d3c0, &[Bits(1), At(10)]),
                SlotAt(Member(10, 0x64), 128, 0x10, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x54), Sample(1), Sample(2)]),
                Region(10, 0x68),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0048_cee0, &[Bits(1), Zero]),
                Answer(0x0045_c6b0, &[Sample(5)]),
                Answer(0x0044_3d30, &[Sample(6)]),
                Answer(0x004f_d3c0, &[Bits(1), At(10)]),
                SlotAt(Member(10, 0x64), 128, 0x10, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x54), Sample(1), Sample(2)]),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0048_cee0, &[Bits(1), Zero]),
                Answer(0x0045_c6b0, &[Sample(5)]),
                Answer(0x0044_3d30, &[Sample(6)]),
                Answer(0x004f_d3c0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_frame_bytes_paths() {
    Diff::new(entry!(
        0x0050_1bb0,
        inventory_updates::invoke_frame_bytes(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0051_18c0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0051_18c0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Slot(1, 0, &[Zero]),
                Answer(0x0086_4980, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0051_18c0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(0x80)]),
                Slot(1, 0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tescasinochips_invoke_memset_paths() {
    Diff::new(entry!(
        0x0050_4640,
        inventory_updates::tescasinochips_invoke_memset(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1e0),
            Answer(0x0040_3d30, &[Sample(1)]),
            SlotAt(Member(0, 0x24), 128, 0, &[Sample(2)]),
            SlotAt(Member(0, 0x44), 129, 0, &[Sample(3)]),
            SlotAt(Member(0, 0x64), 130, 0, &[Sample(4)]),
            SlotAt(Member(0, 0x84), 131, 0, &[Sample(5)]),
            SlotAt(Member(0, 0xa4), 132, 0, &[Sample(6)]),
            SlotAt(Member(0, 0xc4), 133, 0, &[Sample(7)]),
            SlotAt(Member(0, 0xe4), 134, 0, &[Sample(8)]),
            SlotAt(Member(0, 0x104), 135, 0, &[Sample(9)]),
            SlotAt(Member(0, 0x124), 136, 0, &[Sample(10)]),
            SlotAt(Member(0, 0x144), 137, 0, &[Sample(11)]),
            SlotAt(Member(0, 0x164), 138, 0, &[Sample(12)]),
            SlotAt(Member(0, 0x170), 139, 0, &[Sample(13)]),
            SlotAt(Member(0, 0x17c), 140, 0, &[Sample(14)]),
            SlotAt(Member(0, 0x188), 141, 0, &[Sample(15)]),
            SlotAt(Member(0, 0x194), 142, 0, &[Sample(16)]),
            SlotAt(Member(0, 0x1a0), 143, 0, &[Sample(17)]),
            SlotAt(Member(0, 0x1ac), 144, 0, &[Sample(18)]),
            SlotAt(Member(0, 0x1b8), 145, 0, &[Sample(19)]),
            SlotAt(Member(0, 0x1c4), 146, 0, &[Sample(20)]),
            SlotAt(Member(0, 0x1d0), 147, 0, &[Sample(21)]),
            SlotAt(Member(0, 0x1dc), 148, 0, &[Sample(22)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_furniture_verify_markers_paths() {
    Diff::new(entry!(
        0x0050_9350,
        inventory_updates::tes_furniture_verify_markers(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0040_77c0, &[Bits(1)])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Set32(Member(0, 0x90), Bits(1)),
                Answer(0x0040_77c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Set32(Member(0, 0x90), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(0, 0x178, &[Sample(3)]),
                Answer(0x00c5_4400, &[Zero]),
                SlotAt(Member(0, 0x3c), 128, 0x14, &[Sample(5)]),
                Answer(0x005b_5e40, &[Sample(6)]),
                Slot(0, 0x150, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x94),
                Set32(Member(0, 0x90), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(0, 0x178, &[Sample(3)]),
                Answer(0x00c5_4400, &[Bits(0x8000_0000)]),
                Slot(0, 0x130, &[Sample(7)]),
                Answer(0x005b_5e40, &[Sample(8)]),
                Slot(0, 0x150, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn teslight_invoke_model_has_name_paths() {
    Diff::new(entry!(
        0x0050_d600,
        inventory_updates::teslight_invoke_model_has_name(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Answer(0x0048_cee0, &[Bits(1)]),
                SlotAt(Member(0, 0x3c), 128, 0x14, &[Sample(3)]),
                Answer(0x0045_a5e0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0048_cee0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_book_read_paths() {
    Diff::new(entry!(0x0051_5040, inventory_updates::tes_object_book_read(Ptr, u32) -> bool))
        .family(&LEAVES)
        .goes_by_address(&[0x0040_6f60])
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x360, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Set32(Global(0x0101_62c0), Sample(7)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x360, &[Bits(0x80)]),
                    Answer(0x0049_3bb0, &[Bits(1)]),
                    Answer(0x0070_2360, &[Zero]),
                    Answer(0x0040_3df0, &[Sample(6)]),
                    Answer(0x0070_52f0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(11, 0xa8),
                    Set32(Global(0x011d_ea3c), At(11)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x360, &[Bits(0x80)]),
                    Answer(0x0049_3bb0, &[Zero]),
                    Answer(0x0051_4fd0, &[Sample(9)]),
                    Answer(0x0047_f060, &[Bits(1)]),
                    SlotAt(Member(11, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x360, &[Bits(0x80)]),
                    Answer(0x0049_3bb0, &[Zero]),
                    Answer(0x0051_4fd0, &[Sample(9)]),
                    Answer(0x0047_f060, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 4),
                    Region(11, 0xa8),
                    Region(13, 4),
                    Set32(Global(0x0101_62c0), Sample(7)),
                    Set32(Global(0x011d_ea3c), At(11)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Slot(2, 0x360, &[Bits(0x80)]),
                    Answer(0x0049_3bb0, &[Zero]),
                    Answer(0x0051_4fd0, &[Sample(9)]),
                    Answer(0x0047_f060, &[Bits(0x80)]),
                    SlotAt(Member(11, 0xa4), 128, 0x1c, &[Bits(0xc000_0000)]),
                    Answer(0x0040_3e20, &[At(13)]),
                    Answer(0x0040_37b0, &[Sample(15)]),
                    Answer(0x005e_58f0, &[Sample(16)]),
                    Slot(11, 0x3a4, &[Sample(17)]),
                    Answer(0x004d_5c60, &[Sample(18)]),
                    Answer(0x00ec_62c0, &[Sample(19)]),
                    Answer(0x0066_e950, &[Sample(20)]),
                    Answer(0x0040_3df0, &[Sample(21)]),
                    Answer(0x0040_6f60, &[Sample(22)]),
                    Answer(0x0070_52f0, &[Sample(23)]),
                    Answer(0x0040_37d0, &[Sample(24)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_cont_can_activate_paths() {
    Diff::new(
        entry!(0x0051_6cd0, inventory_updates::tes_object_cont_can_activate(Ptr, u32, u32, u8) -> bool),
    )
    .family_with_doubles(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero, Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Slot(2, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[Bits(1)]),
                Answer(0x0050_21a0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0800)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[Bits(0x8000_0000)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
                Answer(0x0057_85e0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Region(5, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(5, 4), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[At(5)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Region(5, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(5, 4), Bits(0x0800_0000)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[At(5)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
                Answer(0x0089_1db0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Zero]),
                Region(2, 4),
                Region(5, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(5, 4), Bits(1)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[At(5)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
                Answer(0x0089_1db0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(1)]),
                Region(2, 4),
                Region(5, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(5, 4), Zero),
                Set32(Global(0x011c_a268), Sample(11)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[At(5)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
                Answer(0x0089_1db0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Bits(1)]),
                Region(2, 4),
                Region(5, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(5, 4), Zero),
                Set32(Global(0x011c_a268), Sample(11)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0056_9160, &[At(5)]),
                Answer(0x0050_21a0, &[Bits(0x80)]),
                Answer(0x0089_1db0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjecttree_update_copy_all_components_paths() {
    Diff::new(entry!(
        0x0051_c140,
        inventory_updates::tesobjecttree_update_copy_all_components(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x94),
                Region(9, 0x20),
                Region(0, 0x94),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0065_8930, &[Zero]),
                Answer(0x005e_03d0, &[Sample(5)]),
                Slot(2, 0x18c, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x94),
                Region(9, 0x20),
                Region(0, 0x94),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0065_8930, &[Bits(2)]),
                Answer(0x005e_03d0, &[Sample(5)]),
                Answer(0x0099_38d0, &[Sample(7), Sample(8)]),
                Slot(2, 0x18c, &[At(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bgs_preloadable_queue_files_paths() {
    Diff::new(entry!(
        0x0052_5450,
        inventory_updates::bgs_preloadable_queue_files(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x184),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x180), Zero),
                Answer(0x0048_cee0, &[Bits(1)]),
                Answer(0x0044_3d30, &[Sample(5)]),
                Answer(0x0052_5a90, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x184),
                Set32(Member(0, 0x180), Zero),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0052_5a90, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(7, 0x58),
                Region(0, 0x184),
                Set32(Member(0, 0x180), Zero),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0052_5a90, &[Bits(0x8000_0000), At(7)]),
                SlotAt(Member(7, 0x54), 128, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(7, 0x58),
                Region(0, 0x184),
                Region(9, 0x1c),
                Set32(Member(0, 0x180), At(9)),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0052_5a90, &[Bits(0x8000_0000), At(7)]),
                SlotAt(Member(7, 0x54), 128, 0x10, &[Sample(8)]),
                SlotAt(Member(9, 0x18), 129, 0x10, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_weap_queue_files_paths() {
    Diff::new(entry!(
        0x0052_5510,
        inventory_updates::tes_object_weap_queue_files(Ptr, u32, u32, bool)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]),
                Region(12, 0x58),
                Region(0, 0x250),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), Zero),
                Answer(0x0048_cee0, &[Bits(1), Bits(1)]),
                Answer(0x0044_3d30, &[Sample(6), Sample(10)]),
                Answer(0x004a_d010, &[Bits(1)]),
                Answer(0x0045_c6b0, &[Sample(9)]),
                Answer(0x0052_5a90, &[Bits(8), At(12)]),
                SlotAt(Member(12, 0x54), 128, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]),
                Region(12, 0x58),
                Region(0, 0x250),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), Zero),
                Answer(0x0048_cee0, &[Zero, Bits(1)]),
                Answer(0x004a_d010, &[Bits(1)]),
                Answer(0x0045_c6b0, &[Sample(9)]),
                Answer(0x0044_3d30, &[Sample(10)]),
                Answer(0x0052_5a90, &[Bits(8), At(12)]),
                SlotAt(Member(12, 0x54), 128, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(12, 0x58),
                Region(0, 0x250),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), Zero),
                Answer(0x0048_cee0, &[Zero]),
                Answer(0x0052_5a90, &[Bits(8), At(12)]),
                SlotAt(Member(12, 0x54), 128, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(4)]),
                Region(12, 0x58),
                Region(0, 0x250),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), Zero),
                Answer(0x0048_cee0, &[Zero, Zero]),
                Answer(0x004a_d010, &[Bits(1)]),
                Answer(0x0052_5a90, &[Bits(8), At(12)]),
                SlotAt(Member(12, 0x54), 128, 0x10, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(4)]),
                Region(0, 0x250),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), Zero),
                Answer(0x0048_cee0, &[Zero, Zero]),
                Answer(0x004a_d010, &[Bits(1)]),
                Answer(0x0052_5a90, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(4)]),
                Region(0, 0x250),
                Region(14, 0x1c),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x24c), At(14)),
                Answer(0x0048_cee0, &[Zero, Zero]),
                Answer(0x004a_d010, &[Bits(1)]),
                Answer(0x0052_5a90, &[Zero]),
                SlotAt(Member(14, 0x18), 128, 0x10, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesclimate_invoke_form_copy_all_components_paths() {
    Diff::new(entry!(
        0x0052_af10,
        inventory_updates::tesclimate_invoke_form_copy_all_components(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0058_25a0, &[Sample(4)]),
                SlotAt(Member(0, 0x38), 128, 8, &[Sample(5)]),
                SlotAt(Member(0, 0x44), 129, 8, &[Sample(6)]),
                SlotAt(Member(0, 0x18), 130, 8, &[Sample(7)]),
                Answer(0x0040_1460, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesclimate_test_form_compare_all_components_paths() {
    Diff::new(
        entry!(0x0052_afe0, inventory_updates::tesclimate_test_form_compare_all_components(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x18), 130, 0xc, &[Zero]),
                Answer(0x0058_2690, &[Zero]),
                Answer(0x00ec_4835, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x18), 130, 0xc, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Zero]),
                SlotAt(Member(0, 0x38), 128, 0xc, &[Zero]),
                SlotAt(Member(0, 0x44), 129, 0xc, &[Zero]),
                SlotAt(Member(0, 0x18), 130, 0xc, &[Zero]),
                Answer(0x0058_2690, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_world_space_update_form_test_paths() {
    Diff::new(entry!(
        0x0058_3070,
        inventory_updates::tes_world_space_update_form_test(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe4),
                Set32(Global(0x0103_1920), Sample(18)),
                Answer(0x0048_4e40, &[Zero]),
                Answer(0x0058_61d0, &[Sample(6)]),
                Answer(0x0058_6480, &[Sample(15)]),
                Answer(0x0066_b0d0, &[Sample(21)]),
                SlotAt(Member(0, 0xd4), 128, 0, &[Sample(22)]),
                SlotAt(Member(0, 0xe0), 129, 0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xe4),
                Set32(Global(0x0103_1920), Sample(18)),
                Answer(0x0048_4e40, &[Bits(1)]),
                Answer(0x0058_6480, &[Sample(15)]),
                Answer(0x0066_b0d0, &[Sample(21)]),
                SlotAt(Member(0, 0xd4), 128, 0, &[Sample(22)]),
                SlotAt(Member(0, 0xe0), 129, 0, &[Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_offset_paths() {
    Diff::new(entry!(0x004f_aa20, inventory_updates::clear_offset(Ptr)))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], true)
        .run()
        .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x0050_9ee0, inventory_updates::construct(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x65),
                Set32(Global(0x0101_e340), Sample(6)),
                Set32(Global(0x0101_df44), Sample(8)),
                Set32(Global(0x0101_6248), Sample(10)),
                Set32(Global(0x0101_7b78), Sample(12)),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn create_form_of_type_construct_paths() {
    Diff::new(entry!(0x0051_29f0, inventory_updates::create_form_of_type_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x170),
                Answer(0x0050_e820, &[Sample(1)]),
                Answer(0x0040_2d00, &[Sample(2)]),
                Answer(0x0048_cc50, &[Sample(3)]),
                Answer(0x0048_30a0, &[Sample(4)]),
                Answer(0x0048_e7a0, &[Sample(5)]),
                Answer(0x0048_eac0, &[Sample(6)]),
                Answer(0x0048_71d0, &[Sample(7)]),
                Answer(0x0048_02f0, &[Sample(8)]),
                Answer(0x0047_5350, &[Sample(9)]),
                Answer(0x0047_9320, &[Sample(10)]),
                Answer(0x0047_b850, &[Sample(11)]),
                Answer(0x0047_4d10, &[Sample(12)]),
                Answer(0x0047_b4f0, &[Sample(13)]),
                Answer(0x004f_15a0, &[Sample(27)]),
                Answer(0x0051_2e10, &[Sample(28)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcont_destruct_paths() {
    Diff::new(entry!(
        0x0051_6240,
        inventory_updates::tesobjectcont_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x88),
            Answer(0x0047_5380, &[Sample(9)]),
            Answer(0x0048_eaf0, &[Sample(10)]),
            Answer(0x0048_a490, &[Sample(11)]),
            Answer(0x0059_1300, &[Sample(12)]),
            Answer(0x0048_1680, &[Sample(13)]),
            Answer(0x0050_f740, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_node_construct_paths() {
    Diff::new(entry!(0x0051_cf00, inventory_updates::ni_node_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Answer(0x00a5_ecb0, &[Sample(1)]),
                Answer(0x0051_d000, &[Sample(5)]),
                Answer(0x0051_d060, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_weather_initialize_data_paths() {
    Diff::new(entry!(
        0x0058_1b40,
        inventory_updates::tes_weather_initialize_data(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x36c),
            Answer(
                0x0040_3d30,
                &[Sample(2), Sample(3), Sample(4), Sample(7), Sample(8)],
            ),
        ]],
        true,
    )
    .run()
    .assert_same();
}
