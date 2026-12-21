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
            Set8(Global(at), _) | Set32(Global(at), _) => {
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

use engine_typed::ai::{process_tasks, AI};

#[test]
fn bs_simple_array_tes_object_weap_set_size_paths() {
    Diff::new(entry!(
        0x006f_2290,
        process_tasks::bs_simple_array_tes_object_weap_set_size(Ptr, u32, u8)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Zero]),
                Answer(0x0084_54f0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0072_6bf0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0002), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Bits(0x8000_0002)),
                Answer(0x0042_fc00, &[Sample(8)]),
                Answer(0x0072_6bf0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(2)),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x0072_6bf0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400), Bits(0x80)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x400)),
                Set32(Member(0, 8), Bits(0x401)),
                Answer(0x0072_ba80, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x400)),
                Set32(Member(0, 8), Bits(0x401)),
                Answer(0x0072_ba80, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(2)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x1000_0000)),
                Set32(Member(0, 8), Bits(0x403)),
                Answer(0x0072_ba80, &[Sample(10)]),
                Answer(0x0042_fc00, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn animation_task_data_handle_mob_message_paths() {
    Diff::new(entry!(
        0x008c_8910,
        process_tasks::animation_task_data_handle_mob_message(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xbd),
                Set8(Member(1, 0xbc), Bits(1)),
                Slot(1, 0x100, &[Bits(1)]),
                Slot(1, 0x268, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xbd),
                Set8(Member(1, 0xbc), Zero),
                Slot(1, 0x100, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
                Answer(0x0057_4900, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
                Answer(0x0057_4900, &[Bits(0x80)]),
                Slot(1, 0x268, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn detection_state_load_game_paths() {
    Diff::new(entry!(
        0x008d_7140,
        process_tasks::detection_state_load_game(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Answer(0x0086_48e0, &[Sample(2)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(6),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(13),
                    ],
                ),
                Answer(0x009a_5ff0, &[Sample(7)]),
                Slot(1, 0, &[Bits(0x10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Answer(0x0086_48e0, &[Sample(2)]),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(6),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                    ],
                ),
                Answer(0x009a_5ff0, &[Sample(7)]),
                Slot(1, 0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_get_line_sighton_actor_paths() {
    Diff::new(entry!(0x008f_6930, process_tasks::high_process_get_line_sighton_actor(Ptr, u32, u32, u32, u8) -> u8)).family_with_doubles(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(1)]), Region(0,4), Slot(0,0x504, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(1)]), Region(0,4), Region(5,0x1d), Slot(0,0x504, &[At(5)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Zero]), Region(0,4), Region(5,0x1f), Slot(0,0x504, &[At(5)])]], false).run().assert_same();
}

#[test]
fn high_process_set_last_seen_location_paths() {
    Diff::new(entry!(
        0x008f_6ea0,
        process_tasks::high_process_set_last_seen_location(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x108),
                Region(1, 4),
                Region(2, 0xc),
                Set32(Member(0, 0x40), At(1)),
                Slot(1, 0x1f4, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_revert_paths() {
    Diff::new(entry!(
        0x008f_c210,
        process_tasks::high_process_revert(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), At(2)]),
                Region(2, 4),
                Set32(Global(0x011d_e45c), Sample(5)),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Zero]),
                Set32(Global(0x011d_e45c), Sample(5)),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Sample(1), At(2)]),
                Region(2, 4),
                Set32(Global(0x011d_e45c), Sample(5)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x42c),
                Set32(Global(0x011d_e45c), Sample(5)),
                Set32(Member(0, 0x428), Bits(1)),
                Set32(Global(0x0101_7868), Sample(30)),
                Set32(Member(0, 0x3b4), Bits(1)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Bits(0x80)]),
                Answer(0x008c_6eb0, &[Sample(8)]),
                Answer(0x0047_0470, &[Sample(67)]),
                Slot(0, 0x394, &[Sample(68)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x42c),
                Set32(Global(0x011d_e45c), Sample(5)),
                Set32(Member(0, 0x428), Zero),
                Set32(Global(0x0101_7868), Sample(30)),
                Set32(Member(0, 0x3b4), Bits(1)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Bits(0x80)]),
                Answer(0x0047_0470, &[Sample(67)]),
                Slot(0, 0x394, &[Sample(68)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x42c),
                Set32(Global(0x011d_e45c), Sample(5)),
                Set32(Member(0, 0x428), Zero),
                Set32(Global(0x0101_7868), Sample(30)),
                Set32(Member(0, 0x3b4), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Bits(0x80)]),
                Slot(0, 0x394, &[Sample(68)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 0x42c),
                Set32(Global(0x011d_e45c), Sample(5)),
                Set32(Member(0, 0x428), Zero),
                Set32(Global(0x0101_7868), Sample(30)),
                Set32(Member(0, 0x3b4), Zero),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0092_6000, &[Sample(4)]),
                Answer(0x0055_f5b0, &[Bits(0x80)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_clear_action_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_1120,
        process_tasks::high_process_clear_action_head_track_target(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x412),
                Region(5, 4),
                Answer(0x0040_3e20, &[At(5)]),
                Slot(0, 0x268, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x412),
                Answer(0x0090_14d0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_clear_script_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_1190,
        process_tasks::high_process_clear_script_head_track_target(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x413),
                Region(5, 4),
                Answer(0x0040_3e20, &[At(5)]),
                Slot(0, 0x268, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x413),
                Answer(0x0090_14d0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_clear_dialog_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_1230,
        process_tasks::high_process_clear_dialog_head_track_target(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x415),
                Region(5, 4),
                Answer(0x0040_3e20, &[At(5)]),
                Slot(0, 0x268, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x415),
                Answer(0x0090_14d0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_clear_use_weapon_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_12a0,
        process_tasks::high_process_clear_use_weapon_head_track_target(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x416),
                Region(5, 4),
                Answer(0x0040_3e20, &[At(5)]),
                Slot(0, 0x268, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x416),
                Answer(0x0090_14d0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_process_sand_box_dialogue_paths() {
    Diff::new(
        entry!(0x0090_1a20, process_tasks::high_process_process_sand_box_dialogue(Ptr, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[Zero, Zero, At(2)]),
                Region(2, 4),
                Slot(2, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, At(2)]),
                Region(2, 4),
                Region(0, 4),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(0x25)]),
                Answer(0x0090_1c50, &[Bits(1)]),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0055_b980, &[Sample(9)]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Bits(1)]),
                Answer(0x0055_b980, &[Sample(9)]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Bits(0xc)]),
                Answer(0x0044_edb0, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), Zero),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Bits(0xc)]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(2, 0x6c),
                Region(0, 0x2cc),
                Region(11, 4),
                Region(15, 4),
                Region(17, 4),
                Region(22, 4),
                Region(1, 4),
                Set32(Member(2, 0x68), At(22)),
                Slot(2, 0x100, &[Bits(0x80)]),
                Slot(0, 0x1f4, &[Bits(0x80)]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(0, 0x27c, &[Zero]),
                Answer(0x0067_f030, &[Sample(10)]),
                Slot(0, 0x274, &[At(11)]),
                Slot(11, 8, &[Bits(0xc)]),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x0064_65f0, &[Sample(19)]),
                Slot(0, 0x1f0, &[Sample(21)]),
                Slot(22, 0x1f0, &[Sample(23)]),
                Slot(1, 0x280, &[Sample(24)]),
                Answer(0x0067_f110, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn lip_task_run_paths() {
    Diff::new(entry!(0x0090_5c50, process_tasks::lip_task_run(Ptr)))
        .family_with_doubles(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(3, 0x6c),
                    Region(4, 4),
                    Set32(Member(0, 0x30), At(3)),
                    Set32(Member(3, 0x68), At(4)),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x00c3_cff0, &[Zero]),
                    Slot(4, 0x370, &[Sample(5)]),
                    Slot(4, 0x374, &[Sample(6)]),
                    Answer(0x004d_5350, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x00c3_cff0, &[Bits(0x8000_0000)]),
                    Answer(0x004d_5350, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_invoke_scope_guard_begin_paths() {
    Diff::new(entry!(
        0x0090_5f30,
        process_tasks::ni_pointer_invoke_scope_guard_begin(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0090_6050])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 4),
                Region(1, 0x6c),
                Region(10, 4),
                Region(12, 4),
                Set32(Member(1, 0x68), At(10)),
                Set32(Global(0x0120_2d98), At(12)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Slot(0, 8, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0090_5ba0, &[Sample(6)]),
                Answer(0x0052_8cb0, &[Sample(4), Sample(7)]),
                Slot(0, 0x10, &[Sample(8)]),
                Answer(0x0044_cbf0, &[Sample(4), Sample(9)]),
                Slot(10, 0x374, &[Sample(11)]),
                Slot(12, 0x48, &[Sample(13)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 4),
                Region(1, 0x6c),
                Region(10, 4),
                Region(12, 4),
                Set32(Member(1, 0x68), At(10)),
                Set32(Global(0x0120_2d98), At(12)),
                Answer(0x0040_4eb0, &[Sample(3)]),
                Slot(0, 8, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0052_8cb0, &[Sample(4), Sample(7)]),
                Slot(0, 0x10, &[Sample(8)]),
                Answer(0x0044_cbf0, &[Sample(4), Sample(9)]),
                Slot(10, 0x374, &[Sample(11)]),
                Slot(12, 0x48, &[Sample(13)]),
                Answer(0x0040_4ee0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lip_sync_background_manager_cancel_lip_file_paths() {
    Diff::new(entry!(
        0x0090_6050,
        process_tasks::lip_sync_background_manager_cancel_lip_file(Ptr, u32)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family_with_doubles(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0120_2d98), Sample(5)),
                Answer(0x0052_8cb0, &[Sample(2)]),
                Slot(0, 8, &[Bits(1)]),
                Answer(0x0090_60f0, &[Sample(4)]),
                Answer(0x0044_ac40, &[Sample(6)]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0052_8cb0, &[Sample(2)]),
                Slot(0, 8, &[Zero]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queued_item_save_game_paths() {
    Diff::new(entry!(
        0x0091_3d60,
        process_tasks::queued_item_save_game(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Slot(1, 8, &[Zero]),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Slot(1, 8, &[Zero]),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Slot(1, 8, &[Bits(1)]),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0041_8520, &[Zero]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Slot(1, 8, &[Bits(1)]),
                Answer(0x0086_5df0, &[Sample(4)]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0041_8520, &[Bits(1)]),
                Answer(0x004d_43c0, &[Sample(8)]),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(9),
                        Sample(10),
                        Sample(11),
                        Sample(12),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(16),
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
fn middle_high_process_setup_path_finding_paths() {
    Diff::new(entry!(0x0091_80b0, process_tasks::middle_high_process_setup_path_finding(Ptr, u32, f32, f32, f32, u32, u32) -> u8)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(1,4), Slot(1,0x214, &[Bits(4)]), Slot(1,0x418, &[Sample(9)])], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(1,4), Set32(Global(0x0101_2054),Sample(10)), Slot(1,0x214, &[Zero, Zero]), Answer(0x008b_3690, &[Sample(11)])]], true).run().assert_same();
}

#[test]
fn middle_high_process_store_bone_pointers_paths() {
    Diff::new(entry!(
        0x0091_e830,
        process_tasks::middle_high_process_store_bone_pointers(Ptr, u32, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(0x4000_0000), Bits(1)]),
                Region(8, 4),
                Set32(Global(0x0118_8b78), Sample(3)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Set32(Global(0x011e_0410), Sample(12)),
                Answer(0x0095_0a60, &[Bits(2), Sample(6)]),
                Answer(0x0049_6940, &[Bits(0x4000_0000)]),
                Answer(0x0053_7bd0, &[At(8)]),
                Answer(0x0043_8170, &[Sample(9)]),
                Slot(8, 0x8c, &[Sample(10)]),
                Answer(0x0043_81b0, &[Sample(11)]),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x130),
                Set32(Global(0x0118_8b78), Sample(3)),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x20), Zero]),
                Region(8, 4),
                Region(0, 0x130),
                Set32(Global(0x0118_8b78), Sample(3)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x0053_7bd0, &[At(8)]),
                Answer(0x0043_8170, &[Sample(9)]),
                Slot(8, 0x8c, &[Sample(10)]),
                Answer(0x0043_81b0, &[Sample(11)]),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x1000_0000)]),
                Region(0, 0x130),
                Set32(Global(0x0118_8b78), Sample(3)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0095_0a60, &[Bits(1), Sample(15)]),
                Answer(0x0055_85e0, &[Bits(0x8000_0000)]),
                Answer(0x004a_ae30, &[Sample(17)]),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x1000_0000)]),
                Region(0, 0x130),
                Set32(Global(0x0118_8b78), Sample(3)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x004a_ae30, &[Sample(17)]),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Bits(0x1000_0000)]),
                Set32(Global(0x0118_8b78), Sample(3)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Set32(Global(0x011e_0410), Sample(12)),
                Answer(0x0095_0a60, &[Bits(0x8000_0000), Sample(15)]),
                Answer(0x0055_85e0, &[Bits(0x1000_0000)]),
                Answer(0x004a_ae30, &[Sample(17)]),
                Answer(0x004b_5b20, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_check_if_has_object_paths() {
    Diff::new(
        entry!(0x0091_efe0, process_tasks::middle_high_process_check_if_has_object(Ptr, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Zero),
                Slot(0, 0x27c, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Zero, Bits(0x8000_0000), Zero]),
                Answer(0x0068_0080, &[Sample(15)]),
                Answer(0x0089_1db0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Zero, Zero]),
                Slot(0, 0x278, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Region(8, 0xc),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Set32(Member(8, 8), Zero),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Zero, Zero]),
                Slot(0, 0x278, &[At(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Region(8, 0xc),
                Region(9, 0x24),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Set32(Member(8, 8), At(9)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Zero, Zero]),
                Slot(0, 0x278, &[At(8)]),
                Answer(0x0089_1db0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0x34),
                Set32(Member(3, 0x30), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[At(3)]),
                Answer(0x0051_9b00, &[Bits(1), Bits(0x200), Zero]),
                Answer(0x0068_0050, &[Sample(13)]),
                Answer(0x0089_1db0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_process_dialogue_activate_paths() {
    Diff::new(entry!(0x0091_fb30, process_tasks::middle_high_process_process_dialogue_activate(Ptr, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,4), Region(1,4), Slot(0,0x27c, &[Sample(2)]), Answer(0x0041_ca90, &[Zero]), Slot(0,0x8c, &[Sample(4)]), Slot(0,0x288, &[Sample(5)]), Slot(1,0x27c, &[Sample(6)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x44), Set32(Member(0,0x40),Zero), Slot(0,0x27c, &[Sample(2)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Slot(0,0x8c, &[Zero]), Slot(0,0x288, &[Sample(9)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x44), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Slot(0,0x27c, &[Sample(2), Zero]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(1)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Bits(1)]), Slot(0,0x7c8, &[Sample(27)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x44), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Slot(0,0x27c, &[Sample(2), Zero]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(1)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Zero]), Slot(0,0x7c8, &[Sample(27)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x44), Region(10,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(1)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Zero]), Slot(0,0x2bc, &[Sample(23)])], &[Arguments(&[At(0), Bits(0x3431_0000)]), Region(0,0x44), Region(10,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Set32(Global(0x011d_ea3c),Zero), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(1)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Bits(4)]), Slot(10,0x140, &[Bits(1)]), Slot(0,0x288, &[Sample(25)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Region(10,4), Region(11,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[At(11)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Zero]), Slot(11,0x100, &[Zero]), Slot(0,0x2bc, &[Sample(23)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Region(10,4), Region(11,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Set32(Global(0x011d_ea3c),Zero), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[At(11)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Zero]), Slot(11,0x100, &[Bits(4)]), Answer(0x0067_27b0, &[Bits(1)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Region(10,4), Region(11,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Set32(Global(0x011d_ea3c),Bits(0x343b_0000)), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[At(11)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Zero]), Slot(11,0x100, &[Bits(4)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Region(10,4), Region(11,0x6c), Region(21,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Set32(Global(0x011d_ea3c),Bits(0xb43b_0000)), Set32(Member(11,0x68),At(21)), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[At(11)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Zero]), Slot(11,0x100, &[Bits(4)]), Answer(0x0067_27b0, &[Zero]), Slot(21,0x2bc, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Region(10,4), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Set32(Global(0x011d_ea3c),Bits(0x343b_0000)), Slot(0,0x27c, &[Sample(2), At(10)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(0x343b_0000)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Bits(0x8000_0000)]), Slot(10,0x13c, &[Bits(0x80)]), Slot(10,0x140, &[Bits(0x20)]), Answer(0x0057_3170, &[Sample(24)])], &[Arguments(&[At(0), Bits(0x343b_0000)]), Region(0,0x44), Set32(Member(0,0x40),Bits(0x4000_0000)), Set32(Global(0x0101_2054),Sample(13)), Slot(0,0x27c, &[Sample(2), Bits(0x343a_0000)]), Answer(0x0041_ca90, &[Bits(0x1c)]), Answer(0x008d_80e0, &[Bits(0x343b_0000)]), Answer(0x009e_e040, &[Sample(12)]), Answer(0x008e_95a0, &[Zero]), Answer(0x0067_2dd0, &[Zero]), Slot(0,0x288, &[Sample(26)])]], true).run().assert_same();
}

#[test]
fn middle_high_process_get_furniture_marker_id_paths() {
    Diff::new(
        entry!(0x0092_1080, process_tasks::middle_high_process_get_furniture_marker_id(Ptr) -> u32),
    )
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x145),
                Region(1, 4),
                Set32(Member(0, 0x140), At(1)),
                Set8(Member(0, 0x144), Zero),
                Slot(1, 0x1d0, &[Sample(3)]),
                Answer(0x00c5_4400, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x145),
                Region(1, 4),
                Region(5, 0x10),
                Set32(Member(0, 0x140), At(1)),
                Set8(Member(0, 0x144), Zero),
                Slot(1, 0x1d0, &[Sample(3)]),
                Answer(0x00c5_4400, &[Bits(0x8000_0000)]),
                Answer(0x0050_94d0, &[At(5)]),
                Answer(0x0050_94b0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_load_dynamic_idle_paths() {
    Diff::new(
        entry!(0x0092_1120, process_tasks::middle_high_process_load_dynamic_idle(Ptr, u32) -> bool),
    )
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x144),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0060_0950, &[Zero]),
                Answer(0x004e_af60, &[Sample(6)]),
                Answer(0x0095_0a60, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x144),
                Region(1, 4),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0060_0950, &[Zero]),
                Slot(1, 0x1e4, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x144),
                Region(1, 4),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0060_0950, &[Bits(1)]),
                Slot(1, 0x1e4, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0x144),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x004e_af60, &[Sample(6), Zero]),
                Answer(0x0095_0a60, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(9)]),
                Answer(0x0049_8030, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x144),
                Region(1, 4),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Bits(0x3031_0000)),
                Answer(0x0060_0950, &[Bits(1)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(9)]),
                Answer(0x0049_8030, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3000_0000)]),
                Region(0, 0x144),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Bits(0x3000_0000)),
                Answer(0x0060_0950, &[Bits(1), Zero]),
                Answer(0x004e_af60, &[Sample(6), Bits(1)]),
                Answer(0x0095_0a60, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(9)]),
                Answer(0x0049_8030, &[Sample(10)]),
                Answer(0x005c_4210, &[Sample(12), Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3000_0000)]),
                Region(0, 0x144),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Bits(0x3000_0000)),
                Answer(0x0060_0950, &[Bits(1), Bits(1)]),
                Answer(0x004e_af60, &[Sample(6), Bits(1)]),
                Answer(0x0095_0a60, &[Bits(1), Zero]),
                Answer(0x005f_f160, &[Sample(9)]),
                Answer(0x0049_8030, &[Sample(10)]),
                Answer(0x005c_4210, &[Sample(12), Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3000_0000)]),
                Region(0, 0x144),
                Set32(Global(0x011c_b6a0), Sample(2)),
                Set32(Global(0x011d_ea3c), Bits(0x3000_0000)),
                Answer(0x0060_0950, &[Bits(1), Bits(1)]),
                Answer(0x004e_af60, &[Sample(6), Bits(1)]),
                Answer(0x0095_0a60, &[Bits(1), Bits(1)]),
                Answer(0x005f_f160, &[Sample(9), Sample(15)]),
                Answer(0x0049_8030, &[Sample(10), Sample(16)]),
                Answer(0x005c_4210, &[Sample(12), Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_test_reference_call_paths() {
    Diff::new(
        entry!(0x0092_2960, process_tasks::middlehighprocess_test_reference_call(u32, u32) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x820)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x800)),
                Answer(0x0040_77c0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x800)),
                Answer(0x0040_77c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Bits(0x40)]),
                Answer(0x0088_59e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0057_85e0, &[Bits(1)]),
                Answer(0x0057_5ca0, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0057_5ca0, &[Bits(1), Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Bits(0x80)]),
                Answer(0x0057_85e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Set8(Global(0x011e_040c), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Bits(0x80)]),
                Answer(0x0057_85e0, &[Bits(0x20)]),
                Answer(0x0057_5ca0, &[Bits(1), Bits(1)]),
                Answer(0x0050_9420, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Set8(Global(0x011e_040c), Bits(1)),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0057_5ca0, &[Bits(1), Bits(1)]),
                Answer(0x0050_93f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
                Set8(Global(0x011e_040c), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x1a0, &[Zero]),
                Answer(0x005f_65d0, &[Zero]),
                Answer(0x0056_8680, &[Bits(1)]),
                Answer(0x0056_8260, &[Bits(0x40)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0057_5ca0, &[Bits(1), Bits(1)]),
                Answer(0x0050_9420, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_initialize_globals_paths() {
    Diff::new(entry!(
        0x0095_e900,
        process_tasks::playercharacter_initialize_globals()
    ))
    .family_with_doubles(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 0x75c),
                Set32(Global(0x011d_ea3c), At(0)),
                Set32(Member(0, 0x758), Zero),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x75c),
                Set32(Global(0x011d_ea3c), At(0)),
                Set32(Member(0, 0x758), Bits(0x20)),
                Answer(0x0070_3fa0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x75c),
                Region(3, 4),
                Set32(Global(0x011d_ea3c), At(0)),
                Set32(Member(0, 0x758), Bits(0x20)),
                Set32(Member(0, 0x68), At(3)),
                Answer(0x0070_3fa0, &[Bits(2)]),
                Slot(3, 0x148, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x75c),
                Region(3, 4),
                Region(4, 0xc),
                Set32(Global(0x011d_ea3c), At(0)),
                Set32(Member(0, 0x758), Bits(0x20)),
                Set32(Member(0, 0x68), At(3)),
                Answer(0x0070_3fa0, &[Bits(2)]),
                Slot(3, 0x148, &[At(4)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x75c),
                Region(3, 4),
                Region(4, 0xc),
                Set32(Global(0x011d_ea3c), At(0)),
                Set32(Member(0, 0x758), Bits(0x20)),
                Set32(Member(0, 0x68), At(3)),
                Answer(0x0070_3fa0, &[Bits(2)]),
                Slot(3, 0x148, &[At(4)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x005f_5950, &[Sample(7), Sample(8)]),
                Answer(0x004b_dd20, &[Sample(9)]),
                Slot(0, 0x17c, &[Sample(10)]),
                Answer(0x0070_4af0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_sound_handle_is_valid_paths() {
    Diff::new(entry!(
        0x0096_2030,
        process_tasks::playercharacter_invoke_sound_handle_is_valid(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(4, 0xc),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x00ad_88f0, &[Sample(3)]),
                Slot(0, 0x1f4, &[At(4)]),
                Answer(0x00ad_8b60, &[Sample(8)]),
                Slot(0, 0x1d0, &[Sample(9)]),
                Answer(0x00ad_8f20, &[Sample(10)]),
                Answer(0x00ad_8830, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0040_dee0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Region(12, 0x10),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0040_dee0, &[At(12)]),
                Answer(0x0093_3150, &[Sample(14)]),
                Answer(0x0041_8900, &[Sample(15)]),
                Answer(0x0048_3710, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn query_level_begin_paths() {
    Diff::new(entry!(0x0096_bc50, process_tasks::query_level_begin(Ptr) -> u32))
        .family_with_doubles(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_e0f0, &[Zero]),
                    Answer(0x005b_e5c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Region(6, 4),
                    Answer(0x005d_e0f0, &[Bits(0x8000_0000)]),
                    Answer(
                        0x005b_e5c0,
                        &[Bits(0xc000_0000), Bits(0x8000_0003), Bits(3)],
                    ),
                    Answer(0x0096_8670, &[At(3), At(6)]),
                    Slot(3, 0x100, &[Zero]),
                    Slot(6, 0x100, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(6, 4),
                    Answer(0x005d_e0f0, &[Bits(0x8000_0000)]),
                    Answer(
                        0x005b_e5c0,
                        &[Bits(0xc000_0000), Bits(0x8000_0003), Bits(3)],
                    ),
                    Answer(0x0096_8670, &[Zero, At(6)]),
                    Slot(6, 0x100, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(6, 4),
                    Answer(0x005d_e0f0, &[Bits(0x8000_0000)]),
                    Answer(
                        0x005b_e5c0,
                        &[Bits(0xc000_0000), Bits(0x8000_0003), Bits(3)],
                    ),
                    Answer(0x0096_8670, &[Zero, At(6)]),
                    Slot(6, 0x100, &[Bits(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_action_move_check_location_identical_paths() {
    Diff::new(
        entry!(0x0097_bd20, process_tasks::combat_action_move_check_location_identical(u32, u32) -> bool),
    )
    .goes_by_address(&[0x0097_be80]).with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x004f_d3e0, &[Zero])],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x004f_d3e0, &[Bits(0x8000_0000)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(1)]),
                Answer(0x0082_5c00, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x004f_d3e0, &[Bits(0x8000_0000)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero]),
                Slot(2, 0x34, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Region(12, 12), Answer(0x0068_15c0, &[At(12)]),
                Answer(0x0097_b940, &[Sample(13)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0097_be60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Bits(1)]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x0044_edb0, &[Bits(1), Zero]),
                Answer(0x009e_32d0, &[Zero]),
                Answer(0x0097_be60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x0044_edb0, &[Bits(1), Bits(1)]),
                Answer(0x009e_32d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Region(12, 12), Answer(0x0068_15c0, &[At(12)]),
                Answer(0x0097_b940, &[Sample(13)]),
                Answer(0x0043_9090, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero]),
                Slot(2, 0x34, &[Bits(6)]),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x0044_edb0, &[Zero]),
                Region(12, 12), Answer(0x0068_15c0, &[At(12)]),
                Answer(0x0097_b940, &[Sample(13)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0097_be60, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero]),
                Slot(2, 0x34, &[Bits(4)]),
                Answer(0x0097_be60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Zero, Zero]),
                Slot(2, 0x34, &[Bits(4)]),
                Answer(0x0097_be60, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(2, 4),
                Answer(0x004f_d3e0, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0077_8970, &[Bits(0x8000_0000)]),
                Answer(0x0082_5c00, &[Zero, Bits(1), Zero]),
                Slot(2, 0x34, &[Bits(4)]),
                Answer(0x0097_be60, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_controller_check_has_equip_paths() {
    Diff::new(
        entry!(0x0097_f310, process_tasks::combat_controller_check_has_equip(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x0089_7910, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0089_7910, &[Bits(0x8000)]),
                Slot(0, 0x1e4, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0089_7910, &[Bits(0x8000)]),
                Slot(0, 0x1e4, &[Bits(1)]),
                Answer(0x0049_7280, &[Sample(4)]),
                Answer(0x0049_c390, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_test_b_stop_combat_paths() {
    Diff::new(entry!(0x0098_1450, process_tasks::combatcontroller_test_b_stop_combat(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x126),
                    Set8(Member(0, 0x125), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x127),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x127),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Zero),
                    Answer(0x005a_4320, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x127),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Zero),
                    Answer(0x005a_4320, &[Zero]),
                    Answer(0x0098_1300, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x127),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Zero),
                    Set32(Member(0, 0xbc), Zero),
                    Answer(0x005a_4320, &[Zero]),
                    Answer(0x0098_1300, &[Zero]),
                    Answer(0x008a_7570, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x126),
                    Region(6, 0x6c),
                    Region(8, 4),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Zero),
                    Set32(Member(0, 0xbc), At(6)),
                    Set32(Member(6, 0x68), At(8)),
                    Answer(0x005a_4320, &[Zero]),
                    Answer(0x0098_1300, &[Zero]),
                    Answer(0x008a_7570, &[Bits(u32::MAX)]),
                    Slot(8, 0x20c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x127),
                    Region(6, 0x6c),
                    Region(8, 4),
                    Set8(Member(0, 0x125), Zero),
                    Set32(Member(0, 0xc0), Zero),
                    Set32(Member(0, 0xbc), At(6)),
                    Set32(Member(6, 0x68), At(8)),
                    Answer(0x005a_4320, &[Zero]),
                    Answer(0x0098_1300, &[Zero]),
                    Answer(0x008a_7570, &[Bits(u32::MAX)]),
                    Slot(8, 0x20c, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_allocator_deallocate_paths() {
    Diff::new(entry!(
        0x0084_4520,
        process_tasks::update_allocator_deallocate(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x10),
            Answer(0x0084_4560, &[Sample(2)]),
            Answer(0x006b_8310, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn initialize_count_paths() {
    Diff::new(entry!(0x0087_d600, process_tasks::initialize_count(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x16c), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ailineartaskthreadmanager_release_paths() {
    Diff::new(entry!(
        0x008c_74b0,
        process_tasks::ailineartaskthreadmanager_release(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x49),
            Answer(0x0044_2550, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_linear_task_thread_construct_paths() {
    Diff::new(entry!(0x008c_76a0, process_tasks::bs_linear_task_thread_construct(Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x49),
                Answer(0x00aa_6360, &[Sample(1)]),
                Answer(0x0078_d3b0, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_pointer_destruct_paths() {
    Diff::new(entry!(0x008d_6af0, process_tasks::ni_pointer_destruct(Ptr)))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0066_b0d0, &[Sample(2), Sample(3), Sample(4)]),
                Answer(0x0045_cec0, &[Sample(5), Sample(6), Sample(7)]),
                Answer(0x0087_2f30, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn detection_state_save_game_paths() {
    Diff::new(entry!(
        0x008d_7070,
        process_tasks::detection_state_save_game(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Answer(0x0086_5df0, &[Sample(3)]),
            Answer(
                0x0086_5e50,
                &[
                    Sample(5),
                    Sample(6),
                    Sample(7),
                    Sample(9),
                    Sample(10),
                    Sample(11),
                    Sample(12),
                    Sample(13),
                ],
            ),
            Answer(0x009a_5f90, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_char_controller_paths() {
    Diff::new(entry!(
        0x008d_84a0,
        process_tasks::middle_high_process_set_char_controller(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x006e_5cc0, &[Sample(2)]),
            Answer(0x0045_cec0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_remove_spoken_to_actor_paths() {
    Diff::new(entry!(
        0x008d_8c60,
        process_tasks::high_process_remove_spoken_to_actor(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x268),
            Answer(0x0090_5330, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_sound_handle_paths() {
    Diff::new(entry!(
        0x008d_8ea0,
        process_tasks::high_process_set_sound_handle(Ptr, u32, u32, u32, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x0041_8900, &[Sample(5)]),
            Answer(0x0048_3710, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_construct_paths() {
    Diff::new(entry!(0x008e_5100, process_tasks::highprocess_construct(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0126_825c), Sample(4)),
                Answer(0x0056_e690, &[Sample(2)]),
                Answer(0x004a_3e00, &[Sample(5)]),
                Answer(0x0056_e810, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn ni_point3_initialize_paths() {
    Diff::new(entry!(0x008e_5620, process_tasks::ni_point3_initialize(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(3, 0xc),
                Region(1, 0xc),
                Answer(0x008e_5670, &[Sample(2)]),
                Answer(0x0045_8620, &[At(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_add_talkedto_actor_paths() {
    Diff::new(entry!(
        0x008e_d400,
        process_tasks::high_process_add_talkedto_actor(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x268),
            Answer(0x005a_e3d0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn start_combat_states_construct_paths() {
    Diff::new(entry!(0x008f_6120, process_tasks::start_combat_states_construct(Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn detection_event_construct_paths() {
    Diff::new(entry!(0x008f_db10, process_tasks::detection_event_construct(Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011f_426c), Sample(3)),
                Set32(Global(0x011f_4270), Sample(5)),
                Set32(Global(0x011f_4274), Sample(7)),
                Set32(Global(0x0108_7820), Sample(9)),
                Answer(0x0043_00a0, &[Sample(1)]),
                Answer(0x0043_5de0, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_clear_all_head_track_targets_paths() {
    Diff::new(entry!(
        0x0090_1310,
        process_tasks::high_process_clear_all_head_track_targets(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x416),
            Answer(0x0090_14d0, &[Sample(13)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_simple_array_pathing_avoid_node_add_paths() {
    Diff::new(
        entry!(0x0090_5450, process_tasks::bs_simple_array_pathing_avoid_node_add(Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 8),
            Region(1, 0x24),
            Region(3, 0x34),
            Set32(Member(0, 4), At(3)),
            Answer(0x0090_5a10, &[Bits(0x238e_38e4)]),
            Answer(0x006e_3c90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn lock_free_map_update_lock_paths() {
    Diff::new(entry!(0x0090_6320, process_tasks::lock_free_map_update_lock(u32, u32, u32) -> u8))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_fbf0, &[Sample(3)]),
                Answer(0x0044_9f80, &[Sample(4)]),
                Answer(0x0090_66d0, &[Sample(5)]),
                Answer(0x0040_fba0, &[Sample(6)]),
                Answer(0x0044_cbf0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x0090_6dc0, process_tasks::construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb1),
                Set32(Global(0x0101_2054), Sample(10)),
                Answer(0x008d_0270, &[Sample(1)]),
                Answer(0x0090_6f60, &[Sample(3)]),
                Answer(0x0096_a2d0, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
                Answer(0x0093_7000, &[Sample(9)]),
                Answer(0x008d_03a0, &[Sample(12)]),
                Answer(0x0090_6f80, &[Sample(25)]),
                Answer(0x0061_cc40, &[Sample(31)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn middlehighprocess_initialize_offset_paths() {
    Diff::new(entry!(
        0x0092_1e00,
        process_tasks::middlehighprocess_initialize_offset(u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Set32(Global(0x011f_426c), Sample(1)),
            Set32(Global(0x011f_4270), Sample(3)),
            Set32(Global(0x011f_4274), Sample(5)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_set_offset_paths() {
    Diff::new(entry!(
        0x0092_2650,
        process_tasks::middlehighprocess_set_offset(u32, u32, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x90)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_initialize_step_paths() {
    Diff::new(entry!(0x0094_df30, process_tasks::playercharacter_initialize_step(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x7ac), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatactions_get_offset_paths() {
    Diff::new(entry!(0x0097_be80, process_tasks::combatactions_get_offset(Ptr, u32) -> u32))
        .family_with_doubles(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x20), Region(1, 0xc)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn get_count_paths() {
    Diff::new(entry!(0x0097_ee60, process_tasks::get_count(Ptr, Ptr) -> u32))
        .family_with_doubles(&AI)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0097_f240,
        process_tasks::update_frame_bytes(Ptr, f32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xe4),
            Answer(0x0043_5de0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn clear_offset_paths() {
    Diff::new(entry!(0x0098_2b50, process_tasks::clear_offset(Ptr)))
        .family_with_doubles(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 6)]], false)
        .run()
        .assert_same();
}

#[test]
fn initialize_globals_paths() {
    Diff::new(entry!(0x0098_4a50, process_tasks::initialize_globals()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_17a0), Sample(1)),
                Set32(Global(0x011f_17a4), Sample(3)),
                Set32(Global(0x011f_17a8), Sample(5)),
                Set32(Global(0x011f_17ac), Sample(7)),
                Set32(Global(0x011f_17b0), Sample(9)),
                Set32(Global(0x011f_17b4), Sample(11)),
                Set32(Global(0x011f_17b8), Sample(13)),
                Set32(Global(0x011f_17bc), Sample(15)),
                Set32(Global(0x011f_17c0), Sample(17)),
                Set32(Global(0x011f_17c4), Sample(19)),
                Set32(Global(0x011f_17c8), Sample(21)),
                Set32(Global(0x011f_17cc), Sample(23)),
                Set32(Global(0x011f_17d0), Sample(25)),
                Set32(Global(0x011f_17d4), Sample(27)),
                Set32(Global(0x011f_17d8), Sample(29)),
                Set32(Global(0x011f_17dc), Sample(31)),
                Answer(
                    0x0098_4490,
                    &[
                        Sample(0),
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
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bs_simple_array_set_reserved_size_paths() {
    Diff::new(entry!(
        0x0084_b5c0,
        process_tasks::bs_simple_array_set_reserved_size(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_a849)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_a849)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_a849)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_aa49)),
                Set32(Member(0, 8), Bits(0x8020_3094)),
                Answer(0x0072_ba80, &[Sample(5)]),
                Answer(0x0042_fc00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_a849)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_aa49)),
                Set32(Member(0, 8), Bits(0x8020_3094)),
                Answer(0x0042_fc00, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_linear_task_thread_manager_add_thread_paths() {
    Diff::new(entry!(
        0x008c_74d0,
        process_tasks::ai_linear_task_thread_manager_add_thread(Ptr, i32, u32, u32, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Bits(0x4000_0000),
                Sample(2),
                Sample(3),
                Bits(1),
                Sample(5),
            ])],
            &[
                Arguments(&[
                    At(0),
                    Bits(0xc000_0004),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Sample(5),
                ]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0xc000_0004),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Sample(5),
                ]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x008c_7630, &[Sample(8)]),
                Answer(0x00aa_6430, &[Sample(9)]),
                Answer(0x00aa_6550, &[Sample(10)]),
                Answer(0x00aa_6560, &[Sample(11)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0xc000_0004),
                    Sample(2),
                    Sample(3),
                    Bits(1),
                    Sample(5),
                ]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x00aa_6430, &[Sample(9)]),
                Answer(0x00aa_6550, &[Sample(10)]),
                Answer(0x00aa_6560, &[Sample(11)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0xc000_0004),
                    Sample(2),
                    Sample(3),
                    Zero,
                    Sample(5),
                ]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x00aa_6430, &[Sample(9)]),
                Answer(0x00aa_6550, &[Sample(10)]),
                Answer(0x00aa_6560, &[Sample(11)]),
                Answer(0x0040_6d00, &[Sample(12)]),
                Answer(0x00aa_6540, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_queue_enqueue_paths() {
    Diff::new(entry!(
        0x008c_9a80,
        process_tasks::ai_task_queue_enqueue(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Bits(0xda35_7c00)),
                Set32(Member(0, 0x44), Bits(0x25ca_8404)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(0x5a35_7c00)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Bits(0xda35_7c07)),
                Set32(Member(0, 0x44), Bits(0x25ca_8407)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_thread_manager_release_semaphores_paths() {
    Diff::new(entry!(
        0x008c_9f70,
        process_tasks::ai_task_thread_manager_release_semaphores(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x008c_9fb0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(2)),
                Answer(0x008c_9fb0, &[Sample(3), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_thread_manager_wake_threads_paths() {
    Diff::new(entry!(
        0x008c_9fd0,
        process_tasks::ai_task_thread_manager_wake_threads(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x008c_7490, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(2)),
                Answer(0x008c_7490, &[Sample(3), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn common_message_queue_destructor_paths() {
    Diff::new(entry!(
        0x008c_a480,
        process_tasks::common_message_queue_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x008c_8190, &[Sample(2)]),
                Answer(0x006e_c390, &[Zero]),
                Answer(0x008c_a500, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x008c_8190, &[Sample(2)]),
                Answer(0x006e_c390, &[Bits(1), Bits(1), Zero]),
                Answer(0x008c_a500, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn mobile_message_queue_do_try_pop_paths() {
    Diff::new(
        entry!(0x008c_a620, process_tasks::mobile_message_queue_do_try_pop(Ptr, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Set32(Member(0, 0xc), At(2)),
                Answer(0x008c_aa70, &[Sample(3)]),
                Answer(0x008c_a770, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn init_camera_shake_paths() {
    Diff::new(entry!(0x008d_1820, process_tasks::init_camera_shake()))
        .family_with_doubles(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_fecc), Sample(0)),
                    Set32(Global(0x011c_3b3c), Sample(3)),
                    Answer(0x0040_6d00, &[Sample(1)]),
                    Answer(0x0045_6a20, &[Bits(1)]),
                    Answer(0x0044_7080, &[Sample(4)]),
                    Answer(0x0043_8170, &[Sample(5)]),
                    Answer(0x00a5_b950, &[Sample(6)]),
                    Answer(0x0043_81b0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_fecc), Sample(0)),
                    Answer(0x0040_6d00, &[Sample(1)]),
                    Answer(0x0045_6a20, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn middle_high_process_clear_current_furniture_paths() {
    Diff::new(entry!(
        0x008d_8ba0,
        process_tasks::middle_high_process_clear_current_furniture(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
                Answer(0x0090_5330, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Bits(1)),
                Answer(0x0090_5330, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_clear_paths() {
    Diff::new(entry!(
        0x008d_a1a0,
        process_tasks::highprocess_clear(Ptr, Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e8),
                Answer(0x0043_fcd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e8),
                Answer(0x0043_fcd0, &[Bits(0x4000_0000)]),
                Answer(0x0057_1550, &[Sample(4)]),
                Answer(0x0057_1530, &[Bits(1)]),
                Answer(0x0043_b230, &[Bits(0x0100_0000)]),
                Answer(0x0045_bad0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e8),
                Answer(0x0043_fcd0, &[Bits(0x4000_0000)]),
                Answer(0x0057_1550, &[Sample(4)]),
                Answer(0x0057_1530, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e8),
                Answer(0x0043_fcd0, &[Bits(0x4000_0000)]),
                Answer(0x0057_1550, &[Sample(4)]),
                Answer(0x0057_1530, &[Bits(0x0800_0000)]),
                Answer(0x0043_b230, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2e8),
                Answer(0x0043_fcd0, &[Bits(0x4000_0000)]),
                Answer(0x0057_1550, &[Sample(4)]),
                Answer(0x0057_1530, &[Bits(0x0800_0000)]),
                Answer(0x0043_b230, &[Bits(0x2000_0000)]),
                Answer(0x0045_bad0, &[Zero, Bits(1)]),
                Answer(0x004a_8a90, &[Bits(0x2000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn highprocess_test_reference_flag_4000_paths() {
    Diff::new(
        entry!(0x008e_3ea0, process_tasks::highprocess_test_reference_flag_4000(Ptr) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x20)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_1170, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0056_8e50, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0056_8e50, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_current_process_anim_idle_loaded_paths() {
    Diff::new(entry!(
        0x008e_edf0,
        process_tasks::high_process_set_current_process_anim_idle_loaded(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x358),
                Set32(Member(0, 0x354), Zero),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0044_b070, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x358),
                Set32(Member(0, 0x354), Zero),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0044_b070, &[Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Zero]),
                Answer(0x006e_5cc0, &[Sample(3)]),
                Answer(0x0090_52e0, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(5)]),
                Answer(0x0044_b070, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x358),
                Set32(Member(0, 0x354), Bits(1)),
                Answer(0x0066_b0d0, &[Sample(8)]),
                Answer(0x0044_b070, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_stop_sound_handle_paths() {
    Diff::new(entry!(
        0x008f_f1b0,
        process_tasks::high_process_stop_sound_handle(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x2c00_2670), Bits(0x11aa_a708)]),
                Answer(0x00ad_8ce0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x2c00_2670), Bits(0x11aa_a708)]),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x00ad_8930, &[Zero]),
                Answer(0x00ad_8d10, &[Sample(5)]),
                Answer(0x0041_a250, &[Sample(6)]),
                Answer(0x0041_8900, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x2c00_2670), Bits(0x11aa_a708)]),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x00ad_8930, &[Bits(1)]),
                Answer(0x00ad_88f0, &[Sample(4)]),
                Answer(0x00ad_8d10, &[Sample(5)]),
                Answer(0x0041_a250, &[Sample(6)]),
                Answer(0x0041_8900, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_start_torch_sound_paths() {
    Diff::new(entry!(
        0x008f_f290,
        process_tasks::high_process_start_torch_sound(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ad_8ce0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0046_16c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0046_16c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Region(4, 0x10),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x00ad_8ce0, &[Zero]),
                Answer(0x0046_16c0, &[At(4)]),
                Answer(0x0093_3150, &[Sample(6)]),
                Answer(0x0041_8900, &[Sample(7)]),
                Answer(0x0048_3710, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_script_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_0f50,
        process_tasks::high_process_set_script_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x413),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x413)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_combat_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_0fa0,
        process_tasks::high_process_set_combat_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x414),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x414)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_dialog_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_1050,
        process_tasks::high_process_set_dialog_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x415),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x415)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_set_use_weapon_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_10a0,
        process_tasks::high_process_set_use_weapon_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x416),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x416)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_remove_head_track_target_paths() {
    Diff::new(entry!(
        0x0090_1390,
        process_tasks::high_process_remove_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(1)]),
            Region(0, 0x412),
            Set32(Member(0, 0x3f8), Zero),
            Set32(Member(0, 0x3fc), Bits(1)),
            Set32(Member(0, 0x400), Zero),
            Set32(Member(0, 0x404), Zero),
            Set32(Member(0, 0x408), Zero),
            Set32(Member(0, 0x40c), Zero),
            Answer(0x0090_14d0, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bst_common_ll_message_queue_actor_pathing_message_destructor_paths() {
    Diff::new(entry!(
        0x0090_55c0,
        process_tasks::bst_common_ll_message_queue_actor_pathing_message_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x006e_9bd0, &[Sample(2)]),
                Answer(0x006e_c390, &[Zero]),
                Answer(0x0080_0190, &[Sample(6)]),
                Answer(0x0090_5650, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x006e_9bd0, &[Sample(2)]),
                Answer(0x006e_c390, &[Bits(1), Bits(1), Zero]),
                Answer(0x0080_0190, &[Sample(6)]),
                Answer(0x0090_5650, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bst_common_ll_message_queue_actor_pathing_message_do_try_pop_paths() {
    Diff::new(entry!(0x0090_5770, process_tasks::bst_common_ll_message_queue_actor_pathing_message_do_try_pop(Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Region(2,0xc), Set32(Member(0,0xc),At(2)), Answer(0x006e_9c60, &[Sample(3)]), Answer(0x0090_59c0, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn ni_pointer_update_iterator_at_end_paths() {
    Diff::new(entry!(
        0x0090_5e50,
        process_tasks::ni_pointer_update_iterator_at_end(Ptr)
    ))
    .goes_by_address(&[0x0044_ac40])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0090_6690, &[Sample(1)]),
                Answer(0x006e_bde0, &[Bits(1)]),
                Answer(0x0090_6110, &[Sample(16)]),
                Answer(0x0090_64e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0090_6690, &[Sample(1)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(3), Sample(10)]),
                Answer(0x0090_6570, &[Zero, Zero]),
                Answer(0x0044_cbf0, &[Sample(8), Sample(14)]),
                Answer(0x0090_6110, &[Sample(16)]),
                Answer(0x0090_64e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0120_2d98), Sample(6)),
                Answer(0x0090_6690, &[Sample(1)]),
                Answer(0x006e_bde0, &[Zero, Zero, Bits(1)]),
                Answer(0x0052_8cb0, &[Sample(3), Sample(10)]),
                Answer(0x0090_6570, &[Bits(0x80), Zero]),
                Answer(0x0090_60f0, &[Sample(5)]),
                Answer(0x0044_ac40, &[Sample(7)]),
                Answer(0x0044_cbf0, &[Sample(8), Sample(14)]),
                Answer(0x0090_6110, &[Sample(16)]),
                Answer(0x0090_64e0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_furniture_paths() {
    Diff::new(entry!(
        0x0091_5e50,
        process_tasks::middle_high_process_set_furniture(Ptr, u32, u8, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero, Sample(2), Zero]), Region(0, 0x145)],
            &[
                Arguments(&[At(0), Zero, Sample(2), At(3)]),
                Region(0, 0x157),
                Region(3, 0xf),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2), At(3)]),
                Region(0, 0x157),
                Region(3, 0xf),
                Set32(Global(0x011d_df38), Sample(16)),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0056_8150, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2), At(3)]),
                Region(0, 0x157),
                Region(3, 0xf),
                Set32(Global(0x011d_df38), Sample(16)),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_invoke_controller_get_proxy_paths() {
    Diff::new(entry!(
        0x0092_6980,
        process_tasks::middlehighprocess_invoke_controller_get_proxy(u32, u32)
    ))
    .family_with_doubles(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x004a_3e00, &[Sample(3)]),
                Answer(0x00ca_c960, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_update_actor_value_info_paths() {
    Diff::new(entry!(
        0x0093_7380,
        process_tasks::modifierlist_update_actor_value_info(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(3, 0x48),
                Set32(Member(3, 0x44), Zero),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x0066_e920, &[At(3)]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x0066_e920, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Region(3, 0x48),
                Set32(Member(3, 0x44), Bits(1)),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x0066_e920, &[At(3)]),
                Answer(0x0093_7280, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_update_actor_value_info_2_paths() {
    Diff::new(entry!(
        0x0093_7400,
        process_tasks::modifierlist_update_actor_value_info_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x0066_e920, &[Zero]),
                Answer(0x0090_5330, &[Sample(8)]),
                Answer(0x0040_1030, &[Sample(9)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Region(3, 0x48),
                Set32(Member(3, 0x44), Zero),
                Answer(0x0093_73f0, &[Sample(2)]),
                Answer(0x0066_e920, &[At(3)]),
                Answer(0x0090_5330, &[Sample(8)]),
                Answer(0x0040_1030, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(3, 0x48),
                Region(0, 0x10),
                Set32(Member(3, 0x44), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x0093_73f0, &[Sample(2), Sample(6)]),
                Answer(0x0066_e920, &[At(3)]),
                Answer(0x0093_8060, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifier_list_load_game_ov2_paths() {
    Diff::new(entry!(
        0x0093_7c60,
        process_tasks::modifier_list_load_game_ov2(Ptr, u32)
    ))
    .goes_by_address(&[0x0093_7380])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0086_4a60, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x0093_7d30, &[Sample(4), Sample(9)]),
                Answer(0x0086_4980, &[Sample(5), Sample(6), Sample(10), Sample(11)]),
                Answer(0x0093_73f0, &[Sample(7), Sample(12)]),
                Answer(0x0066_e920, &[Zero, Zero]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0086_4a60, &[Bits(2)]),
                Answer(0x0040_1000, &[Bits(1), Zero]),
                Answer(0x0093_7d30, &[Sample(4)]),
                Answer(0x0086_4980, &[Sample(5), Sample(6), Sample(10), Sample(11)]),
                Answer(0x0093_73f0, &[Sample(7), Sample(12)]),
                Answer(0x0066_e920, &[Zero, Zero]),
                Answer(0x005a_e3d0, &[Sample(7), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_address_of_b_ai_controlled_from_pos_paths() {
    Diff::new(entry!(0x0093_a740, process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(Ptr) -> bool)).family_with_doubles(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x79a), Set8(Member(0,0x799),Bits(1))], &[Arguments(&[At(0)]), Region(0,0x79c), Set8(Member(0,0x799),Zero), Set8(Member(0,0x798),Zero), Set8(Member(0,0x79a),Zero)]], false).run().assert_same();
}

#[test]
fn build_inv_string_callback_paths() {
    Diff::new(entry!(0x0094_ec90, process_tasks::build_inv_string_callback(Ptr, Ptr) -> bool))
        .family_with_doubles(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0xc),
                    Region(3, 0x10),
                    Set32(Member(0, 8), At(3)),
                    Answer(0x004b_ddd0, &[Bits(1)]),
                    Answer(0x004b_e2d0, &[Sample(5)]),
                    Answer(0x0040_6d00, &[Sample(7)]),
                    Answer(0x0040_4820, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0xc),
                    Region(3, 0x10),
                    Set32(Member(0, 8), At(3)),
                    Answer(0x004b_ddd0, &[Zero]),
                    Answer(0x004b_e2d0, &[Sample(5)]),
                    Answer(0x0040_6d00, &[Sample(7)]),
                    Answer(0x0040_4820, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn player_character_stop_vanity_mode_paths() {
    Diff::new(entry!(
        0x0095_00a0,
        process_tasks::player_character_stop_vanity_mode(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set8(Global(0x011e_07b9), Bits(1)),
                Set32(Global(0x011e_07bc), Sample(2)),
                Set32(Global(0x011e_0b5c), Sample(3)),
                Set8(Global(0x011e_07b8), Sample(4)),
                Set8(Global(0x011e_07c3), Sample(6)),
                Set8(Global(0x011e_07c1), Sample(7)),
                Set32(Global(0x011e_07c8), Sample(8)),
                Set32(Global(0x011e_07c4), Sample(9)),
                Set32(Global(0x011e_0b58), Sample(10)),
                Set32(Global(0x011e_0b60), Sample(11)),
                Set32(Global(0x011e_07dc), Sample(12)),
                Answer(0x0077_1700, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set8(Global(0x011e_07b9), Zero),
                Set8(Global(0x011e_07b8), Sample(4)),
                Set8(Global(0x011e_07c3), Sample(6)),
                Set8(Global(0x011e_07c1), Sample(7)),
                Set32(Global(0x011e_07c8), Sample(8)),
                Set32(Global(0x011e_07c4), Sample(9)),
                Set32(Global(0x011e_0b58), Sample(10)),
                Set32(Global(0x011e_0b60), Sample(11)),
                Set32(Global(0x011e_07dc), Sample(12)),
                Answer(0x0077_1700, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_force_temp_1st_person_paths() {
    Diff::new(
        entry!(0x0095_0460, process_tasks::player_character_force_temp_1st_person(Ptr, u8) -> bool),
    )
    .goes_by_address(&[0x0095_00a0])
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x650),
                Set8(Member(0, 0x64a), Zero),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Sample(10), Sample(12)]),
                Answer(0x0045_6610, &[Zero]),
                Answer(0x0045_0f90, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x651),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Sample(7)]),
                Answer(0x0045_6610, &[Zero]),
                Answer(0x0095_0110, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x650),
                Set8(Member(0, 0x64a), Zero),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x008b_bc10, &[Bits(1)]),
                Answer(0x008b_b650, &[Sample(5)]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Sample(10), Sample(12)]),
                Answer(0x0045_6610, &[Zero]),
                Answer(0x0045_0f90, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x650),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Sample(7)]),
                Answer(0x0045_6610, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x651),
                Set8(Member(0, 0x64a), Bits(1)),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0110, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x650),
                Set8(Member(0, 0x64a), Zero),
                Set8(Global(0x011e_07b9), Zero),
                Set32(Global(0x011e_07c4), Sample(2)),
                Set32(Global(0x011e_0b58), Sample(3)),
                Answer(0x0077_1700, &[Sample(2)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0089_4cc0, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Sample(10)]),
                Answer(0x0045_6610, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_build_path_to_target_paths() {
    Diff::new(entry!(
        0x0095_2d60,
        process_tasks::player_character_build_path_to_target(Ptr, u32, u32, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Sample(2), Sample(3)])],
            &[Arguments(&[Sample(0), Bits(1), Zero, Sample(3)])],
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1), Sample(3)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x006d_cd70, &[Sample(5), Sample(6)]),
                Answer(0x006f_48b0, &[Sample(7)]),
                Answer(0x0050_2670, &[Sample(8)]),
                Answer(0x006f_4990, &[Sample(9), Sample(11)]),
                Answer(0x006d_4f70, &[Zero]),
                Answer(0x006f_4930, &[Sample(12)]),
                Answer(0x004f_f7e0, &[Sample(13), Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1), Sample(3)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x006d_cd70, &[Sample(5), Sample(6)]),
                Answer(0x006f_48b0, &[Sample(7)]),
                Answer(0x0050_2670, &[Sample(8)]),
                Answer(0x006f_4990, &[Sample(9)]),
                Answer(0x006d_4f70, &[Bits(1)]),
                Answer(0x006f_4930, &[Sample(12)]),
                Answer(0x004f_f7e0, &[Sample(13), Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_node_camera_1st_slot_paths() {
    Diff::new(
        entry!(0x0095_2ff0, process_tasks::playercharacter_update_node_camera_1st_slot(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x64b),
                Set32(Global(0x011e_07d0), Zero),
                Set8(Member(0, 0x64a), Zero),
                Answer(0x008a_2fa0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x64b),
                Set32(Global(0x011e_07d0), Zero),
                Set8(Member(0, 0x64a), Bits(1)),
                Answer(0x008a_2fa0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x64b),
                Region(4, 0xc),
                Region(1, 0xc),
                Set32(Global(0x011e_07d0), Bits(0x8000_0000)),
                Set8(Member(0, 0x64a), Zero),
                Answer(0x0045_bb80, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_b3rd_person_paths() {
    Diff::new(entry!(
        0x0095_8ec0,
        process_tasks::playercharacter_invoke_b3rd_person(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x660),
                Set8(Member(0, 0x64d), Bits(1)),
                Set32(Member(0, 0x638), Zero),
                Answer(0x008a_a9a0, &[Sample(3)]),
                Answer(0x0095_0bb0, &[Bits(1)]),
                Answer(0x0095_0110, &[Sample(6)]),
                Answer(0x0095_0340, &[Sample(8)]),
                Answer(0x0080_6130, &[Sample(10)]),
                Answer(0x0080_cec0, &[Sample(15)]),
                Answer(0x0082_5990, &[Sample(16)]),
                Answer(0x0094_7c90, &[Sample(17)]),
                Answer(0x0095_0610, &[Sample(19)]),
                Answer(0x008d_0600, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x660),
                Set32(Member(0, 0x638), Zero),
                Answer(0x008a_a9a0, &[Sample(3)]),
                Answer(0x0095_0bb0, &[Zero]),
                Answer(0x0080_6130, &[Sample(10)]),
                Answer(0x0080_cec0, &[Sample(15)]),
                Answer(0x0082_5990, &[Sample(16)]),
                Answer(0x0094_7c90, &[Sample(17)]),
                Answer(0x0095_0610, &[Sample(19)]),
                Answer(0x008d_0600, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x660),
                Set8(Member(0, 0x64d), Zero),
                Set32(Member(0, 0x638), Zero),
                Answer(0x008a_a9a0, &[Sample(3)]),
                Answer(0x0095_0bb0, &[Bits(0x8000_0000)]),
                Answer(0x0095_0110, &[Sample(6)]),
                Answer(0x0080_6130, &[Sample(10)]),
                Answer(0x0080_cec0, &[Sample(15)]),
                Answer(0x0082_5990, &[Sample(16)]),
                Answer(0x0094_7c90, &[Sample(17)]),
                Answer(0x0095_0610, &[Sample(19)]),
                Answer(0x008d_0600, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x660),
                Set8(Member(0, 0x64d), Zero),
                Set32(Member(0, 0x638), Bits(0x8000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Answer(0x008a_a9a0, &[Sample(3)]),
                Answer(0x0095_0bb0, &[Bits(0x8000_0000)]),
                Answer(0x0095_0110, &[Sample(6)]),
                Answer(0x0080_6130, &[Sample(10)]),
                Answer(0x0080_cec0, &[Sample(15)]),
                Answer(0x0082_5990, &[Sample(16)]),
                Answer(0x0094_7c90, &[Sample(17)]),
                Answer(0x0095_0610, &[Sample(19)]),
                Answer(0x008d_0600, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x660),
                Set8(Member(0, 0x64d), Zero),
                Set32(Member(0, 0x638), Bits(0x8000_0000)),
                Set32(Member(0, 0x63c), Bits(0x8000_0003)),
                Answer(0x008a_a9a0, &[Sample(3)]),
                Answer(0x0095_0bb0, &[Bits(0x8000_0000)]),
                Answer(0x0095_0110, &[Sample(6)]),
                Answer(0x0080_6130, &[Sample(10)]),
                Answer(0x0095_f930, &[Sample(14)]),
                Answer(0x0080_cec0, &[Sample(15)]),
                Answer(0x0082_5990, &[Sample(16)]),
                Answer(0x0094_7c90, &[Sample(17)]),
                Answer(0x0095_0610, &[Sample(19)]),
                Answer(0x008d_0600, &[Sample(20)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_death_menu_paths() {
    Diff::new(entry!(
        0x0096_1d50,
        process_tasks::player_character_death_menu()
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set8(Global(0x011e_07c0), Sample(0)),
                Set32(Global(0x011d_e134), Sample(2)),
                Answer(0x0070_3fa0, &[Bits(1)]),
                Answer(0x0085_12f0, &[Sample(3)]),
            ],
            &[
                Arguments(&[]),
                Set8(Global(0x011e_07c0), Sample(0)),
                Answer(0x0070_3fa0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[]),
                Set8(Global(0x011e_07c0), Sample(0)),
                Answer(0x0070_3fa0, &[Bits(2)]),
                Answer(0x007d_0a70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_reset_magic_cast_sound_paths() {
    Diff::new(entry!(
        0x0096_1f90,
        process_tasks::player_character_reset_magic_cast_sound(Ptr)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x7f8),
                Answer(0x00ad_8ce0, &[Bits(1)]),
                Answer(0x0041_a250, &[Sample(2)]),
                Answer(0x0041_8900, &[Sample(3)]),
                Answer(0x0048_3710, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x00ad_8ce0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_smart_pointer_assign_paths() {
    Diff::new(entry!(
        0x0096_2490,
        process_tasks::playercharacter_invoke_smart_pointer_assign(Ptr, u32, u8)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1), Bits(1)]),
                Answer(0x0066_b0d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1), Zero]),
                Answer(0x0066_b0d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn processarray_invoke_element_count_paths() {
    Diff::new(entry!(
        0x0096_aca0,
        process_tasks::processarray_invoke_element_count(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0065_8930, &[Zero, Zero]),
                Answer(0x0096_ad30, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(
                    0x0065_8930,
                    &[
                        Bits(0x8000_0000),
                        Bits(0xc000_0000),
                        Bits(0x8000_0005),
                        Bits(3),
                    ],
                ),
                Answer(0x0096_ad30, &[Sample(3)]),
                Answer(0x0096_ae90, &[Sample(5), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_grenade_flush_target_execute_paths() {
    Diff::new(entry!(
        0x0097_b880,
        process_tasks::combat_action_attack_grenade_flush_target_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3), Sample(4)]),
                Answer(0x0077_8970, &[Sample(5)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0097_b960, &[Sample(7)]),
                Answer(0x0097_b940, &[Sample(8)]),
                Answer(0x009c_aee0, &[Sample(9)]),
                Answer(0x0098_0110, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3), Sample(4)]),
                Answer(0x0077_8970, &[Sample(5)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_flee_execute_paths() {
    Diff::new(entry!(
        0x0097_cdb0,
        process_tasks::combat_action_flee_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(6, 4),
                Answer(0x0058_6150, &[Sample(3), Sample(8)]),
                Answer(0x0097_ce70, &[Sample(4)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0040_3e20, &[At(6)]),
                Answer(0x0097_b050, &[Sample(9)]),
                Answer(0x009d_6030, &[Sample(10)]),
                Answer(0x0098_01b0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_ce70, &[Sample(4)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_01b0, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_activate_combat_item_execute_paths() {
    Diff::new(entry!(
        0x0097_cf10,
        process_tasks::combat_action_activate_combat_item_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_cfc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 8),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_cfc0, &[At(4)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009c_a5f0, &[Sample(8)]),
                Answer(0x0098_0110, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_cfc0, &[Bits(0x3434_0000)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_update_p_current_weapon_paths() {
    Diff::new(entry!(
        0x0097_f390,
        process_tasks::combatcontroller_update_p_current_weapon(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Answer(0x0098_0400, &[Bits(1)]),
                Answer(0x0044_edb0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Answer(0x0098_0400, &[Zero]),
                Answer(0x008a_1710, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_invoke_planner_plan_paths() {
    Diff::new(entry!(
        0x0097_fb80,
        process_tasks::combatcontroller_invoke_planner_plan(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0097_e330, &[Sample(1)]),
                Answer(0x0099_4bd0, &[Bits(1)]),
                Answer(0x0097_fc40, &[Sample(3)]),
                Answer(0x0097_e3e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0097_e330, &[Sample(1)]),
                Answer(0x0099_4bd0, &[Zero]),
                Answer(0x0097_e3e0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_update_b_force_sneak_paths() {
    Diff::new(entry!(
        0x0098_15f0,
        process_tasks::combatcontroller_update_b_force_sneak(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xcc),
                Set8(Member(0, 0xc7), Bits(1)),
                Answer(0x008b_39f0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xcc),
                Set8(Member(0, 0xc7), Zero),
                Answer(0x008b_3a80, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcovermap_test_array_at_paths() {
    Diff::new(entry!(0x0098_2df0, process_tasks::combatcovermap_test_array_at(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x4000_0000)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4000_0000)]),
                    Region(0, 0xc),
                    Region(3, 4),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(3, 0), Bits(1)),
                    Set32(Member(8, 0), Bits(1)),
                    Answer(0x0084_4160, &[At(3), At(8)]),
                    Answer(0x0097_ae90, &[Sample(5), Sample(10)]),
                    Answer(0x004f_b070, &[Sample(6), Sample(11)]),
                    Answer(0x0098_65b0, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0800_0000)]),
                    Region(0, 0xc),
                    Region(3, 4),
                    Region(8, 4),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(3, 0), Bits(5)),
                    Set32(Member(8, 0), Bits(0x0800_0000)),
                    Answer(0x0084_4160, &[At(3), At(8)]),
                    Answer(0x0097_ae90, &[Sample(5)]),
                    Answer(0x004f_b070, &[Sample(6)]),
                    Answer(0x0098_65b0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatcovermap_test_array_at_2_paths() {
    Diff::new(
        entry!(0x0098_2ff0, process_tasks::combatcovermap_test_array_at_2(Ptr, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x800), Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x800), Sample(2)]),
                Region(0, 0xc),
                Region(4, 4),
                Region(9, 4),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(4, 0), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x0084_4160, &[At(4), At(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x800), Sample(2)]),
                Region(0, 0x14),
                Region(4, 4),
                Set32(Member(0, 8), Bits(2)),
                Set32(Member(4, 0), Bits(0x800)),
                Answer(0x0084_4160, &[At(4)]),
                Answer(0x0098_2b90, &[Sample(6)]),
                Answer(0x0098_3720, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x800), Sample(2)]),
                Region(0, 0xc),
                Region(4, 4),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(4, 0), Bits(0x800)),
                Answer(0x0084_4160, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcovermap_test_lock_for_read_paths() {
    Diff::new(entry!(0x0098_35d0, process_tasks::combatcovermap_test_lock_for_read(Ptr, u32, u32, u32, f32, u32, u8, u8) -> bool))
    .family_with_doubles(&AI)
    .family(&LEAVES)
    .family(&engine_typed::main_unit::MAIN)
    .family(&engine_typed::pathing::PATHING)
    .family(&engine_typed::facegen::FACEGEN)
    .inputs(&[Input::Of(&[0,1,2])])
    .setup(|e,c|{
       let map=e.mem.alloc(0x30);
       let node=e.mem.alloc(0x50);
       let search=e.mem.alloc(8);
       let location=e.mem.alloc(0x20);
       let data=e.mem.alloc(8);
       let case=c.word(0);
       e.map(0x0101_6000,0x1000);
       e.mem.set_f64(0x0101_6ff0,1.5);
       e.mem.set_u32(location+4,data);
       e.mem.set_u32(location+8,u32::from(case==1));
       e.mem.set_u32(data,42);
       e.mem.set_u8(location+0x14,1);
       e.mem.set_u8(location+0x15,6);
       e.mem.set_u8(search+2,2);
       e.register_double(0x0085_3130,move|e,a|{
           if case!=0{e.mem.set_u32(a[2],location);}
           Ret{eax:u32::from(case!=0),..Ret::default()}
       });
       for addr in [0x00aa_5ff0,0x00aa_62c0,0x0098_2630]{
           e.register_double(addr,|_,_|Ret::default());
       }
       vec![map,99,node,42,1.0f32.to_bits(),search,0,0]
    })
    .goes_by_address(&[0x0085_3130])
    .goes_by_address(&[0x00aa_5ff0, 0x00aa_62c0])
.run().assert_same();
}

#[test]
fn read_global_paths() {
    Diff::new(entry!(0x0098_4a90, process_tasks::read_global()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_17a0), Zero),
                Set32(Global(0x011f_17a4), Zero),
                Set32(Global(0x011f_17a8), Zero),
                Set32(Global(0x011f_17ac), Zero),
                Set32(Global(0x011f_17b0), Zero),
                Set32(Global(0x011f_17b4), Zero),
                Set32(Global(0x011f_17b8), Zero),
                Set32(Global(0x011f_17bc), Zero),
                Set32(Global(0x011f_17c0), Zero),
                Set32(Global(0x011f_17c4), Zero),
                Set32(Global(0x011f_17c8), Zero),
                Set32(Global(0x011f_17cc), Zero),
                Set32(Global(0x011f_17d0), Zero),
                Set32(Global(0x011f_17d4), Bits(1)),
                Set32(Global(0x011f_17d8), Zero),
                Set32(Global(0x011f_17dc), Zero),
                Answer(0x0098_4af0, &[Sample(27)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combatgroup_update_record_paths() {
    Diff::new(entry!(
        0x0098_5930,
        process_tasks::combatgroup_update_record(Ptr, u32, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0048_39c0, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_manager_release_semaphore_paths() {
    Diff::new(entry!(
        0x008c_a2e0,
        process_tasks::ai_task_manager_release_semaphore(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0x14),
            Answer(0x008c_9fb0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_manager_signal_semaphore_paths() {
    Diff::new(entry!(
        0x008c_a330,
        process_tasks::ai_task_manager_signal_semaphore(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0x14),
            Answer(0x008c_7490, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_get_current_head_track_target_ov2_paths() {
    Diff::new(entry!(0x0090_1640, process_tasks::high_process_get_current_head_track_target_ov2(Ptr, u32) -> u32)).family_with_doubles(&AI).with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0,0x40c)]], false).run().assert_same();
}

#[test]
fn invoke_buffer_write_paths() {
    Diff::new(entry!(
        0x0098_2c20,
        process_tasks::invoke_buffer_write(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(
                0x0086_5e50,
                &[
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_buffer_read_paths() {
    Diff::new(entry!(
        0x0098_2ca0,
        process_tasks::invoke_buffer_read(Ptr, u32)
    ))
    .family_with_doubles(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(
                0x0086_4980,
                &[
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(7),
                ],
            ),
        ]],
        false,
    )
    .run()
    .assert_same();
}
