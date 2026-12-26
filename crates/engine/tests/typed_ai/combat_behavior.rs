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
        d.inputs(&[
            Input::Of(&PATHS[..paths.len()]),
            Input::Of(if float { FLOAT_BITS } else { SEEDS }),
        ])
        .setup(move |e, c| world(e, paths[c.word(0) as usize], c.word(1)))
    }
}

use engine_typed::ai::{combat_behavior, AI};

#[test]
fn bst_common_message_queue_actor_pathing_message_try_push_paths() {
    Diff::new(entry!(0x006e_c0d0, combat_behavior::bst_common_message_queue_actor_pathing_message_try_push(Ptr, Ptr) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x0043_b460, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Zero, Sample(4)]), Slot(0,0x14, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn bst_common_message_queue_actor_pathing_message_try_pop_paths() {
    Diff::new(entry!(0x006e_c390, combat_behavior::bst_common_message_queue_actor_pathing_message_try_pop(Ptr, Ptr) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x0043_b460, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Zero, Sample(4)]), Slot(0,0x18, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn ai_linear_task_thread_on_startup_paths() {
    Diff::new(entry!(
        0x008c_6ff0,
        combat_behavior::ai_linear_task_thread_on_startup(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 4),
            Region(9, 4),
            Region(0, 0x78),
            Set32(Global(0x011c_3f2c), Sample(13)),
            Answer(0x00cb_bfc0, &[At(1)]),
            Answer(0x008c_71b0, &[Sample(2)]),
            Slot(1, 0xc, &[Sample(3)]),
            Answer(0x00cb_b930, &[Sample(4)]),
            Answer(0x0044_edb0, &[Sample(5), Sample(7), At(9)]),
            Answer(0x0041_fd00, &[Sample(6)]),
            Answer(0x0098_4f60, &[Sample(8)]),
            Slot(9, 4, &[Sample(10)]),
            Answer(0x008c_70c0, &[Sample(12)]),
            Answer(0x0046_2ee0, &[Sample(14)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_linear_task_thread_on_shutdown_paths() {
    Diff::new(entry!(
        0x008c_7110,
        combat_behavior::ai_linear_task_thread_on_shutdown(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x78),
            Region(1, 4),
            Region(5, 4),
            Answer(0x0044_edb0, &[At(1)]),
            Slot(1, 8, &[Sample(3)]),
            Answer(0x00cb_b990, &[Sample(4)]),
            Answer(0x00cb_bfc0, &[At(5)]),
            Answer(0x008c_71b0, &[Sample(6)]),
            Slot(5, 0x10, &[Sample(7)]),
            Answer(0x008c_70c0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bs_player_distance_check_controller_update_paths() {
    Diff::new(entry!(
        0x008d_1670,
        combat_behavior::bs_player_distance_check_controller_update(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x4020_0000)),
                Answer(0x0050_8120, &[Bits(0x4000_0002)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0050_8120, &[Bits(0x4000_0002)]),
                Answer(0x009e_32d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Answer(0x0050_8120, &[Bits(0x4000_0002)]),
                Answer(0x009e_32d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x30),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Set32(Global(0x011d_ea3c), Bits(0x400)),
                Answer(0x0050_8120, &[Bits(0x4000_0002)]),
                Answer(0x009e_32d0, &[Bits(0x0200_0000)]),
                Answer(0x0065_3270, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x30),
                Region(6, 4),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Set32(Global(0x011d_ea3c), At(6)),
                Answer(0x0050_8120, &[Bits(0x4000_0002), Bits(0xbf80_1442)]),
                Answer(0x009e_32d0, &[Bits(0x0200_0000)]),
                Answer(0x0065_3270, &[Bits(0x0100_0000)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Slot(6, 0x1f4, &[Sample(10)]),
                Answer(0x0043_9ef0, &[Sample(11)]),
                Answer(0x0045_7990, &[Bits(0xff88_3000)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Region(6, 4),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x0400_0000)),
                Set32(Global(0x011d_ea3c), At(6)),
                Set32(Member(0, 0x38), Bits(0x00ff_3d00)),
                Answer(0x0050_8120, &[Bits(0x4000_0002), Bits(0x3f80_1442)]),
                Answer(0x009e_32d0, &[Bits(0x0200_0000)]),
                Answer(0x0065_3270, &[Bits(0x0100_0000)]),
                Answer(0x0045_bb80, &[Sample(9)]),
                Slot(6, 0x1f4, &[Sample(10)]),
                Answer(0x0043_9ef0, &[Sample(11)]),
                Answer(0x0045_7990, &[Bits(0x0008_2000)]),
                Answer(0x00ff_3d00, &[Sample(15)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn followerbarks_get_m_e_bark_type_paths() {
    Diff::new(entry!(0x008d_5e30, combat_behavior::followerbarks_get_m_e_bark_type(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(4)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0102_90b0), Zero),
                    Set32(Global(0x0102_90b4), Zero),
                    Set32(Global(0x0101_1588), Sample(9)),
                    Set32(Global(0x0101_158c), Sample(10)),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(5)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0102_90b0), Zero),
                    Set32(Global(0x0102_90b4), Zero),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Sample(11)]),
                    SlotAt(Member(1, 0xa4), 128, 4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(6)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(4)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3ff0_0000)),
                    Set32(Global(0x0102_90b0), Zero),
                    Set32(Global(0x0102_90b4), Bits(0x3ff0_0000)),
                    Set32(Global(0x0101_1588), Sample(9)),
                    Set32(Global(0x0101_158c), Sample(10)),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Bits(0x3f80_0000)]),
                    SlotAt(Member(1, 0xa4), 128, 4, &[Bits(0x3f80_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(4)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0102_90b0), Zero),
                    Set32(Global(0x0102_90b4), Zero),
                    Set32(Global(0x0101_1588), Sample(9)),
                    Set32(Global(0x0101_158c), Sample(10)),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 4, &[Bits(0x3f80_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(5)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Global(0x0102_90b0), Zero),
                    Set32(Global(0x0102_90b4), Zero),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Sample(11)]),
                    SlotAt(Member(1, 0xa4), 128, 4, &[Bits(0x3f80_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0xa8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Bits(6)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Bits(0x3f80_0000), Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_high_copy_paths() {
    Diff::new(entry!(
        0x008d_9fa0,
        combat_behavior::high_process_high_copy(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x45a),
                Region(1, 0x3d1),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x260), Zero),
                Answer(0x008d_a180, &[Sample(2)]),
                Slot(1, 0x78, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x45a),
                Region(1, 0x3d1),
                Region(12, 8),
                Region(16, 4),
                Set32(Member(1, 0x25c), At(12)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), At(16)),
                Set32(Member(16, 0), Zero),
                Set32(Member(1, 0x260), Zero),
                Answer(0x008d_a180, &[Sample(2)]),
                Slot(1, 0x78, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x45a),
                Region(1, 0x3d1),
                Region(12, 8),
                Region(16, 4),
                Region(20, 8),
                Region(24, 4),
                Set32(Member(1, 0x25c), At(12)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), At(16)),
                Set32(Member(16, 0), Zero),
                Set32(Member(1, 0x260), At(20)),
                Set32(Member(20, 0), Bits(1)),
                Set32(Member(20, 4), At(24)),
                Set32(Member(24, 0), Zero),
                Answer(0x008d_a180, &[Sample(2)]),
                Slot(1, 0x78, &[Sample(10)]),
                Answer(0x0090_5820, &[Sample(15), Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_guard_call_for_help_paths() {
    Diff::new(entry!(
        0x008e_3f00,
        combat_behavior::high_process_guard_call_for_help(Ptr, Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(3, 4),
                Region(1, 4),
                Region(6, 4),
                Region(12, 8),
                Region(13, 0x6c),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), Zero),
                Set32(Global(0x0101_2070), Sample(18)),
                Set32(Global(0x0101_2074), Sample(19)),
                Answer(0x0043_d4d0, &[At(3), At(6)]),
                Slot(1, 0x1f4, &[Sample(5), Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0046_f280, &[Sample(11)]),
                Answer(0x0097_15c0, &[At(12)]),
                Slot(13, 0x100, &[Bits(0x80)]),
                Answer(0x0093_1850, &[Bits(1), Sample(22), Sample(24)]),
                Answer(0x0086_7da0, &[Sample(17)]),
                Answer(0x0069_3d50, &[Sample(21)]),
                Answer(0x0096_d470, &[Sample(23)]),
                Answer(0x0096_d450, &[Sample(25)]),
                Answer(0x0047_0470, &[Sample(37), Sample(39)]),
                Answer(0x0047_02f0, &[Sample(38)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(3, 4),
                Region(1, 4),
                Region(6, 4),
                Region(12, 8),
                Region(13, 0x6c),
                Region(15, 4),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), At(15)),
                Set32(Global(0x0101_2070), Sample(18)),
                Set32(Global(0x0101_2074), Sample(19)),
                Set32(Member(15, 0), Zero),
                Answer(0x0043_d4d0, &[At(3), At(6)]),
                Slot(1, 0x1f4, &[Sample(5), Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0046_f280, &[Sample(11)]),
                Answer(0x0097_15c0, &[At(12)]),
                Slot(13, 0x100, &[Bits(0x80)]),
                Answer(0x0093_1850, &[Bits(1), Sample(22), Sample(24)]),
                Answer(0x0086_7da0, &[Sample(17)]),
                Answer(0x0069_3d50, &[Sample(21)]),
                Answer(0x0096_d470, &[Sample(23)]),
                Answer(0x0096_d450, &[Sample(25)]),
                Answer(0x0047_0470, &[Sample(37), Sample(39)]),
                Answer(0x0047_02f0, &[Sample(38)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(3, 4),
                Region(1, 4),
                Region(6, 4),
                Region(12, 8),
                Region(13, 4),
                Region(15, 4),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Set32(Member(12, 0), At(13)),
                Set32(Member(12, 4), At(15)),
                Set32(Member(15, 0), Zero),
                Answer(0x0043_d4d0, &[At(3), At(6)]),
                Slot(1, 0x1f4, &[Sample(5), Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0046_f280, &[Sample(11)]),
                Answer(0x0097_15c0, &[At(12)]),
                Slot(13, 0x100, &[Zero]),
                Answer(0x0047_0470, &[Sample(37), Sample(39)]),
                Answer(0x0047_02f0, &[Sample(38)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(3, 4),
                Region(1, 4),
                Region(6, 4),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Answer(0x0043_d4d0, &[At(3), At(6)]),
                Slot(1, 0x1f4, &[Sample(5), Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0046_f280, &[Sample(11)]),
                Answer(0x0097_15c0, &[Zero]),
                Answer(0x0047_0470, &[Sample(39)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_finish_dying_paths() {
    Diff::new(entry!(
        0x008f_7350,
        combat_behavior::high_process_finish_dying(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x0107_6f68), Zero),
                Set32(Global(0x0107_6f6c), Zero),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Bits(1)]),
                Answer(0x007d_f1f0, &[Zero]),
                Answer(0x0086_7da0, &[Zero]),
                Answer(0x0086_7950, &[Zero]),
                Slot(0, 0x1b8, &[Bits(2), Sample(12)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(14)]),
                Answer(0x005f_2420, &[Zero]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Zero]),
                Slot(0, 0x1b8, &[Bits(2), Sample(12)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(14)]),
                Answer(0x005f_2420, &[Zero]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Zero]),
                Slot(0, 0x1b8, &[Zero]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Zero]),
                Slot(0, 0x1b8, &[Bits(1), Sample(12)]),
                Answer(0x0049_1040, &[Zero]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x0101_2054), Sample(16)),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Zero]),
                Slot(0, 0x1b8, &[Bits(1), Sample(12)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(14)]),
                Answer(0x005f_2420, &[Bits(0xe0)]),
                Answer(0x0049_1090, &[Sample(17)]),
                Answer(0x0049_1180, &[Sample(18)]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Global(0x0107_6f68), Zero),
                Set32(Global(0x0107_6f6c), Bits(0x3ff0_0000)),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Bits(1)]),
                Answer(0x007d_f1f0, &[Bits(0x3f80_0000)]),
                Answer(0x0086_7da0, &[Bits(0x3f80_0000)]),
                Answer(0x0086_7950, &[Bits(0x3f80_0000)]),
                Slot(0, 0x1b8, &[Bits(1), Sample(12)]),
                Answer(0x0049_1040, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x0103_5838), Zero),
                Set32(Global(0x0103_583c), Zero),
                Set32(Global(0x0107_6f68), Zero),
                Set32(Global(0x0107_6f6c), Zero),
                Answer(0x0043_fcd0, &[Sample(2)]),
                Answer(0x00c6_a440, &[Bits(1)]),
                Answer(0x007d_f1f0, &[Bits(0x3f80_0000)]),
                Answer(0x0086_7da0, &[Zero]),
                Answer(0x0086_7950, &[Zero]),
                Slot(0, 0x1b8, &[Bits(1), Sample(12)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(14)]),
                Answer(0x005f_2420, &[Zero]),
                Answer(0x008b_01c0, &[Sample(19)]),
                Slot(1, 0x1c0, &[Sample(20)]),
                Slot(1, 0xd4, &[Sample(21)]),
                Answer(0x005d_43c0, &[Sample(22)]),
                Answer(0x0041_d490, &[Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_find_special_idleto_play_paths() {
    Diff::new(entry!(0x008f_f0b0, combat_behavior::high_process_find_special_idleto_play(Ptr, u32, u32, u32) -> u8)).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), At(3)]), Region(1,4), Region(7,0xc), Region(3,4), Region(10,0xc), Region(0,4), Set32(Member(7,8),Zero), Set32(Member(10,8),Zero), Answer(0x0060_0900, &[Sample(4), Sample(15)]), Answer(0x0060_0940, &[Sample(5), Sample(16)]), Answer(0x008b_e940, &[Zero]), Slot(1,0x1f4, &[At(7)]), Slot(1,0x380, &[Zero]), Slot(3,0x1f4, &[At(10)]), Slot(3,0x218, &[Zero]), Answer(0x0060_0920, &[Sample(13), Sample(17)]), Slot(0,0x44, &[Sample(14)])], &[Arguments(&[At(0), Bits(0x3431_0000), Sample(2), Zero]), Region(0,4), Answer(0x0060_0900, &[Sample(4), Sample(15)]), Answer(0x0060_0940, &[Sample(5), Sample(16)]), Answer(0x0060_0920, &[Sample(13), Sample(17)]), Slot(0,0x44, &[Sample(14)])], &[Arguments(&[At(0), At(1), Sample(2), At(3)]), Region(1,4), Region(7,0xc), Region(3,4), Region(10,0xc), Region(0,4), Set32(Member(7,8),Zero), Set32(Member(10,8),Zero), Answer(0x0060_0900, &[Sample(4), Sample(15)]), Answer(0x0060_0940, &[Sample(5), Sample(16)]), Answer(0x008b_e940, &[Zero]), Slot(1,0x1f4, &[At(7)]), Slot(1,0x380, &[Zero]), Slot(3,0x1f4, &[At(10)]), Slot(3,0x218, &[Bits(0x40)]), Answer(0x0060_0920, &[Sample(13), Sample(17)]), Slot(0,0x44, &[Sample(14)])], &[Arguments(&[At(0), At(1), Sample(2), At(3)]), Region(1,4), Region(7,0xc), Region(3,4), Region(10,0xc), Region(0,4), Set32(Member(7,8),Zero), Set32(Member(10,8),Zero), Answer(0x0060_0900, &[Sample(4), Sample(15)]), Answer(0x0060_0940, &[Sample(5), Sample(16)]), Answer(0x008b_e940, &[Bits(0xbf80_0000)]), Slot(1,0x1f4, &[At(7)]), Slot(1,0x380, &[Zero]), Slot(3,0x1f4, &[At(10)]), Answer(0x0060_0920, &[Sample(13), Sample(17)]), Slot(0,0x44, &[Sample(14)])]], true).run().assert_same();
}

#[test]
fn high_process_get_leveled_spells_paths() {
    Diff::new(
        entry!(0x0090_0c20, combat_behavior::high_process_get_leveled_spells(Ptr, u32, u8) -> Ptr),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Bits(1)])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000), Bits(1)]),
                Answer(0x0041_81e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Set32(Member(0, 0x3b4), Bits(1)),
                Answer(0x0041_81e0, &[Bits(0x1000_0000)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), Zero),
                Set32(Member(7, 0), Bits(0x4000_0000)),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(39, 0x1c),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), Zero),
                Set32(Member(31, 0), At(39)),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Zero, Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(37), Sample(44)]),
                SlotAt(Member(39, 0x18), 129, 0x18, &[Zero, Zero]),
                Answer(0x0096_a2d0, &[Sample(43)]),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(38, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), At(38)),
                Set32(Member(31, 0), Zero),
                Set32(Member(38, 4), Zero),
                Set32(Member(38, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(37)]),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(39, 0x1c),
                Region(38, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), At(38)),
                Set32(Member(31, 0), At(39)),
                Set32(Member(38, 4), Zero),
                Set32(Member(38, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(37)]),
                SlotAt(Member(39, 0x18), 129, 0x18, &[Bits(4)]),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(39, 0x1c),
                Region(38, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), At(38)),
                Set32(Member(31, 0), At(39)),
                Set32(Member(38, 4), Zero),
                Set32(Member(38, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Zero, Zero]),
                Answer(0x005a_e3d0, &[Sample(37), Sample(44)]),
                SlotAt(Member(39, 0x18), 129, 0x18, &[Bits(0x84), Bits(1)]),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Zero]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(39, 0x1c),
                Region(38, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), At(38)),
                Set32(Member(31, 0), At(39)),
                Set32(Member(38, 4), Zero),
                Set32(Member(38, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x005a_e3d0, &[Sample(37)]),
                SlotAt(Member(39, 0x18), 129, 0x18, &[Bits(0x84), Bits(1)]),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(0, 0x3b8),
                Region(6, 8),
                Region(7, 8),
                Region(30, 8),
                Region(32, 0x1c),
                Region(31, 8),
                Region(39, 0x1c),
                Region(38, 8),
                Region(28, 8),
                Set32(Member(0, 0x3b4), Zero),
                Set32(Member(6, 4), At(7)),
                Set32(Member(6, 0), Bits(0x0100_0000)),
                Set32(Member(7, 4), At(28)),
                Set32(Member(7, 0), Bits(0x400)),
                Set32(Member(30, 4), At(31)),
                Set32(Member(30, 0), At(32)),
                Set32(Member(31, 4), At(38)),
                Set32(Member(31, 0), At(39)),
                Set32(Member(38, 4), Zero),
                Set32(Member(38, 0), Zero),
                Set32(Member(28, 4), Zero),
                Set32(Member(28, 0), Zero),
                Answer(0x0041_81e0, &[Bits(0x1000_0000), Sample(5)]),
                Answer(0x0048_d150, &[At(6)]),
                Answer(0x0050_c1d0, &[Zero, At(30)]),
                SlotAt(Member(32, 0x18), 128, 0x18, &[Zero, Zero]),
                Answer(0x0040_1000, &[Bits(0x2000)]),
                Answer(0x0096_a2d0, &[Bits(1)]),
                Answer(0x005a_e3d0, &[Sample(37), Sample(44)]),
                SlotAt(
                    Member(39, 0x18),
                    129,
                    0x18,
                    &[Bits(0x84), Bits(0x0100_0001)],
                ),
                Answer(0x0047_0470, &[Sample(47)]),
                Answer(0x0047_02f0, &[Sample(48)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bst_common_message_queue_actor_pathing_message_push_paths() {
    Diff::new(entry!(0x0090_54a0, combat_behavior::bst_common_message_queue_actor_pathing_message_push(Ptr, Ptr) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Zero, Sample(5)]), Slot(0,0x14, &[Sample(4)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Bits(0x4000_0000), Zero, Sample(5)]), Slot(0,0x14, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn bst_common_message_queue_actor_pathing_message_pop_paths() {
    Diff::new(entry!(0x0090_5510, combat_behavior::bst_common_message_queue_actor_pathing_message_pop(Ptr, Ptr) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Zero, Sample(5)]), Slot(0,0x18, &[Sample(4)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Answer(0x0043_b460, &[Bits(0x4000_0000), Zero, Sample(5)]), Slot(0,0x18, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn low_process_should_update_combat_controller_or_end_combat_paths() {
    Diff::new(entry!(0x0090_7ab0, combat_behavior::low_process_should_update_combat_controller_or_end_combat(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Zero, Zero, At(2)]), Region(2,4), Answer(0x005d_43c0, &[Sample(3)]), Answer(0x0041_cb10, &[Zero])], &[Arguments(&[At(0), Zero, At(2)]), Region(0,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Bits(1)]), Slot(0,0x328, &[Sample(9)])], &[Arguments(&[Bits(0x3430_0000), Zero, At(2)]), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Bits(1)])], &[Arguments(&[At(0), Zero, At(2)]), Region(0,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6), Sample(13), Sample(15), Sample(21)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Zero]), Answer(0x0096_11e0, &[Sample(11)]), Answer(0x0096_a820, &[Sample(12)]), Answer(0x0041_cae0, &[Sample(14)]), Answer(0x005a_c750, &[Sample(16)]), Slot(0,0x5a0, &[Sample(17)]), Slot(0,0x5a8, &[Sample(18)]), Slot(0,0x4ec, &[Sample(19)]), Slot(0,0x118, &[Sample(20)]), Answer(0x0041_cbd0, &[Sample(22)]), Answer(0x0088_1450, &[Bits(1)]), Answer(0x0090_78d0, &[Zero])], &[Arguments(&[At(0), Zero, At(2)]), Region(0,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6), Sample(13), Sample(15), Sample(21)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Zero]), Answer(0x0096_11e0, &[Sample(11)]), Answer(0x0096_a820, &[Sample(12)]), Answer(0x0041_cae0, &[Sample(14)]), Answer(0x005a_c750, &[Sample(16)]), Slot(0,0x5a0, &[Sample(17)]), Slot(0,0x5a8, &[Sample(18)]), Slot(0,0x4ec, &[Sample(19)]), Slot(0,0x118, &[Sample(20)]), Answer(0x0041_cbd0, &[Sample(22)]), Answer(0x0088_1450, &[Zero])], &[Arguments(&[At(0), At(1), At(2)]), Region(0,4), Region(1,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6), Sample(13), Sample(15), Sample(21), Sample(30)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Zero, Sample(39)]), Answer(0x0096_11e0, &[Sample(11)]), Answer(0x0096_a820, &[Sample(12)]), Answer(0x0041_cae0, &[Sample(14)]), Answer(0x005a_c750, &[Sample(16)]), Slot(0,0x5a0, &[Sample(17)]), Slot(0,0x5a8, &[Sample(18), Sample(27)]), Slot(0,0x4ec, &[Sample(19), Sample(28)]), Slot(0,0x118, &[Sample(20), Sample(29)]), Answer(0x0041_cbd0, &[Sample(22)]), Answer(0x0088_1450, &[Bits(0x0008_0000)]), Answer(0x0090_78d0, &[Bits(0x80)]), Slot(0,0x810, &[Zero]), Slot(0,0x814, &[Sample(26)]), Slot(0,0x5a4, &[Sample(31)]), Slot(0,0x4e8, &[Sample(32)]), Slot(0,0x11c, &[Sample(33)]), Answer(0x0041_c930, &[Sample(34)]), Answer(0x0041_ca90, &[Sample(35)]), Answer(0x008c_6ca0, &[Bits(0x100)]), Answer(0x0042_11d0, &[Sample(37)]), Slot(0,0x598, &[Sample(38)]), Slot(1,0x48, &[Sample(40)])], &[Arguments(&[At(0), At(1), At(2)]), Region(0,4), Region(1,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6), Sample(13), Sample(15), Sample(21), Sample(30)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Zero, Sample(39)]), Answer(0x0096_11e0, &[Sample(11)]), Answer(0x0096_a820, &[Sample(12)]), Answer(0x0041_cae0, &[Sample(14)]), Answer(0x005a_c750, &[Sample(16)]), Slot(0,0x5a0, &[Sample(17)]), Slot(0,0x5a8, &[Sample(18), Sample(27)]), Slot(0,0x4ec, &[Sample(19), Sample(28)]), Slot(0,0x118, &[Sample(20), Sample(29)]), Answer(0x0041_cbd0, &[Sample(22)]), Answer(0x0088_1450, &[Bits(0x0008_0000)]), Answer(0x0090_78d0, &[Bits(0x80)]), Slot(0,0x810, &[Bits(0x0010_0000)]), Slot(0,0x5a4, &[Sample(31)]), Slot(0,0x4e8, &[Sample(32)]), Slot(0,0x11c, &[Sample(33)]), Answer(0x0041_c930, &[Sample(34)]), Answer(0x0041_ca90, &[Sample(35)]), Answer(0x008c_6ca0, &[Bits(0x100)]), Answer(0x0042_11d0, &[Sample(37)]), Slot(0,0x598, &[Sample(38)]), Slot(1,0x48, &[Sample(40)])], &[Arguments(&[At(0), At(1), At(2)]), Region(0,4), Region(1,4), Region(2,4), Answer(0x005d_43c0, &[Sample(3), Sample(6), Sample(13), Sample(15), Sample(21), Sample(30)]), Answer(0x0041_cb10, &[Bits(0x0100_0000)]), Answer(0x0041_cb40, &[Sample(7)]), Answer(0x0090_7960, &[Zero]), Answer(0x0090_79f0, &[Zero, Sample(39)]), Answer(0x0096_11e0, &[Sample(11)]), Answer(0x0096_a820, &[Sample(12)]), Answer(0x0041_cae0, &[Sample(14)]), Answer(0x005a_c750, &[Sample(16)]), Slot(0,0x5a0, &[Sample(17)]), Slot(0,0x5a8, &[Sample(18), Sample(27)]), Slot(0,0x4ec, &[Sample(19), Sample(28)]), Slot(0,0x118, &[Sample(20), Sample(29)]), Answer(0x0041_cbd0, &[Sample(22)]), Answer(0x0088_1450, &[Bits(0x0008_0000)]), Answer(0x0090_78d0, &[Bits(0x80)]), Slot(0,0x810, &[Zero]), Slot(0,0x814, &[Sample(26)]), Slot(0,0x5a4, &[Sample(31)]), Slot(0,0x4e8, &[Sample(32)]), Slot(0,0x11c, &[Sample(33)]), Answer(0x0041_c930, &[Sample(34)]), Answer(0x0041_ca90, &[Sample(35)]), Answer(0x008c_6ca0, &[Zero]), Slot(0,0x598, &[Sample(38)]), Slot(1,0x48, &[Sample(40)])]], false).run().assert_same();
}

#[test]
fn middle_high_process_set_target_for_package_paths() {
    Diff::new(entry!(0x0091_aca0, combat_behavior::middle_high_process_set_target_for_package(Ptr, u32) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Slot(0,0x12c, &[Sample(2)]), Slot(0,0x27c, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x44), Region(3,0x34), Set32(Member(3,0x30),Bits(1)), Set32(Member(0,0x40),Zero), Slot(0,0x12c, &[Sample(2), Sample(8)]), Slot(0,0x27c, &[At(3)]), Slot(0,0x810, &[Sample(7)])], &[Arguments(&[At(0), Sample(1)]), Region(0,4), Region(3,0x34), Set32(Member(3,0x30),Zero), Slot(0,0x12c, &[Sample(2)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0x4000_000c), Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x44), Region(3,0x34), Set32(Member(3,0x30),Zero), Set32(Member(0,0x40),Zero), Slot(0,0x12c, &[Sample(2), Sample(8)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0xc)]), Slot(0,0x810, &[Sample(7)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x44), Region(3,0x34), Region(9,0xc), Set32(Member(3,0x30),Zero), Set32(Member(0,0x40),At(9)), Set32(Member(9,8),Bits(0x0020_0020)), Slot(0,0x12c, &[Sample(2), Sample(8), Sample(11)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0xc)]), Slot(0,0x810, &[Sample(7)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x108), Region(3,0x34), Region(9,0xc), Region(17,0xc), Set32(Member(3,0x30),Zero), Set32(Member(0,0x40),At(9)), Set32(Member(9,8),Zero), Slot(0,0x12c, &[Sample(2), Sample(8)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0xc)]), Slot(0,0x810, &[Sample(7)]), Slot(9,0x1f4, &[At(17)]), Answer(0x0056_4db0, &[Sample(24)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x108), Region(3,0x34), Region(9,0xc), Region(17,0xc), Set32(Member(3,0x30),Zero), Set32(Member(0,0x40),At(9)), Set32(Member(9,8),Bits(0x20)), Slot(0,0x12c, &[Sample(2), Sample(8), Sample(16)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0xc)]), Slot(0,0x810, &[Sample(7)]), Answer(0x005d_43c0, &[Sample(12), Sample(14)]), Answer(0x0041_c8d0, &[Bits(1), Sample(15)]), Slot(9,0x1f4, &[At(17)]), Answer(0x0056_4db0, &[Sample(24)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x108), Region(3,0x34), Region(9,0xc), Region(17,0xc), Set32(Member(3,0x30),Zero), Set32(Member(0,0x40),At(9)), Set32(Member(9,8),Bits(0x20)), Slot(0,0x12c, &[Sample(2), Sample(8)]), Slot(0,0x27c, &[At(3)]), Answer(0x0041_ca90, &[Bits(0xc)]), Slot(0,0x810, &[Sample(7)]), Answer(0x005d_43c0, &[Sample(12)]), Answer(0x0041_c8d0, &[Zero]), Slot(9,0x1f4, &[At(17)]), Answer(0x0056_4db0, &[Sample(24)])]], false).run().assert_same();
}

#[test]
fn middle_high_process_process_eat_one_hour_paths() {
    Diff::new(entry!(0x0091_d790, combat_behavior::middle_high_process_process_eat_one_hour(Ptr, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(2,0xc), Region(0,4), Set32(Member(2,0),Zero), Answer(0x0089_1d30, &[At(2)]), Answer(0x008c_1de0, &[Sample(6)]), Slot(0,0x288, &[Sample(7)])], &[Arguments(&[Zero, Sample(1)]), Answer(0x0089_1d30, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(2,0xc), Region(3,4), Region(0,4), Set32(Member(2,0),At(3)), Answer(0x0089_1d30, &[At(2)]), Answer(0x008c_1de0, &[Sample(6)]), Slot(0,0x288, &[Sample(7)])]], false).run().assert_same();
}

#[test]
fn middle_high_process_clear_knock_state_paths() {
    Diff::new(entry!(
        0x0092_0b80,
        combat_behavior::middle_high_process_clear_knock_state(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x13d),
                Set8(Member(0, 0x13c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x13d),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0x3970_e000)),
                Answer(0x0089_3500, &[Bits(0x2186)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(2)),
                Set32(Member(0, 0x12c), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x0010_0000)),
                Set32(Member(0, 0x12c), Bits(4)),
                Set8(Member(0, 0x124), Zero),
                Set8(Member(0, 0x126), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x800)),
                Set32(Member(0, 0x12c), Bits(8)),
                Set8(Member(0, 0x124), Bits(0x80)),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x1000_0000)),
                Set32(Member(0, 0x12c), Bits(0x20)),
                Set8(Member(0, 0x124), Bits(4)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
                Answer(0x0045_bc00, &[Bits(0x200)]),
                Answer(0x0043_b4a0, &[Sample(20)]),
                Answer(0x0045_0f90, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x1000)),
                Set32(Member(0, 0x12c), Bits(2)),
                Set8(Member(0, 0x124), Bits(8)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011e_0410), Zero),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
                Answer(0x0045_bc00, &[Bits(0x1000_0000)]),
                Answer(0x0043_b4a0, &[Sample(20)]),
                Answer(0x0045_0f90, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x0008_0000)),
                Set32(Member(0, 0x12c), Bits(0x0200_0000)),
                Set8(Member(0, 0x124), Bits(0x80)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011e_0410), Bits(0x1000_0000)),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
                Answer(0x0045_bc00, &[Bits(0x0080_0000), Zero]),
                Answer(0x0043_b4a0, &[Sample(20)]),
                Answer(0x0045_0f90, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x13d),
                Region(1, 4),
                Region(13, 4),
                Set8(Member(0, 0x13c), Bits(1)),
                Set32(Global(0x0101_2060), Bits(0x0800_0803)),
                Set32(Global(0x0101_2064), Bits(0xb970_e000)),
                Set32(Member(0, 0x114), Bits(0x0008_0000)),
                Set32(Member(0, 0x12c), Bits(0x0200_0000)),
                Set8(Member(0, 0x124), Zero),
                Set8(Member(0, 0x126), Bits(4)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011e_0410), Bits(0x2000)),
                Answer(0x0089_3500, &[Bits(0x2186)]),
                Slot(1, 0x234, &[Zero]),
                Answer(0x0043_fcd0, &[Sample(7)]),
                Answer(0x00c8_f210, &[Sample(8)]),
                Answer(0x00c9_bdf0, &[Sample(9)]),
                Answer(0x005d_43c0, &[Sample(10)]),
                Answer(0x0041_d490, &[Sample(11)]),
                Slot(1, 0x4c, &[Sample(12)]),
                Answer(0x008a_dcb0, &[At(13)]),
                Slot(13, 0xd8, &[Sample(14)]),
                Answer(0x0045_bc00, &[Bits(0x0002_0000), Bits(0x0008_0000)]),
                Answer(0x0043_b4a0, &[Sample(20), Sample(25)]),
                Answer(0x0045_0f90, &[Sample(21), Sample(26)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_load_sit_sleep_idle_paths() {
    Diff::new(entry!(
        0x0092_8510,
        combat_behavior::middle_high_process_load_sit_sleep_idle(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x144),
                Set32(Member(0, 0x140), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(1)]),
                Answer(0x0050_9490, &[Bits(0x81)]),
                Slot(0, 0x84, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x144),
                Region(3, 0x24),
                Set32(Member(0, 0x140), At(3)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Zero]),
                Slot(0, 0x84, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(0x4d)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(19)]),
                Answer(0x0049_8030, &[Sample(20)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(4)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(19)]),
                Answer(0x0049_8030, &[Sample(20)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(6)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(19)]),
                Answer(0x0049_8030, &[Sample(20)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Zero),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(1)]),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(19)]),
                Answer(0x0049_8030, &[Sample(20)]),
                Answer(0x005c_4210, &[Sample(21)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(0x4001)]),
                Answer(0x005c_4210, &[Sample(16), Sample(21)]),
                Answer(0x0060_0950, &[Bits(1)]),
                Answer(0x005f_f160, &[Sample(19)]),
                Answer(0x0049_8030, &[Sample(20)]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(0x4001)]),
                Answer(0x005c_4210, &[Sample(16), Sample(21)]),
                Answer(0x0060_0950, &[Zero]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Set32(Global(0x0101_e2bc), Sample(25)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(0x4001)]),
                Answer(0x005c_4210, &[Sample(16), Sample(21)]),
                Answer(0x0060_0950, &[Zero]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Bits(1)]),
                Slot(0, 0x28c, &[Zero]),
                Slot(1, 0x2e0, &[Sample(26)]),
                Answer(0x0093_1fb0, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Set32(Global(0x0101_e2bc), Sample(25)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(0x4001)]),
                Answer(0x005c_4210, &[Sample(16), Sample(21)]),
                Answer(0x0060_0950, &[Zero]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Bits(1)]),
                Slot(0, 0x28c, &[Bits(1)]),
                Slot(1, 0x2e0, &[Sample(26)]),
                Answer(0x0093_1fb0, &[Sample(27)]),
                Answer(0x0062_9670, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(1)]),
                Region(0, 0x145),
                Region(3, 0x24),
                Region(1, 4),
                Set32(Member(0, 0x140), At(3)),
                Set8(Member(0, 0x144), Bits(0xc0)),
                Set8(Member(0, 0x13d), Bits(1)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Set32(Global(0x011c_b6a0), Sample(17)),
                Slot(3, 0x1d0, &[Sample(5)]),
                Answer(0x00c5_4400, &[Bits(0x0080_0000)]),
                Answer(0x0050_9490, &[Bits(0x0020_0081)]),
                Answer(0x0092_0fb0, &[Sample(11), Sample(32)]),
                Answer(0x0056_8020, &[Sample(12)]),
                Answer(0x004e_af60, &[Sample(14)]),
                Answer(0x0095_0a60, &[Bits(0x4001)]),
                Answer(0x005c_4210, &[Sample(16), Sample(21)]),
                Answer(0x0060_0950, &[Zero]),
                Answer(0x0050_94b0, &[Sample(22)]),
                Slot(0, 0x2b4, &[Zero]),
                Slot(0, 0x28c, &[Bits(0x4000)]),
                Slot(1, 0x2e0, &[Sample(29)]),
                Answer(0x0093_1fb0, &[Sample(30)]),
                Answer(0x0062_9670, &[Sample(31)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_setting_float_pointer_paths() {
    Diff::new(entry!(
        0x0094_df80,
        combat_behavior::playercharacter_update_setting_float_pointer(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(1)),
                Set8(Global(0x011f_1220), Bits(4)),
                Set32(Global(0x0108_4838), Sample(14)),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0040_fbf0, &[Sample(13)]),
                Answer(0x0096_bcd0, &[Sample(15)]),
                Answer(0x0096_b810, &[Sample(16)]),
                Answer(0x0096_b470, &[Sample(17)]),
                Answer(0x0096_b050, &[Sample(18)]),
                Answer(0x0040_fba0, &[Sample(19)]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(0x80), Bits(1)]),
                Answer(0x005a_1e50, &[Zero]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Zero),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
                Answer(0x004d_1360, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Bits(0x10)]),
                Answer(0x0082_3c40, &[Sample(20)]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(0x80), Bits(1)]),
                Answer(0x005a_1e50, &[Zero]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set8(Global(0x011f_1220), Zero),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(0x80), Bits(1)]),
                Answer(0x005a_1e50, &[Zero]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set8(Global(0x011f_1220), Zero),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Zero, Bits(1)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x659),
                Region(26, 4),
                Region(30, 0x6c),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set8(Global(0x011f_1220), Zero),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Member(26, 0), Bits(0x2082_0001)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(2), Bits(1)]),
                Answer(0x005a_1e50, &[Bits(0x20)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Bits(0xe802_0000)]),
                Answer(0x0040_3e20, &[At(26)]),
                Slot(0, 0x3a4, &[Sample(28)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x659),
                Region(26, 4),
                Region(30, 0x6c),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set8(Global(0x011f_1220), Zero),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Member(26, 0), Bits(0x2082_0001)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(1)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(2), Bits(1)]),
                Answer(0x005a_1e50, &[Bits(0x20)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Bits(0x6802_0000)]),
                Answer(0x0040_3e20, &[At(26)]),
                Slot(0, 0x3a4, &[Sample(28)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x658),
                Region(26, 4),
                Region(30, 0x6c),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Bits(0x80)),
                Set8(Global(0x011f_1220), Zero),
                Set32(Global(0x011d_ea3c), Sample(21)),
                Set32(Member(26, 0), Bits(0x2082_0001)),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Bits(0x8000_0000)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0088_b510, &[Sample(22)]),
                Answer(0x004d_1360, &[Bits(2)]),
                Answer(0x005a_1e50, &[Bits(0x20)]),
                SlotAt(Member(0, 0xa4), 128, 0xc, &[Bits(0x6802_0000)]),
                Answer(0x0040_3e20, &[At(26)]),
                Slot(0, 0x3a4, &[Sample(28)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Zero),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Zero),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(30, 0x6c),
                Region(0, 0x659),
                Set32(Global(0x0101_2640), Sample(5)),
                Set32(Global(0x0101_2644), Sample(6)),
                Set8(Global(0x011a_3b30), Zero),
                Set32(Global(0x011d_ea10), At(30)),
                Set32(Member(0, 0x654), Zero),
                Set8(Member(0, 0x658), Bits(0x10)),
                Answer(0x0045_3a70, &[Sample(1)]),
                Answer(0x00ad_8780, &[Sample(2)]),
                Answer(0x0081_5b00, &[Sample(3)]),
                Answer(0x0086_7950, &[Sample(4)]),
                Answer(0x0096_d490, &[Sample(7)]),
                Answer(0x0096_d4b0, &[Sample(8)]),
                Answer(0x0086_7a40, &[Sample(9)]),
                Answer(0x0084_d030, &[Sample(29)]),
                Answer(0x0063_ac70, &[Sample(32)]),
                Answer(0x0097_23f0, &[Sample(33)]),
                Answer(0x008c_3c40, &[Sample(34)]),
                Answer(0x004d_1360, &[Zero]),
                Answer(0x008a_0960, &[Sample(38)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_update_frame_bytes_paths() {
    Diff::new(entry!(
        0x0095_c730,
        combat_behavior::playercharacter_update_frame_bytes(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Bits(1)),
                Set32(Global(0x011a_3b38), Bits(0xffa0_0000)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Bits(1)]),
                Answer(0x0059_8040, &[Sample(5)]),
                Answer(0x0056_7490, &[Sample(6)]),
                Answer(0x0095_0bb0, &[Bits(0x0100_0000)]),
                Answer(0x0095_0340, &[Sample(11)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x0094_66d0, &[Sample(21)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Bits(1)),
                Set32(Global(0x011a_3b38), Bits(0xffa0_0000)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x0100_0000)]),
                Answer(0x0095_0340, &[Sample(11)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x0094_66d0, &[Sample(21)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set32(Global(0x011a_3b38), Bits(0xffa0_0000)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Zero]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x0094_66d0, &[Sample(21)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xffa0_0000)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x0094_66d0, &[Sample(21)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x0094_66d0, &[Sample(21)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x1000_0000)),
                Set32(Member(0, 0x63c), Bits(3)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Zero),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x0400_0000)),
                Set32(Member(0, 0x63c), Bits(0xb)),
                Set32(Member(0, 0x6b8), Bits(0x2000_0000)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0095_f930, &[Sample(25)]),
                Answer(0x0070_5ad0, &[Sample(26)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0060_f110, &[Sample(35)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x0400_0000)),
                Set32(Member(0, 0x63c), Bits(0xb)),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0095_f930, &[Sample(25)]),
                Answer(0x0070_5ad0, &[Sample(26)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Region(39, 4),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x0400_0000)),
                Set32(Member(0, 0x63c), Bits(0xb)),
                Set32(Member(0, 0x6b8), Zero),
                Set32(Member(0, 0x68), At(39)),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0095_f930, &[Sample(25)]),
                Answer(0x0070_5ad0, &[Sample(26)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Bits(0x40)]),
                Slot(39, 0x400, &[Sample(40)]),
                Answer(0x008b_b650, &[Sample(41)]),
                Answer(0x0093_ccd0, &[Zero]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x0400_0000)),
                Set32(Member(0, 0x63c), Bits(0xb)),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0095_f930, &[Sample(25)]),
                Answer(0x0070_5ad0, &[Sample(26)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Bits(0x40)]),
                Answer(0x0082_2b90, &[Zero]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6bc),
                Set8(Member(0, 0x64d), Zero),
                Set32(Global(0x011a_3b38), Bits(0xbf80_0001)),
                Set32(Global(0x011d_ea0c), Sample(19)),
                Set32(Member(0, 0x638), Bits(0x0400_0000)),
                Set32(Member(0, 0x63c), Bits(0xb)),
                Set32(Member(0, 0x6b8), Zero),
                Answer(0x008d_34d0, &[Sample(2)]),
                Answer(0x0042_8110, &[Sample(3)]),
                Answer(0x0042_80f0, &[Zero]),
                Answer(0x0095_0bb0, &[Bits(0x2000_0000)]),
                Answer(0x0095_1a10, &[Sample(12)]),
                Answer(0x008c_4640, &[Sample(14)]),
                Answer(0x0095_2290, &[Sample(15)]),
                Answer(0x0095_0a60, &[Sample(16)]),
                Answer(0x0049_3bd0, &[Sample(17)]),
                Answer(0x0094_ae40, &[Sample(18)]),
                Answer(0x005b_b4d0, &[Zero]),
                Answer(0x0095_f930, &[Sample(25)]),
                Answer(0x0070_5ad0, &[Sample(26)]),
                Answer(0x0094_7c90, &[Sample(27)]),
                Answer(0x0095_0610, &[Sample(29)]),
                Answer(0x0080_6b50, &[Sample(31)]),
                Answer(0x0094_7d80, &[Sample(32)]),
                Answer(0x0094_80c0, &[Sample(33)]),
                Answer(0x0070_59d0, &[Sample(36)]),
                Answer(0x0094_44d0, &[Sample(37)]),
                Answer(0x008b_bc10, &[Zero]),
                Answer(0x0093_ccd0, &[Bits(1)]),
                Answer(0x0082_2b90, &[Bits(0x40)]),
                Answer(0x0070_5990, &[Sample(44), Sample(46)]),
                Answer(0x007f_a310, &[Sample(45), Sample(47)]),
                Slot(0, 0x3f4, &[Sample(48)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn playercharacter_invoke_scope_guard_new_paths() {
    Diff::new(entry!(
        0x0095_f210,
        combat_behavior::playercharacter_invoke_scope_guard_new(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Bits(1)]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Zero, Zero]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Zero]),
                Answer(0x0087_f4c0, &[Zero]),
                Answer(0x0060_0700, &[Sample(22)]),
                Answer(0x0044_7850, &[Sample(23)]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Zero, Zero]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Zero]),
                Answer(0x0087_f4c0, &[Zero]),
                Answer(0x0060_0700, &[Sample(22)]),
                Answer(0x0044_7850, &[Sample(23)]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Zero, Zero]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(17), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Bits(1)]),
                Answer(0x0060_0700, &[Sample(18), Sample(22)]),
                Answer(0x0044_7850, &[Sample(19), Sample(23)]),
                Answer(0x0087_f4c0, &[Zero]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Zero, Zero]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Zero]),
                Answer(0x0087_f4c0, &[Bits(1)]),
                Answer(0x0060_0700, &[Sample(22)]),
                Answer(0x0044_7850, &[Sample(23)]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Bits(1), Zero]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Zero]),
                Answer(0x0087_f4c0, &[Zero]),
                Answer(0x0060_0700, &[Sample(22)]),
                Answer(0x0044_7850, &[Sample(23)]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0047_02f0, &[Sample(25)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(6, 0xe0),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x011c_b6a0), Sample(4)),
                Set32(Member(0, 0x20), At(6)),
                Answer(0x0040_4eb0, &[Sample(5)]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(
                    0x0040_3df0,
                    &[Sample(8), Sample(10), Sample(12), Sample(26)],
                ),
                SlotAt(Member(6, 0xdc), 128, 0x18, &[Sample(9)]),
                Answer(0x0044_7330, &[Zero, Bits(1)]),
                Answer(0x0046_4f30, &[Sample(13), Sample(27)]),
                Answer(0x0040_6d30, &[Sample(14), Sample(21)]),
                Answer(0x0040_ab30, &[Sample(15)]),
                Answer(0x0083_97d0, &[Zero]),
                Answer(0x0087_f4c0, &[Zero]),
                Answer(0x0060_0700, &[Sample(22)]),
                Answer(0x0044_7850, &[Sample(23)]),
                Answer(0x0044_6500, &[Sample(24), Sample(31)]),
                Answer(0x0044_4040, &[Sample(28)]),
                Answer(0x0057_15d0, &[Sample(29)]),
                Answer(0x0047_02f0, &[Sample(32)]),
                Answer(0x0040_4ee0, &[Sample(33)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn beam_projectile_update_projectile_paths() {
    Diff::new(entry!(
        0x0097_9330,
        combat_behavior::beam_projectile_update_projectile(Ptr, f32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x20)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Bits(1)),
                Set32(Global(0x0101_2064), Bits(0xb810_0000)),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x0087_4480, &[Bits(1), At(8)]),
                Slot(8, 0x20c, &[Zero]),
                Slot(0, 0x1d0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(1), At(8)]),
                Slot(8, 0x20c, &[Zero]),
                Slot(0, 0x1d0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Zero]),
                Slot(0, 0x1d0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8)]),
                Slot(8, 0x20c, &[Bits(0x40)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Zero]),
                Slot(8, 0x20c, &[Bits(2)]),
                Slot(0, 0x1d0, &[Bits(0x0040_0000)]),
                Answer(0x0046_1130, &[Sample(13), Sample(16)]),
                Answer(0x0043_f8d0, &[Sample(14), Sample(17)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Answer(0x009c_6330, &[Sample(18)]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Global(0x011d_ea3c), Bits(0x0001_0000)),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Zero]),
                Slot(8, 0x20c, &[Bits(1)]),
                Slot(0, 0x1d0, &[Bits(0x1000_0000)]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Global(0x011d_ea3c), Bits(0x40)),
                Set32(Member(0, 0x150), Bits(0x0008_0000)),
                Set32(Global(0x0102_0998), Zero),
                Set32(Global(0x0102_099c), Zero),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Zero]),
                Slot(8, 0x20c, &[Bits(1)]),
                Slot(0, 0x1d0, &[Bits(4)]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
                Answer(0x0064_4660, &[Sample(24)]),
                Answer(0x0051_b840, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Bits(4)),
                Set32(Global(0x0102_099c), Bits(0x2aa0_4060)),
                Set8(Member(0, 0x90), Zero),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Bits(0x9007)]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Bits(0x4000_0000)]),
                Slot(8, 0x20c, &[Bits(0x8000)]),
                Slot(0, 0x1d0, &[Bits(0x0010_0000)]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
                Answer(0x009b_c8f0, &[Sample(29)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x43f0_0080)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x150), Zero),
                Set32(Global(0x0102_0998), Bits(0x4000_0001)),
                Set32(Global(0x0102_099c), Bits(0x1fd0_0800)),
                Set8(Member(0, 0x90), Bits(2)),
                Answer(0x0088_5bd0, &[Bits(0x5f80_0400), Bits(0xff80_b140), Zero]),
                Answer(0x009c_3190, &[Sample(6)]),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Bits(0x8000)]),
                Slot(8, 0x20c, &[Bits(0x0001_0000)]),
                Slot(0, 0x1d0, &[Bits(0x20), Zero]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
                Answer(0x0041_81e0, &[Sample(32)]),
                Answer(0x006c_a4e0, &[Zero]),
                Answer(0x009b_c8f0, &[Sample(37)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xebf0_0080)),
                Set32(Global(0x011d_ea3c), Bits(0x0100_0000)),
                Set32(Member(0, 0x150), Bits(0x10)),
                Set32(Global(0x0102_0998), Bits(1)),
                Set32(Global(0x0102_099c), Bits(0x1fe0_8335)),
                Set8(Member(0, 0x90), Bits(0x80)),
                Answer(
                    0x0088_5bd0,
                    &[Bits(0x7f80_54f0), Bits(0xbf82_9549), Bits(0x7f80_021c)],
                ),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8), Zero]),
                Slot(8, 0x20c, &[Bits(0x2000)]),
                Slot(0, 0x1d0, &[Bits(0x0080_0000)]),
                Answer(0x0045_bb80, &[Sample(19), Sample(21)]),
                Answer(0x0044_0460, &[Sample(20)]),
                Answer(0x0057_5830, &[Sample(22)]),
                Answer(0x0064_4660, &[Sample(24)]),
                Answer(0x0051_b840, &[Sample(25)]),
                Answer(0x0041_81e0, &[Sample(32)]),
                Answer(0x006c_a4e0, &[Bits(0x4020_1024)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x154),
                Region(8, 4),
                Set32(Member(0, 8), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xeb70_0080)),
                Set32(Member(0, 0x150), Bits(0x4000)),
                Set32(Global(0x0102_0998), Bits(1)),
                Set32(Global(0x0102_099c), Bits(0x5fe0_8200)),
                Set8(Member(0, 0x90), Bits(0x40)),
                Answer(
                    0x0088_5bd0,
                    &[Bits(0x7f80_0000), Bits(0x3fa0_1000), Bits(0x6f81_9c80)],
                ),
                Answer(0x0087_4480, &[Bits(0x0020_0000), At(8)]),
                Slot(8, 0x20c, &[Bits(0x0008_0000)]),
                Slot(0, 0x1d0, &[Zero, Bits(0x0800_0000), Sample(35)]),
                Answer(0x0064_4660, &[Sample(24)]),
                Answer(0x0051_b840, &[Sample(25)]),
                Answer(0x0041_81e0, &[Sample(32)]),
                Answer(0x006c_a4e0, &[Bits(0x1048_1226)]),
                Answer(0x0045_0f90, &[Sample(36)]),
                Answer(0x009b_c8f0, &[Sample(37)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_group_update_combat_strength_paths() {
    Diff::new(entry!(
        0x0098_c870,
        combat_behavior::combat_group_update_combat_strength(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Zero]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Zero]),
                Answer(0x008a_6650, &[Bits(1)]),
                Answer(0x008a_cbe0, &[Bits(0x8080_0001)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(6, 4),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 8), Bits(0x8080_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xffa0_0000)),
                Set32(Member(17, 0xc), Bits(0xff82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Slot(6, 0x428, &[Zero]),
                Slot(18, 0x428, &[Zero]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Zero]),
                Answer(0x008a_6650, &[Bits(1)]),
                Answer(0x008a_cbe0, &[Bits(0x8080_0001)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xffa0_0000)),
                Set32(Member(17, 0xc), Bits(0xff82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x8080_0001)]),
                Slot(18, 0x428, &[Zero]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Bits(0x3436_0000)]),
                Answer(0x008a_6650, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0x7fa0_0000)),
                Set32(Member(17, 0xc), Bits(0xff82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x8080_0001)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7fa0_0000)]),
                Answer(0x0045_3700, &[Bits(0xff82_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Bits(0x3436_0000)]),
                Answer(0x008a_6650, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0x7fa0_0000)),
                Set32(Member(17, 0xc), Bits(0xff82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x8080_0001)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Bits(0x80)]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7fa0_0000)]),
                Answer(0x0045_3700, &[Bits(0xff82_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Bits(0x3436_0000)]),
                Answer(0x008a_6650, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xffa0_0200)),
                Set32(Member(17, 0xc), Bits(0x7f82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x8080_0001)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7fa0_0000)]),
                Answer(0x0045_3700, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Bits(0x3436_0000)]),
                Answer(0x008a_6650, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xfba0_0200)),
                Set32(Member(17, 0xc), Bits(0x7f82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x8080_0001)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7b80_0001)]),
                Answer(0x0045_3700, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(2)]),
                Answer(0x0096_8630, &[Bits(1), Bits(0x3436_0000)]),
                Answer(0x008a_6650, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xfba0_0200)),
                Set32(Member(17, 0xc), Bits(0x7f82_0000)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7b80_0001)]),
                Answer(0x0045_3700, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Region(33, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xfba0_0200)),
                Set32(Member(17, 0xc), Bits(0x7f82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27), Sample(37)]),
                Answer(0x0097_9260, &[Bits(0x7b80_0001)]),
                Answer(0x0045_3700, &[Bits(0x8000_0000), Bits(0x0080_0001)]),
                Answer(0x005a_4320, &[Bits(1)]),
                Answer(0x0096_8630, &[At(33)]),
                Answer(0x008a_6650, &[Zero]),
                Slot(33, 0x428, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd0),
                Region(5, 0x10),
                Region(17, 0x10),
                Region(18, 4),
                Region(33, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3436_0000)),
                Set32(Member(5, 0), Bits(0x3436_0000)),
                Set32(Member(5, 8), Bits(0x8000_0001)),
                Set32(Member(5, 0xc), Bits(0xff80_0002)),
                Set32(Member(17, 0), At(18)),
                Set32(Member(17, 8), Bits(0xfba0_0200)),
                Set32(Member(17, 0xc), Bits(0x7f82_0000)),
                Set32(Global(0x0101_2054), Bits(0x8080_0001)),
                Answer(0x0099_0890, &[Bits(2)]),
                Answer(0x0098_8790, &[At(5), At(17)]),
                Answer(0x008b_e600, &[Bits(0x7f80_0001)]),
                Answer(0x008a_cbe0, &[Bits(0xff80_0002), Bits(0x0080_0001)]),
                Slot(18, 0x428, &[Bits(8)]),
                Answer(0x0098_1990, &[Zero]),
                Answer(0x0058_6150, &[Sample(25), Sample(27)]),
                Answer(0x0097_9260, &[Bits(0x7b80_0001)]),
                Answer(0x0045_3700, &[Bits(0x8000_0000)]),
                Answer(0x005a_4320, &[Bits(1)]),
                Answer(0x0096_8630, &[At(33)]),
                Answer(0x008a_6650, &[Zero]),
                Slot(33, 0x428, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn destruct_paths() {
    Diff::new(entry!(0x0099_1310, combat_behavior::destruct(Ptr, u8)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x3c),
                    Region(13, 4),
                    Region(15, 4),
                    Region(17, 4),
                    Region(19, 4),
                    Set32(Member(0, 0x18), At(13)),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), At(19)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Zero]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(13, 0, &[Sample(14)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Slot(19, 0, &[Sample(21)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(13, 4),
                    Region(15, 4),
                    Region(17, 4),
                    Region(19, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), At(13)),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), At(19)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(13, 0, &[Sample(14)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Slot(19, 0, &[Sample(21)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(13, 4),
                    Region(15, 4),
                    Region(17, 4),
                    Region(19, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), At(13)),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), At(19)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0098_6b70, &[Sample(5)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(13, 0, &[Sample(14)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Slot(19, 0, &[Sample(21)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(13, 4),
                    Region(15, 4),
                    Region(17, 4),
                    Region(19, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), At(13)),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), At(19)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(13, 0, &[Sample(14)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Slot(19, 0, &[Sample(21)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(15, 4),
                    Region(17, 4),
                    Region(19, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), At(19)),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Slot(19, 0, &[Sample(21)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(15, 4),
                    Region(17, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(15, 4),
                    Region(17, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x3c),
                    Region(3, 8),
                    Region(15, 4),
                    Region(17, 4),
                    Region(24, 4),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Bits(0x8000_0000)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x14), At(15)),
                    Set32(Member(0, 0x1c), At(17)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                    Answer(0x0065_8930, &[Bits(0x100), Bits(3), Bits(1)]),
                    Answer(0x0099_14d0, &[Sample(6)]),
                    Answer(0x005e_03d0, &[Sample(12)]),
                    Slot(15, 0, &[Sample(16)]),
                    Slot(17, 0, &[Sample(18)]),
                    Answer(0x0043_8af0, &[Sample(20)]),
                    Answer(0x0096_11e0, &[Bits(0x8000_0000), At(24)]),
                    Slot(24, 0xe8, &[Sample(25)]),
                    Answer(0x0066_b0d0, &[Sample(26)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn invoke_member_at_paths() {
    Diff::new(entry!(0x0099_1dc0, combat_behavior::invoke_member_at(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0065_8930, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x0065_8930, &[Bits(0x0200_0000), Bits(3), Bits(2)]),
                    Answer(0x0099_0890, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(2, 8),
                    Region(5, 4),
                    Region(8, 4),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0), Bits(0x0400_0000)),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x0065_8930, &[Bits(0x0200_0000), Bits(3), Bits(2)]),
                    Answer(0x0099_0890, &[Bits(3), Bits(3), Bits(1), Zero]),
                    Answer(0x0090_3600, &[At(5), At(8)]),
                    Slot(5, 0x430, &[Sample(6)]),
                    Slot(8, 0x430, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_manager_split_player_combat_group_paths() {
    Diff::new(entry!(0x0099_1f80, combat_behavior::combat_manager_split_player_combat_group(Ptr, Ptr) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4), Sample(6)]), Answer(0x0099_0890, &[Bits(2), Zero]), Answer(0x0099_1e80, &[Sample(7), Sample(35)]), Answer(0x0098_67d0, &[Sample(8), Sample(36)]), Slot(2,0x3fc, &[Sample(9)]), Answer(0x0098_6740, &[Sample(10)]), Answer(0x0098_6410, &[Sample(34)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4)]), Answer(0x0099_0890, &[Zero]), Answer(0x0098_6410, &[Sample(34)]), Answer(0x0099_1e80, &[Sample(35)]), Answer(0x0098_67d0, &[Sample(36)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Region(12,0x10), Region(23,0x10), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4), Sample(6)]), Answer(0x0099_0890, &[Bits(0x800), Bits(0x0004_0000), Bits(3), Bits(1)]), Answer(0x0099_1e80, &[Sample(7), Sample(35)]), Answer(0x0098_67d0, &[Sample(8), Zero, Zero, Sample(36)]), Slot(2,0x3fc, &[Sample(9)]), Answer(0x0098_6740, &[Sample(10)]), Answer(0x0090_3600, &[At(12), At(23)]), Answer(0x0056_6950, &[Bits(1), Bits(1)]), Answer(0x0047_4cb0, &[Bits(1), Bits(1)]), Slot(12,0x130, &[Sample(18)]), Answer(0x005b_5e40, &[Sample(21), Sample(32)]), Slot(23,0x130, &[Sample(29)]), Answer(0x0098_6410, &[Sample(34)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Region(12,0x10), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4), Sample(6)]), Answer(0x0099_0890, &[Bits(0x800), Bits(0x0004_0000), Bits(3), Bits(1)]), Answer(0x0099_1e80, &[Sample(7), Sample(35)]), Answer(0x0098_67d0, &[Sample(8), Zero, Sample(36)]), Slot(2,0x3fc, &[Sample(9)]), Answer(0x0098_6740, &[Sample(10)]), Answer(0x0090_3600, &[At(12), Bits(0x3447_0000)]), Answer(0x0056_6950, &[Bits(1), Zero]), Answer(0x0047_4cb0, &[Bits(1)]), Slot(12,0x130, &[Sample(18)]), Answer(0x005b_5e40, &[Sample(21)]), Answer(0x0098_6410, &[Sample(34)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Region(12,0x10), Region(23,4), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4), Sample(6), Sample(26)]), Answer(0x0099_0890, &[Bits(0x800), Bits(0x0004_0000), Bits(3), Bits(1)]), Answer(0x0099_1e80, &[Sample(7), Sample(35)]), Answer(0x0098_67d0, &[Sample(8), Zero, Bits(0x40), Sample(36)]), Slot(2,0x3fc, &[Sample(9)]), Answer(0x0098_6740, &[Sample(10)]), Answer(0x0090_3600, &[At(12), At(23)]), Answer(0x0056_6950, &[Bits(1), Bits(0x80)]), Answer(0x0047_4cb0, &[Bits(1)]), Slot(12,0x130, &[Sample(18)]), Answer(0x005b_5e40, &[Sample(21)]), Slot(23,0x3fc, &[Sample(27)]), Answer(0x0098_6410, &[Sample(34)])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Region(12,0x10), Region(23,4), Set32(Global(0x011d_ea3c),At(2)), Slot(2,0x3f8, &[Sample(3)]), Answer(0x0098_69a0, &[Sample(4), Sample(6), Sample(26)]), Answer(0x0099_0890, &[Bits(0x800), Bits(0x0004_0000), Bits(3), Bits(1)]), Answer(0x0099_1e80, &[Sample(7), Sample(35)]), Answer(0x0098_67d0, &[Sample(8), Zero, Bits(0x40), Sample(36)]), Slot(2,0x3fc, &[Sample(9)]), Answer(0x0098_6740, &[Sample(10)]), Answer(0x0090_3600, &[At(12), At(23)]), Answer(0x0056_6950, &[Bits(1), Bits(0x80)]), Answer(0x0047_4cb0, &[Zero]), Answer(0x0055_d520, &[Sample(19)]), Answer(0x005b_5e40, &[Sample(21)]), Slot(23,0x3fc, &[Sample(27)]), Answer(0x0098_6410, &[Sample(34)])]], false).run().assert_same();
}

#[test]
fn combatmanager_invoke_object_test_paths() {
    Diff::new(entry!(
        0x0099_2920,
        combat_behavior::combatmanager_invoke_object_test(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Set32(Global(0x011d_df38), Sample(2)),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x20),
                Set32(Global(0x011d_df38), Sample(2)),
                Answer(0x0042_ce10, &[Zero]),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x0065_8930, &[Zero]),
                Answer(0x0099_2a30, &[Sample(13)]),
                Answer(0x009a_41e0, &[Sample(15)]),
                Answer(0x009a_51e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x18),
                Set32(Global(0x011d_df38), Sample(2)),
                Answer(0x0042_ce10, &[Zero]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x0065_8930, &[Zero]),
                Answer(0x009a_51e0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x18),
                Region(6, 8),
                Set32(Global(0x011d_df38), Sample(2)),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0), Zero),
                Set32(Member(6, 4), Bits(1)),
                Answer(0x0042_ce10, &[Zero]),
                Slot(1, 0x100, &[Zero]),
                Answer(0x0065_8930, &[Bits(0x8000_0000), Bits(2), Bits(1)]),
                Answer(0x0098_7820, &[Sample(11)]),
                Answer(0x009a_51e0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_t_map_base_actor_int64_get_next_paths() {
    Diff::new(entry!(
        0x0099_3a80,
        combat_behavior::ni_t_map_base_actor_int64_get_next(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x10),
                Region(2, 4),
                Region(3, 8),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x10),
                Region(2, 4),
                Region(3, 8),
                Region(0, 8),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(3)),
                Slot(0, 4, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x10),
                Region(2, 4),
                Region(3, 8),
                Region(0, 0xc),
                Region(14, 0x1c),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(7)),
                Set32(Member(0, 8), At(14)),
                Set32(Member(14, 0x14), Zero),
                Set32(Member(14, 0x18), Zero),
                Slot(0, 4, &[Bits(4)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x10),
                Region(2, 4),
                Region(3, 8),
                Region(0, 0xc),
                Region(14, 0x18),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0), Zero),
                Set32(Member(0, 4), Bits(7)),
                Set32(Member(0, 8), At(14)),
                Set32(Member(14, 0x14), Bits(0x0020_0000)),
                Slot(0, 4, &[Bits(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_update_offset_paths() {
    Diff::new(entry!(
        0x009a_e280,
        combat_behavior::explosion_update_offset(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0082_2510, &[Zero])],
            &[
                Arguments(&[Zero]),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(3)]),
                Answer(0x0045_43c0, &[Zero]),
            ],
            &[
                Arguments(&[Zero]),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(11, 4),
                Region(0, 0xa4),
                Region(21, 4),
                Set32(Member(0, 0xa0), At(21)),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(3), Sample(22)]),
                Answer(0x0045_43c0, &[Bits(0x8000_0000), Sample(23)]),
                Answer(0x0056_e090, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Bits(1), Bits(1)]),
                Answer(0x0064_4930, &[Sample(7)]),
                Answer(0x0056_e950, &[Sample(8)]),
                Answer(0x004a_e750, &[Sample(9)]),
                Answer(0x005d_be10, &[Sample(10)]),
                Answer(0x0062_2290, &[At(11)]),
                Slot(0, 0x1d0, &[Bits(1), Sample(14)]),
                Answer(0x0046_1130, &[Sample(15)]),
                Answer(0x009a_e4a0, &[Sample(16)]),
                Answer(0x0056_e2d0, &[Sample(19)]),
                Answer(0x0066_b0d0, &[Sample(20)]),
                Slot(21, 0x9c, &[Sample(24)]),
                Answer(0x0056_ea90, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(11, 4),
                Region(0, 0xa4),
                Region(21, 4),
                Set32(Member(0, 0xa0), At(21)),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(3), Sample(22)]),
                Answer(0x0045_43c0, &[Bits(0x8000_0000), Sample(23)]),
                Answer(0x0056_e090, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Zero, Bits(1)]),
                Answer(0x004a_e750, &[Sample(9)]),
                Answer(0x005d_be10, &[Sample(10)]),
                Answer(0x0062_2290, &[At(11)]),
                Slot(0, 0x1d0, &[Bits(1), Sample(14)]),
                Answer(0x0046_1130, &[Sample(15)]),
                Answer(0x009a_e4a0, &[Sample(16)]),
                Answer(0x0056_e2d0, &[Sample(19)]),
                Answer(0x0066_b0d0, &[Sample(20)]),
                Slot(21, 0x9c, &[Sample(24)]),
                Answer(0x0056_ea90, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(11, 4),
                Region(0, 0xa4),
                Region(21, 4),
                Set32(Member(0, 0xa0), At(21)),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(3), Sample(22)]),
                Answer(0x0045_43c0, &[Bits(0x8000_0000), Sample(23)]),
                Answer(0x0056_e090, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Zero, Bits(1)]),
                Answer(0x004a_e750, &[Sample(9)]),
                Answer(0x005d_be10, &[Sample(10)]),
                Answer(0x0062_2290, &[At(11)]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0056_e120, &[Sample(17)]),
                Answer(0x0056_e2d0, &[Sample(19)]),
                Answer(0x0066_b0d0, &[Sample(20)]),
                Slot(21, 0x9c, &[Sample(24)]),
                Answer(0x0056_ea90, &[Sample(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(11, 4),
                Region(0, 0xa4),
                Region(21, 4),
                Set32(Member(0, 0xa0), At(21)),
                Answer(0x0082_2510, &[Bits(0x80)]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(3), Sample(22)]),
                Answer(0x0045_43c0, &[Bits(0x8000_0000), Sample(23)]),
                Answer(0x0056_e090, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Zero, Zero]),
                Answer(0x004a_e750, &[Sample(9)]),
                Answer(0x005d_be10, &[Sample(10)]),
                Answer(0x0062_2290, &[At(11)]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0056_e120, &[Sample(17)]),
                Answer(0x0066_b0d0, &[Sample(20)]),
                Slot(21, 0x9c, &[Sample(24)]),
                Answer(0x0056_ea90, &[Sample(25)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_update_global_paths() {
    Diff::new(entry!(
        0x009a_fcc0,
        combat_behavior::explosion_update_global(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 0xa0), Zero),
                Answer(0x009b_0e00, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3452_0040)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_0000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(0x10)]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3452_0040)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3452_0040)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_0000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Zero]),
                Answer(0x004b_59f0, &[Bits(0x40)]),
                Answer(0x0051_7670, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x3452_0040)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2)]),
                Answer(0x008a_ce90, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x343a_0000)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2)]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x343a_0008)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_8000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Zero, Zero]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2)]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x343a_0008)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_8000)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Bits(0x1000), Bits(0x1000)]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2), Zero]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x343a_0008)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_8000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x1e68_fb3c)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Bits(0x1000), Bits(0x1000)]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2), Bits(8)]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
                Answer(0x009b_0f80, &[Bits(0x0004_86cd)]),
                Slot(0, 0x1f4, &[Sample(23)]),
                Answer(0x0045_bb80, &[Sample(24)]),
                Answer(0x0043_9ef0, &[Sample(25)]),
                Answer(0x0045_7990, &[Sample(26)]),
                Answer(0x009b_1510, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd6),
                Region(4, 8),
                Region(7, 4),
                Region(10, 4),
                Region(13, 4),
                Region(28, 8),
                Set32(Global(0x011d_ea3c), Bits(0x343a_0008)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(4, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0xc8), Bits(0x343a_8000)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x3e68_fb3c)),
                Set32(Member(28, 4), Zero),
                Answer(0x009b_0e00, &[Bits(0x1000), Bits(0x1000)]),
                Answer(0x009a_fed0, &[At(4), Sample(6), At(28)]),
                Answer(0x0062_9ab0, &[At(7), At(13)]),
                Answer(0x004b_5820, &[Sample(9)]),
                Answer(0x0056_f930, &[At(10)]),
                Slot(10, 0x100, &[Bits(2), Bits(8)]),
                Answer(0x008a_ce90, &[Zero]),
                Answer(0x004b_59f0, &[Zero]),
                Answer(0x009b_0f80, &[Bits(0x0004_86cd)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn vats_update_p_camera_paths() {
    Diff::new(entry!(
        0x009c_8b90,
        combat_behavior::vats_update_p_camera(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x20),
                Set32(Member(0, 0x10), Bits(0x0002_0000)),
                Answer(0x0063_9b40, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0x20),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0063_9b40, &[Bits(1)]),
                Slot(1, 0x1d0, &[Sample(4)]),
                Answer(0x0058_cbc0, &[Sample(5)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x20),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0063_9b40, &[Bits(1)]),
                Answer(0x0058_cbc0, &[Sample(5)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x20),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0063_9b40, &[Bits(1)]),
                Answer(0x0058_cbc0, &[Sample(5)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0058_ccf0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0063_9b40, &[Bits(1)]),
                Slot(1, 0x1d0, &[Sample(4), Sample(7)]),
                Answer(0x0058_cbc0, &[Sample(5)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0058_ccf0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackmelee_invoke_word_at_10_paths() {
    Diff::new(entry!(
        0x009c_df80,
        combat_behavior::combatprocedureattackmelee_invoke_word_at_10(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0044_edb0, &[Zero])],
            &[
                Arguments(&[Zero]),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[Zero]),
                Answer(0x009c_fd20, &[Bits(0xff80_9010)]),
                Answer(0x009c_e560, &[Sample(5)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Zero]),
                Answer(0x009c_d410, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Set32(Member(12, 0), Bits(0xbf90_7df8)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xff80_9010)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Bits(1)]),
                Answer(0x0097_f2d0, &[Zero]),
                Answer(0x009c_efd0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Region(12, 4),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0x4380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x009c_e190, &[Sample(15)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Region(12, 4),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0x4380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x0082_5c00, &[Bits(0x8000)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Region(12, 4),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Zero]),
                Answer(0x009c_efd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Bits(4)]),
                Answer(0x0097_f2d0, &[Bits(0x40)]),
                Answer(0x008b_3bf0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10), Sample(22)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Bits(4)]),
                Answer(0x0097_f2d0, &[Bits(0x40)]),
                Answer(0x008b_3bf0, &[Zero]),
                Answer(0x008b_3840, &[Bits(1)]),
                Answer(0x009a_6770, &[Sample(21)]),
                Answer(0x0043_9ef0, &[Sample(23)]),
                Answer(0x0058_9850, &[Sample(24)]),
                Answer(0x009c_efd0, &[Zero]),
                Answer(0x009c_e5b0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Bits(4)]),
                Answer(0x0097_f2d0, &[Bits(0x40)]),
                Answer(0x008b_3bf0, &[Zero]),
                Answer(0x008b_3840, &[Zero]),
                Answer(0x009c_e5b0, &[Sample(26)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Set32(Member(12, 0), Bits(0x8200)),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Zero]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12)]),
                Answer(0x009c_f030, &[Bits(4)]),
                Answer(0x0097_f2d0, &[Zero]),
                Answer(0x009c_efd0, &[Bits(0x10)]),
                Answer(0x009c_d410, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 4),
                Region(12, 4),
                Region(0, 8),
                Region(28, 4),
                Set32(Member(12, 0), Bits(0x8200)),
                Set32(Member(28, 0), Zero),
                Answer(0x0044_edb0, &[Bits(3)]),
                Answer(0x0099_6de0, &[Sample(2)]),
                Answer(0x0099_6e00, &[At(3)]),
                Answer(0x009c_fd20, &[Bits(0xc380_0008)]),
                Answer(0x009c_e560, &[Sample(5), Sample(9)]),
                Answer(0x0088_46e0, &[Bits(2)]),
                Answer(0x008b_3bd0, &[Bits(8)]),
                Slot(3, 0x1f4, &[Sample(10)]),
                Answer(0x009a_68b0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(12), At(28)]),
                Answer(0x009c_f030, &[Bits(4)]),
                Answer(0x0097_f2d0, &[Zero]),
                Answer(0x009c_efd0, &[Bits(0x10)]),
                Answer(0x009c_f570, &[Sample(30)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn check_movement_restrictions_distance_paths() {
    Diff::new(entry!(
        0x009c_fc90,
        combat_behavior::check_movement_restrictions_distance(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0052_5420, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(7, 4),
                Region(9, 4),
                Set32(Member(7, 0), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x0052_5420, &[Zero]),
                Answer(0x0099_6de0, &[At(2)]),
                Slot(2, 0x1f4, &[Sample(3)]),
                Answer(0x0046_0140, &[Sample(4)]),
                Answer(0x0043_9ef0, &[Sample(5)]),
                Answer(0x004a_7290, &[Zero]),
                Answer(0x0040_3e20, &[At(7), At(9)]),
                Answer(0x009c_fc00, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Region(7, 4),
                Region(9, 4),
                Set32(Member(7, 0), Bits(0xbf80_0000)),
                Set32(Member(9, 0), Bits(0xbf80_0000)),
                Answer(0x0052_5420, &[Zero]),
                Answer(0x0099_6de0, &[At(2)]),
                Slot(2, 0x1f4, &[Sample(3)]),
                Answer(0x0046_0140, &[Sample(4)]),
                Answer(0x0043_9ef0, &[Sample(5)]),
                Answer(0x004a_7290, &[Bits(0xbf80_0000)]),
                Answer(0x0040_3e20, &[At(7), At(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn display_debug_text_paths() {
    Diff::new(entry!(
        0x009d_3470,
        combat_behavior::display_debug_text(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(3)),
                Slot(
                    1,
                    0x14,
                    &[
                        Sample(11),
                        Sample(14),
                        Sample(18),
                        Sample(32),
                        Sample(36),
                        Sample(40),
                    ],
                ),
                Answer(0x006b_9130, &[Sample(12), Sample(16), Sample(30)]),
                Answer(0x0043_5e00, &[Sample(13), Sample(17), Sample(31)]),
                Answer(0x0097_fa50, &[Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(3)),
                Slot(
                    1,
                    0x14,
                    &[Sample(11), Sample(14), Sample(32), Sample(36), Sample(40)],
                ),
                Answer(0x006b_9130, &[Sample(12), Sample(30)]),
                Answer(0x0043_5e00, &[Sample(13), Sample(31)]),
                Answer(0x0097_fa50, &[Zero, Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Zero),
                Slot(1, 0x14, &[Sample(5), Sample(32), Sample(36), Sample(40)]),
                Answer(0x0097_fa50, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(30)]),
                Answer(0x0043_5e00, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Slot(
                    1,
                    0x14,
                    &[Sample(6), Sample(9), Sample(32), Sample(36), Sample(40)],
                ),
                Answer(0x006b_9130, &[Sample(7), Sample(30)]),
                Answer(0x0043_5e00, &[Sample(8), Sample(31)]),
                Answer(0x0097_fa50, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(2)),
                Slot(1, 0x14, &[Sample(10), Sample(32), Sample(36), Sample(40)]),
                Answer(0x0097_fa50, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(30)]),
                Answer(0x0043_5e00, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(4)),
                Slot(
                    1,
                    0x14,
                    &[Sample(19), Sample(22), Sample(32), Sample(36), Sample(40)],
                ),
                Answer(0x006b_9130, &[Sample(20), Sample(30)]),
                Answer(0x0043_5e00, &[Sample(21), Sample(31)]),
                Answer(0x0097_fa50, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(5)),
                Slot(1, 0x14, &[Sample(23), Sample(32), Sample(36), Sample(40)]),
                Answer(0x0097_fa50, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(30)]),
                Answer(0x0043_5e00, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(6)),
                Slot(1, 0x14, &[Sample(24), Sample(32), Sample(36), Sample(40)]),
                Answer(0x0097_fa50, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(30)]),
                Answer(0x0043_5e00, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(7)),
                Slot(
                    1,
                    0x14,
                    &[Sample(25), Sample(28), Sample(32), Sample(36), Sample(40)],
                ),
                Answer(0x006b_9130, &[Sample(26), Sample(30)]),
                Answer(0x0043_5e00, &[Sample(27), Sample(31)]),
                Answer(0x0097_fa50, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x807)),
                Answer(0x0097_fa50, &[Bits(1)]),
                Answer(0x006b_9130, &[Sample(30)]),
                Answer(0x0043_5e00, &[Sample(31)]),
                Slot(1, 0x14, &[Sample(32), Sample(36), Sample(40)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Region(1, 4),
                Set32(Member(0, 0x10), Bits(0x807)),
                Answer(0x0097_fa50, &[Zero]),
                Slot(1, 0x14, &[Sample(36), Sample(40)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureengagetarget_test_controller_byte_d4_paths() {
    Diff::new(entry!(0x009d_4f50, combat_behavior::combatprocedureengagetarget_test_controller_byte_d4(Ptr) -> bool)).with_paths(&[&[Arguments(&[At(0)]), Region(0,8), Answer(0x0099_8a30, &[Zero])], &[Arguments(&[At(0)]), Region(0,8), Region(3,4), Region(4,0xc), Region(8,4), Region(9,0xc), Set32(Global(0x0108_e058),Sample(15)), Set32(Global(0x0108_e05c),Sample(16)), Answer(0x0099_8a30, &[Bits(1)]), Answer(0x0040_30b0, &[At(3)]), Slot(3,0x1f4, &[At(4)]), Answer(0x0097_ae90, &[At(8)]), Slot(8,0x1f4, &[At(9)]), Answer(0x0043_9ef0, &[Sample(13)]), Answer(0x004a_7290, &[Sample(14)])]], true).run().assert_same();
}

#[test]
fn detailedactorpathhandler_initialize_globals_paths() {
    Diff::new(
        entry!(0x009e_54a0, combat_behavior::detailedactorpathhandler_initialize_globals() -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[Zero]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), Zero),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Region(19, 4),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero]),
                Slot(19, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Region(19, 4),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero, Bits(1)]),
                Slot(19, 0x1d0, &[Bits(0x0008_0000)]),
                Answer(0x0093_06d0, &[Bits(0x0400_0000)]),
                Answer(0x0055_2470, &[Zero]),
                Answer(0x0096_a610, &[Sample(28)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Region(19, 4),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero, Bits(1)]),
                Slot(19, 0x1d0, &[Bits(0x0008_0000)]),
                Answer(0x0093_06d0, &[Zero]),
                Answer(0x0096_a610, &[Sample(28)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Region(19, 4),
                Region(26, 4),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(26, 0), Bits(0x2404)),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero, Bits(1)]),
                Slot(19, 0x1d0, &[Bits(0x0008_0000)]),
                Answer(0x0093_06d0, &[Bits(0x0800_0000), Sample(24)]),
                Answer(0x0055_2470, &[Bits(0x20)]),
                Answer(0x008a_3b50, &[Zero]),
                Answer(0x0040_3e20, &[At(26)]),
                Answer(0x0096_a610, &[Sample(28)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 8),
                Region(8, 4),
                Region(18, 8),
                Region(19, 4),
                Region(26, 4),
                Set32(Global(0x011f_2aa4), Zero),
                Set32(Global(0x011f_2a9c), Sample(5)),
                Set32(Global(0x011f_2aa0), Sample(7)),
                Set32(Member(2, 0), At(8)),
                Set32(Member(2, 4), At(18)),
                Set32(Member(18, 0), At(19)),
                Set32(Member(26, 0), Bits(0x8000_2404)),
                Set32(Member(18, 4), Zero),
                Answer(0x0082_5c00, &[Bits(0x4000)]),
                Answer(0x0096_e290, &[At(2)]),
                Answer(0x005e_03d0, &[Sample(3)]),
                Answer(0x005a_e380, &[Sample(4)]),
                Answer(0x0096_ad30, &[Sample(6)]),
                Slot(8, 0x1d0, &[Bits(4)]),
                Answer(0x007f_f8e0, &[Zero, Bits(1)]),
                Slot(19, 0x1d0, &[Bits(0x0008_0000)]),
                Answer(0x0093_06d0, &[Bits(0x0800_0000), Sample(24)]),
                Answer(0x0055_2470, &[Bits(0x20)]),
                Answer(0x008a_3b50, &[Zero]),
                Answer(0x0040_3e20, &[At(26)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_2aa4), Zero),
                Answer(0x0082_5c00, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn patrol_actor_package_data_resume_repeatable_patrol_paths() {
    Diff::new(entry!(
        0x009f_31c0,
        combat_behavior::patrol_actor_package_data_resume_repeatable_patrol(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x009f_30d0, &[Sample(4)]),
                Answer(0x009f_3390, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Region(6, 4),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(0x8000_0001)),
                Set32(Global(0x0101_6970), Bits(0x801c_2000)),
                Answer(0x009f_30d0, &[Sample(4)]),
                Answer(0x009f_3390, &[At(6)]),
                Slot(6, 0x1f4, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Region(6, 4),
                Region(14, 4),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Global(0x0101_6970), Bits(0x801c_2000)),
                Answer(0x009f_30d0, &[Sample(4)]),
                Answer(
                    0x009f_3390,
                    &[At(6), Bits(0x0010_0000), At(14), Bits(2), Zero],
                ),
                Slot(6, 0x1f4, &[Sample(7)]),
                Answer(0x009f_2ea0, &[Sample(10), Sample(19)]),
                Answer(0x005d_43c0, &[Bits(0x8000_0000), Bits(0x400)]),
                Answer(0x0042_f3d0, &[Bits(0x10), Bits(0x10)]),
                Slot(14, 0x1f4, &[Sample(15)]),
                Answer(0x0043_9ef0, &[Sample(16), Sample(17)]),
                Answer(0x0059_5c80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Region(6, 4),
                Region(14, 4),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Global(0x0101_6970), Bits(0x801c_2000)),
                Answer(0x009f_30d0, &[Sample(4)]),
                Answer(0x009f_3390, &[At(6), Bits(0x0010_0000), At(14), Zero, Zero]),
                Slot(6, 0x1f4, &[Sample(7)]),
                Answer(0x009f_2ea0, &[Sample(10), Sample(19)]),
                Answer(0x005d_43c0, &[Bits(0x8000_0000)]),
                Answer(0x0042_f3d0, &[Bits(0x10)]),
                Slot(14, 0x1f4, &[Sample(15)]),
                Answer(0x0043_9ef0, &[Sample(16), Sample(17)]),
                Answer(0x0059_5c80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Region(6, 4),
                Region(14, 4),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Global(0x0101_6970), Bits(0x801c_2000)),
                Answer(0x009f_30d0, &[Sample(4)]),
                Answer(0x009f_3390, &[At(6), Bits(0x0010_0000), At(14), Bits(1)]),
                Slot(6, 0x1f4, &[Sample(7)]),
                Answer(0x009f_2ea0, &[Sample(10), Sample(19)]),
                Answer(0x005d_43c0, &[Bits(0x8000_0000), Bits(0x400)]),
                Answer(0x0042_f3d0, &[Bits(0x10), Zero]),
                Slot(14, 0x1f4, &[Sample(15)]),
                Answer(0x0043_9ef0, &[Sample(16), Sample(17)]),
                Answer(0x0059_5c80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Region(6, 4),
                Region(23, 4),
                Set32(Member(0, 0x10), Bits(0x0008_0000)),
                Set32(Member(0, 0x24), Bits(2)),
                Set32(Global(0x0101_6970), Bits(0x3ffb_bfcb)),
                Answer(0x009f_30d0, &[Sample(4), Sample(28)]),
                Answer(0x009f_3390, &[At(6), Bits(0x0010_0000), Zero, At(23)]),
                Slot(6, 0x1f4, &[Sample(7)]),
                Answer(0x009f_2ea0, &[Sample(10), Sample(19)]),
                Answer(0x005d_43c0, &[Bits(0x8000_0000)]),
                Answer(0x0042_f3d0, &[Zero]),
                Slot(23, 0x1f4, &[Sample(24)]),
                Answer(0x0043_9ef0, &[Sample(25), Sample(26)]),
                Answer(0x0059_5c80, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn sandboxpackage_test_actor_get_anim_action_paths() {
    Diff::new(entry!(0x009f_4300, combat_behavior::sandboxpackage_test_actor_get_anim_action(Ptr, Ptr, bool) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero, Bits(1)]), Region(0,0xc), Set32(Member(0,8),Bits(4)), Answer(0x008a_7570, &[Bits(0xc)])], &[Arguments(&[At(0), Zero, Bits(1)]), Region(0,0xc), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0xc)])], &[Arguments(&[At(0), Zero, Bits(1)]), Region(0,0xc), Set32(Member(0,8),Bits(2))], &[Arguments(&[At(0), At(1), Bits(1)]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x8000_000c)]), Slot(1,0x1e4, &[Bits(1)]), Answer(0x0049_85f0, &[Bits(1)]), Answer(0x0049_8cf0, &[Zero])], &[Arguments(&[At(0), At(1), Bits(1)]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Bits(1)]), Answer(0x0049_85f0, &[Bits(1)]), Answer(0x0049_8cf0, &[Zero])], &[Arguments(&[At(0), At(1), Bits(1)]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Zero])], &[Arguments(&[At(0), At(1), Bits(1)]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Bits(0x0008_0000)]), Answer(0x0049_85f0, &[Zero])], &[Arguments(&[At(0), At(1), Zero]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Bits(0x0008_0000)]), Answer(0x0049_85f0, &[Bits(0x80)])], &[Arguments(&[At(0), At(1), Bits(0x80)]), Region(0,0xc), Region(1,4), Set32(Member(0,8),Zero), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Bits(0x0008_0000)]), Answer(0x0049_85f0, &[Bits(0x80)]), Answer(0x0049_8cf0, &[Bits(0x8000_0000)]), Answer(0x0080_41a0, &[Bits(3)])], &[Arguments(&[At(0), At(1), Bits(0x80)]), Region(0,0xc), Region(1,0x6c), Region(9,4), Set32(Member(0,8),Zero), Set32(Member(1,0x68),At(9)), Answer(0x008a_7570, &[Bits(0x4000_000c)]), Slot(1,0x1e4, &[Bits(0x0008_0000)]), Answer(0x0049_85f0, &[Bits(0x80)]), Answer(0x0049_8cf0, &[Bits(0x8000_0000)]), Answer(0x0080_41a0, &[Bits(0x8000_0003)]), Slot(9,0x394, &[Sample(10)])]], false).run().assert_same();
}

#[test]
fn actor_value_cache_set_cached_actor_value_out_of_date_paths() {
    Diff::new(entry!(
        0x008c_6f40,
        combat_behavior::actor_value_cache_set_cached_actor_value_out_of_date(Ptr, i32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x4000_0000)])],
            &[Arguments(&[Zero, Bits(0xc000_0000)])],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0x11),
                Answer(0x008c_6f70, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_linear_task_thread_run_linear_tasks_paths() {
    Diff::new(entry!(
        0x008c_7190,
        combat_behavior::ai_linear_task_thread_run_linear_tasks(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Bits(0x00ff_3d00)),
                Answer(0x00ff_3d00, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_linear_task_thread_manager_create_threads_paths() {
    Diff::new(entry!(
        0x008c_7290,
        combat_behavior::ai_linear_task_thread_manager_create_threads(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Region(41, 4),
                Region(43, 4),
                Region(46, 4),
                Set32(Member(41, 0), Bits(3)),
                Set32(Global(0x011d_fa10), Sample(54)),
                Answer(
                    0x00fd_f0cc,
                    &[
                        Sample(1),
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
                        Sample(25),
                        Sample(27),
                        Sample(29),
                        Sample(31),
                        Sample(33),
                        Sample(35),
                        Sample(37),
                        Sample(39),
                    ],
                ),
                Answer(0x0043_d4d0, &[At(41), At(43), At(46)]),
                Answer(0x008c_74d0, &[Sample(45), Sample(48)]),
                Answer(0x0059_bb30, &[Sample(53)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Region(41, 4),
                Region(49, 4),
                Set32(Member(41, 0), Bits(0x8000_0003)),
                Set32(Global(0x011d_fa10), Sample(54)),
                Answer(
                    0x00fd_f0cc,
                    &[
                        Sample(1),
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
                        Sample(25),
                        Sample(27),
                        Sample(29),
                        Sample(31),
                        Sample(33),
                        Sample(35),
                        Sample(37),
                        Sample(39),
                    ],
                ),
                Answer(0x0043_d4d0, &[At(41), At(49)]),
                Answer(0x008c_74d0, &[Sample(51)]),
                Answer(0x0059_bb30, &[Sample(53)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_thread_manager_add_thread_paths() {
    Diff::new(entry!(
        0x008c_9ae0,
        combat_behavior::ai_task_thread_manager_add_thread(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x4af0_0000)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x008c_9bd0, &[Sample(4)]),
                Answer(0x00aa_6430, &[Sample(6)]),
                Answer(0x00aa_6550, &[Sample(7)]),
                Answer(0x00aa_6540, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x00aa_6430, &[Sample(6)]),
                Answer(0x00aa_6550, &[Sample(7)]),
                Answer(0x00aa_6540, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ai_task_queue_dequeue_paths() {
    Diff::new(entry!(0x008c_9cf0, combat_behavior::ai_task_queue_dequeue(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x48),
                    Set32(Member(0, 0x40), Bits(1)),
                    Set32(Member(0, 0x44), Bits(4)),
                    Answer(0x0045_38a0, &[Sample(1)]),
                    Answer(0x0045_38c0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(0x8000_0001)),
                    Answer(0x0045_38a0, &[Sample(1)]),
                    Answer(0x0045_38c0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x40), Bits(1)),
                    Set32(Member(0, 0x44), Bits(0x10)),
                    Answer(0x0045_38a0, &[Sample(1)]),
                    Answer(0x0045_38c0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn message_pool_push_free_node_paths() {
    Diff::new(entry!(
        0x008c_a8d0,
        combat_behavior::message_pool_push_free_node(Ptr, Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xc),
                Region(5, 0x10),
                Set32(Member(1, 0), At(5)),
                Answer(0x0043_b460, &[Zero, Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0xc),
                Region(5, 0x10),
                Set32(Member(1, 0), At(5)),
                Answer(0x0043_b460, &[Bits(2), Bits(1), Zero, Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn message_pool_pop_free_node_paths() {
    Diff::new(entry!(0x008c_a940, combat_behavior::message_pool_pop_free_node(Ptr, Ptr) -> bool))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0043_b460, &[Zero, Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0043_b460, &[Bits(0x8000_0000), Bits(1), Zero, Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Region(5, 0x10),
                    Set32(Member(0, 8), At(5)),
                    Answer(0x0043_b460, &[Bits(0x8000_0000), Bits(1), Zero, Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn creature_query_get_base_object_paths() {
    Diff::new(entry!(0x008d_47f0, combat_behavior::creature_query_get_base_object(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(5, 4),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Answer(0x0041_81e0, &[Bits(1)]),
                    Answer(0x0082_1640, &[Zero]),
                    Answer(0x0040_3e20, &[At(5)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(5, 4),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Answer(0x0041_81e0, &[Zero]),
                    Answer(0x0040_3e20, &[At(5)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x3ff0_0000)),
                    Answer(0x0041_81e0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn high_process_temp_mod_actor_value_paths() {
    Diff::new(entry!(
        0x0090_0420,
        combat_behavior::high_process_temp_mod_actor_value(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3)]),
                Answer(0x0092_ce70, &[Sample(4)]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Bits(1)),
                Answer(0x0092_ce70, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_ce70, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x008c_6e90, &[Sample(8)]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_ce70, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_temp_mod_actor_value_ov2_paths() {
    Diff::new(entry!(
        0x0090_04f0,
        combat_behavior::high_process_temp_mod_actor_value_ov2(Ptr, u32, u32, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3)]),
                Answer(0x0092_cec0, &[Sample(4)]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Bits(1)),
                Answer(0x0092_cec0, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_cec0, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_cec0, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x008c_6e90, &[Sample(8)]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_damage_mod_actor_value_paths() {
    Diff::new(entry!(
        0x0090_05d0,
        combat_behavior::high_process_damage_mod_actor_value(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3)]),
                Answer(0x0090_7430, &[Sample(4)]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Bits(1)),
                Answer(0x0090_7430, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0090_7430, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0090_7430, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                Answer(0x008c_6e90, &[Sample(8)]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn high_process_damage_mod_actor_value_ov2_paths() {
    Diff::new(entry!(
        0x0090_06a0,
        combat_behavior::high_process_damage_mod_actor_value_ov2(Ptr, u32, u32, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3)]),
                Answer(0x0092_cf30, &[Sample(4)]),
                Answer(0x0040_6d70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Bits(1)),
                Answer(0x0092_cf30, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_cf30, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x008c_6e90, &[Sample(8)]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0092_cf30, &[Sample(4)]),
                Answer(0x0040_6d70, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x008c_6f40, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn remove_list_item_by_pointer_paths() {
    Diff::new(entry!(
        0x0090_5330,
        combat_behavior::remove_list_item_by_pointer(Ptr, Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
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
                Region(0, 8),
                Set32(Member(1, 0), Bits(0x0001_0000)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Set32(Member(1, 0), Bits(0x0001_0000)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Bits(0x0001_0000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Region(6, 8),
                Set32(Member(1, 0), Bits(0x0001_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(0x4001_0000)),
                Set32(Member(3, 0), Bits(0x4001_0000)),
                Set32(Member(3, 4), At(6)),
                Set32(Member(6, 0), Bits(0x0001_0000)),
                Answer(0x0047_02f0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x0001_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(0x4001_0000)),
                Set32(Member(3, 0), Bits(0x4001_0000)),
                Set32(Member(3, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(1, 0), Bits(0x0001_0000)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(0, 0), Bits(0x0001_0000)),
                Set32(Member(3, 0), Bits(0x0001_0000)),
                Set32(Member(3, 4), Zero),
                Answer(0x0047_02f0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_aim_sequence_paths() {
    Diff::new(entry!(
        0x0092_9570,
        combat_behavior::middle_high_process_set_aim_sequence(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Bits(1)]),
                Region(0, 0x1d8),
                Answer(0x0049_5480, &[Sample(4)]),
            ],
            &[Arguments(&[At(0), Bits(4), Zero]), Region(0, 0x1d8)],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x1c8),
                Answer(0x0049_5480, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn middlehighprocess_get_first_paths() {
    Diff::new(entry!(0x0092_a980, combat_behavior::middlehighprocess_get_first(u32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Bits(0x4000_0000)])],
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(2)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn middle_high_process_store_dismembered_limb_node_paths() {
    Diff::new(entry!(
        0x0092_b970,
        combat_behavior::middle_high_process_store_dismembered_limb_node(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x1f0)],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x220)],
            &[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0, 0x21c)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_last_hit_data_paths() {
    Diff::new(entry!(
        0x0092_c400,
        combat_behavior::middle_high_process_set_last_hit_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Bits(1)),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x244),
                Set32(Member(0, 0x240), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009b_4d90, &[Sample(4)]),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn middle_high_process_set_last_attack_hit_data_paths() {
    Diff::new(entry!(
        0x0092_c540,
        combat_behavior::middle_high_process_set_last_attack_hit_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x258),
                Set32(Member(0, 0x254), Bits(1)),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x258),
                Set32(Member(0, 0x254), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x258),
                Set32(Member(0, 0x254), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009b_4d90, &[Sample(4)]),
                Answer(0x009b_4ec0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_get_paths() {
    Diff::new(entry!(0x0093_7810, combat_behavior::modifierlist_get(f32, f32, u32) -> f64))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero, Zero])],
                &[Arguments(&[Zero, Zero, Bits(1)])],
                &[Arguments(&[Zero, Zero, Bits(2)])],
                &[Arguments(&[Bits(0xc000_0000), Bits(0x3f80_0000), Zero])],
                &[Arguments(&[Bits(0x4000_0000), Bits(0xbf80_0000), Bits(1)])],
                &[Arguments(&[Sample(0), Bits(0x3f80_0000), Bits(2)])],
                &[Arguments(&[Bits(0x3f80_0000), Bits(0x3f80_0000), Zero])],
                &[Arguments(&[Bits(0xbf80_0000), Bits(0xbf80_0000), Bits(1)])],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn modifierlist_update_free_paths() {
    Diff::new(entry!(
        0x0093_7f40,
        combat_behavior::modifierlist_update_free(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011e_0750), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011e_0750), Bits(0x8000_0000)),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011e_0750), Bits(0x8000_0000)),
                Set32(Member(0, 0), Bits(0x4000_0000)),
                Answer(0x0040_1030, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 8),
                Set32(Global(0x011e_0750), Bits(2)),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(2, 4), Bits(1)),
                Answer(0x0040_1030, &[Sample(4), Sample(6), Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 8),
                Set32(Global(0x011e_0750), Bits(2)),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0), Zero),
                Set32(Member(2, 4), Bits(1)),
                Answer(0x0040_1030, &[Sample(6), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn modifierlist_clear_paths() {
    Diff::new(entry!(
        0x0093_8060,
        combat_behavior::modifierlist_clear(Ptr, i32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x4000_0000)])],
            &[Arguments(&[Zero, Bits(0xc000_0000)])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Set32(Global(0x011e_061c), Bits(0x4000_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Region(2, 0x14),
                Set32(Member(0, 0), At(2)),
                Set32(Global(0x011e_061c), Bits(0xc000_0004)),
                Set32(Member(2, 0x10), Bits(1)),
                Answer(0x0040_1030, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Region(2, 0x14),
                Set32(Member(0, 0), At(2)),
                Set32(Global(0x011e_061c), Bits(0xc000_0004)),
                Set32(Member(2, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn player_character_preload_1st_person_anims_file_list_paths() {
    Diff::new(entry!(
        0x0095_ee80,
        combat_behavior::player_character_preload_1st_person_anims_file_list(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(6)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0040_3df0, &[Sample(2)]),
                Answer(
                    0x0040_6d30,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(8),
                        Sample(10),
                        Sample(12),
                        Sample(14),
                        Sample(16),
                        Sample(19),
                        Sample(21),
                        Sample(23),
                        Sample(25),
                        Sample(27),
                        Sample(29),
                    ],
                ),
                Answer(0x0040_ab30, &[Bits(1), Sample(20)]),
                Answer(
                    0x0060_0170,
                    &[
                        Sample(7),
                        Sample(9),
                        Sample(11),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                    ],
                ),
                Answer(0x0057_15d0, &[Sample(18)]),
                Answer(0x0040_4ee0, &[Sample(31)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011c_b6a0), Sample(6)),
                Answer(0x0040_4eb0, &[Sample(1)]),
                Answer(0x0040_3df0, &[Sample(2)]),
                Answer(
                    0x0040_6d30,
                    &[
                        Sample(3),
                        Sample(8),
                        Sample(10),
                        Sample(12),
                        Sample(14),
                        Sample(16),
                        Sample(19),
                        Sample(21),
                        Sample(23),
                        Sample(25),
                        Sample(27),
                        Sample(29),
                    ],
                ),
                Answer(0x0040_ab30, &[Zero, Sample(20)]),
                Answer(
                    0x0060_0170,
                    &[
                        Sample(7),
                        Sample(9),
                        Sample(11),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(22),
                        Sample(24),
                        Sample(26),
                        Sample(28),
                        Sample(30),
                    ],
                ),
                Answer(0x0057_15d0, &[Sample(18)]),
                Answer(0x0040_4ee0, &[Sample(31)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn procedure_get_procedure_count_paths() {
    Diff::new(entry!(0x0096_a820, combat_behavior::procedure_get_procedure_count(i32) -> i32))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set8(Global(0x011a_3fbd), Sample(1))],
                &[Arguments(&[Bits(0x8000_0008)])],
                &[Arguments(&[Bits(0x4000_0008)])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combataction_test_compare_text_paths() {
    Diff::new(
        entry!(0x0097_abd0, combat_behavior::combataction_test_compare_text(u32, f32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011a_4280), Sample(2)),
            Set32(Global(0x011a_428c), Sample(5)),
            Set32(Global(0x011a_4298), Sample(8)),
            Set32(Global(0x011a_42a4), Sample(11)),
            Set32(Global(0x011a_42b0), Sample(14)),
            Set32(Global(0x011a_42bc), Sample(17)),
            Set32(Global(0x011a_42c8), Sample(20)),
            Set32(Global(0x011a_42d4), Sample(23)),
            Set32(Global(0x011a_42e0), Sample(26)),
            Set32(Global(0x011a_42ec), Sample(29)),
            Set32(Global(0x011a_42f8), Sample(32)),
            Set32(Global(0x011a_4304), Sample(35)),
            Set32(Global(0x011a_4310), Sample(38)),
            Set32(Global(0x011a_431c), Sample(41)),
            Set32(Global(0x011a_4328), Sample(44)),
            Set32(Global(0x011a_4334), Sample(47)),
            Set32(Global(0x011a_4340), Sample(50)),
            Set32(Global(0x011a_4344), Sample(52)),
            Answer(
                0x0040_4dc0,
                &[
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Bits(1),
                    Zero,
                ],
            ),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_ranged_get_cost_paths() {
    Diff::new(entry!(0x0097_ae00, combat_behavior::combat_action_attack_ranged_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_ae90, &[Zero]), Answer(0x0097_9e40, &[Sample(11)]), Answer(0x0097_ac30, &[Sample(12)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0097_ae90, &[Bits(1), Sample(4)]), Answer(0x0056_6950, &[Zero]), Answer(0x0097_9e40, &[Sample(11)]), Answer(0x0097_ac30, &[Sample(12)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Zero), Set32(Global(0x0108_cb10),Sample(10)), Answer(0x0097_ae90, &[Bits(1), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(1)]), Answer(0x008c_1740, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Bits(0x0010_0100)), Answer(0x0097_ae90, &[Bits(0x1000), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(0x20)]), Answer(0x008c_1740, &[Bits(0x0024_3006)]), Answer(0x0097_9e40, &[Sample(11)]), Answer(0x0097_ac30, &[Sample(12)])]], true).run().assert_same();
}

#[test]
fn combatactions_invoke_set_action_procedure_paths() {
    Diff::new(entry!(
        0x0097_af70,
        combat_behavior::combatactions_invoke_set_action_procedure(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero, Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Zero]),
                Answer(0x009d_0890, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x009d_0890, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x0097_b050, &[Sample(8)]),
                Answer(0x009d_2440, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatactions_invoke_set_action_procedure_2_paths() {
    Diff::new(entry!(
        0x0097_b170,
        combat_behavior::combatactions_invoke_set_action_procedure_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero, Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Zero]),
                Answer(0x009d_0890, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x009d_0890, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x009d_3a00, &[Sample(7)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatactions_invoke_set_action_procedure_3_paths() {
    Diff::new(entry!(
        0x0097_b410,
        combat_behavior::combatactions_invoke_set_action_procedure_3(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009c_c0c0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_grenade_execute_paths() {
    Diff::new(entry!(
        0x0097_b6d0,
        combat_behavior::combat_action_attack_grenade_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero, Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Zero]),
                Answer(0x009c_adf0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x009c_adf0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x009d_3a00, &[Sample(7)]),
                Answer(0x0098_01b0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_attack_grenade_flush_target_get_cost_paths() {
    Diff::new(entry!(0x0097_b980, combat_behavior::combat_action_attack_grenade_flush_target_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0xbff7_2c40)), Answer(0x0097_ac30, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x7600_00b4)), Answer(0x0097_ac30, &[Zero]), Answer(0x0097_9e40, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn combat_action_attack_grenade_from_cover_execute_paths() {
    Diff::new(entry!(
        0x0097_bab0,
        combat_behavior::combat_action_attack_grenade_from_cover_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero, Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Zero]),
                Answer(0x009c_adf0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x009c_adf0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0058_6150, &[Sample(7)]),
                Answer(0x0097_b050, &[Sample(8)]),
                Answer(0x009d_2440, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_move_and_switch_to_melee_execute_paths() {
    Diff::new(entry!(
        0x0097_c090,
        combat_behavior::combat_action_move_and_switch_to_melee_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0097_bca0, &[Sample(3)]),
                Answer(0x0058_6150, &[Sample(4)]),
                Answer(0x0097_c150, &[Sample(5)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0270, &[Sample(8)]),
                Answer(0x0071_4d70, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0097_bca0, &[Sample(3)]),
                Answer(0x0058_6150, &[Sample(4)]),
                Answer(0x0097_c150, &[Sample(5)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009d_a720, &[Sample(7)]),
                Answer(0x0098_0270, &[Sample(8)]),
                Answer(0x0071_4d70, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatactions_invoke_set_action_procedure_4_paths() {
    Diff::new(entry!(
        0x0097_c280,
        combat_behavior::combatactions_invoke_set_action_procedure_4(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0097_bed0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009d_0890, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0097_bed0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_move_and_attack_ranged_get_cost_paths() {
    Diff::new(entry!(0x0097_c310, combat_behavior::combat_action_move_and_attack_ranged_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x3f88_2410)), Answer(0x0097_ac30, &[Bits(0x406e_1080)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x4020_00ae)), Answer(0x0097_ac30, &[Bits(0xc080_204c)]), Answer(0x0097_ae90, &[Zero]), Answer(0x0097_9e40, &[Sample(12)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x4020_00ae)), Answer(0x0097_ac30, &[Bits(0xc080_204c)]), Answer(0x0097_ae90, &[Bits(0x0010_0000), Sample(6)]), Answer(0x0056_6950, &[Zero]), Answer(0x0097_9e40, &[Sample(12)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x4020_00ae)), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Zero), Answer(0x0097_ac30, &[Bits(0xc080_204c)]), Answer(0x0097_ae90, &[Bits(0x1000), Sample(6), Sample(8)]), Answer(0x0056_6950, &[Bits(0x10)]), Answer(0x008c_1740, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x7f06_0080)), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Bits(0x8080_0002)), Answer(0x0097_ac30, &[Bits(0x7f80_004c)]), Answer(0x0097_ae90, &[Bits(1), Sample(6), Sample(8)]), Answer(0x0056_6950, &[Bits(1)]), Answer(0x008c_1740, &[Bits(0x0057_1d09)]), Answer(0x0097_9e40, &[Sample(12)])]], true).run().assert_same();
}

#[test]
fn combat_action_move_and_attack_ranged_explosive_get_cost_paths() {
    Diff::new(entry!(0x0097_c4d0, combat_behavior::combat_action_move_and_attack_ranged_explosive_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x4000_d008)), Answer(0x0097_ac30, &[Bits(0x5f80_0a00)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x43ce_2287)), Answer(0x0097_ac30, &[Bits(0x8040_2001)]), Answer(0x0097_9e40, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn combat_action_move_and_attack_grenade_execute_paths() {
    Diff::new(entry!(
        0x0097_c620,
        combat_behavior::combat_action_move_and_attack_grenade_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0097_bed0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009c_adf0, &[Sample(4)]),
                Answer(0x0098_0110, &[Sample(5)]),
                Answer(0x0097_bed0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_move_and_attack_grenade_get_cost_paths() {
    Diff::new(entry!(0x0097_c6b0, combat_behavior::combat_action_move_and_attack_grenade_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x0004_a10f)), Answer(0x0097_ac30, &[Bits(0x0380_0000)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x0108_cb10),Bits(0x50f5_5495)), Answer(0x0097_ac30, &[Bits(0xffc0_9381)]), Answer(0x0097_9e40, &[Sample(5)])]], true).run().assert_same();
}

#[test]
fn combatactions_invoke_add_background_procedure_paths() {
    Diff::new(entry!(
        0x0097_c790,
        combat_behavior::combatactions_invoke_add_background_procedure(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_c150, &[Sample(4)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0270, &[Sample(7)]),
                Answer(0x0071_4d70, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(6)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0270, &[Sample(7)]),
                Answer(0x0071_4d70, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_c150, &[Sample(4)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009d_a720, &[Sample(6)]),
                Answer(0x0098_0270, &[Sample(7)]),
                Answer(0x0071_4d70, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_switch_weapon_get_cost_paths() {
    Diff::new(entry!(0x0097_c8e0, combat_behavior::combat_action_switch_weapon_get_cost(Ptr, u32, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x0097_ae90, &[Zero]), Answer(0x0097_9e40, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x0097_ae90, &[Bits(1), Sample(4)]), Answer(0x0056_6950, &[Zero]), Answer(0x0097_9e40, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Zero), Answer(0x0097_ae90, &[Bits(1), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(1)]), Answer(0x008c_1740, &[Zero]), Answer(0x0058_6150, &[Sample(10)]), Answer(0x0097_c150, &[Zero]), Answer(0x0097_9e40, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Bits(0x8010_0100)), Answer(0x0097_ae90, &[Bits(0x0200_0000), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(8)]), Answer(0x008c_1740, &[Bits(0x0440_d181)]), Answer(0x0097_9e40, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Bits(6)]), Set32(Global(0x0101_2070),Bits(0x2000_0000)), Set32(Global(0x0101_2074),Bits(0x3ff0_4001)), Answer(0x0097_ae90, &[Bits(0x4000_0000), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(0x80)]), Answer(0x008c_1740, &[Bits(0x3f82_0009)]), Answer(0x0097_9e40, &[Sample(14)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Set32(Global(0x0101_2070),Bits(0x8000_0000)), Set32(Global(0x0101_2074),Bits(0x3ff0_4181)), Set32(Global(0x0108_cb10),Sample(13)), Answer(0x0097_ae90, &[Bits(0x1000_0000), Sample(4), Sample(6)]), Answer(0x0056_6950, &[Bits(8)]), Answer(0x008c_1740, &[Bits(0x3f82_0c0c)]), Answer(0x0058_6150, &[Sample(10)]), Answer(0x0097_c150, &[Bits(0x8000)]), Answer(0x0064_50c0, &[Zero])]], true).run().assert_same();
}

#[test]
fn combat_action_search_execute_paths() {
    Diff::new(entry!(
        0x0097_caf0,
        combat_behavior::combat_action_search_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_01b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009d_8b60, &[Sample(4)]),
                Answer(0x0098_01b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_action_use_combat_item_execute_paths() {
    Diff::new(entry!(
        0x0097_d060,
        combat_behavior::combat_action_use_combat_item_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_d110, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_d110, &[Bits(1)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_0110, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0097_d110, &[Bits(1)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009d_aa10, &[Sample(6)]),
                Answer(0x0098_0110, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_destruct_paths() {
    Diff::new(entry!(
        0x0097_d770,
        combat_behavior::combat_state_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0098_0830, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
                Answer(0x0097_ae90, &[Sample(11), Sample(13), Zero]),
                Answer(0x008b_3d30, &[Sample(12)]),
                Answer(0x008b_b650, &[Sample(14)]),
                Answer(0x0098_0110, &[Sample(15)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0098_0830, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
                Answer(0x0097_ae90, &[Sample(11), Sample(13), Zero]),
                Answer(0x008b_3d30, &[Sample(12)]),
                Answer(0x008b_b650, &[Sample(14)]),
                Answer(0x0098_0110, &[Sample(15)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Zero),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Bits(1)]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0098_0830, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
                Answer(0x0097_ae90, &[Sample(11), Sample(13), Zero]),
                Answer(0x008b_3d30, &[Sample(12)]),
                Answer(0x008b_b650, &[Sample(14)]),
                Answer(0x0098_0110, &[Sample(15)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0097_ae90, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Bits(1)]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0098_69a0, &[Sample(19)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0097_ae90, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(2)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0098_0830, &[Sample(9)]),
                Answer(0x0098_01b0, &[Sample(10)]),
                Answer(0x0097_ae90, &[Sample(11), Sample(13), Zero]),
                Answer(0x008b_3d30, &[Sample(12)]),
                Answer(0x008b_b650, &[Sample(14)]),
                Answer(0x0098_0110, &[Sample(15)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0097_d960, &[Sample(21)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0097_d960, &[Sample(21)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0097_ae90, &[Bits(0x8000_0000), Sample(26)]),
                Answer(0x0089_4d60, &[Zero]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Zero),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0097_ae90, &[Bits(1), Sample(26), Sample(28)]),
                Answer(0x0089_4d60, &[Bits(1)]),
                Answer(0x0089_4cc0, &[Sample(29)]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf9),
                Set32(Global(0x011d_df38), Sample(3)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Global(0x011c_3f2c), Sample(7)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Global(0x011d_e45c), Sample(23)),
                Set32(Global(0x011f_1590), Bits(0x8000_0000)),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x0044_4d20, &[Zero]),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x0098_0360, &[Sample(16)]),
                Answer(0x0098_0550, &[Sample(17)]),
                Answer(0x0097_d960, &[Sample(21)]),
                Answer(0x0045_34f0, &[Sample(22)]),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x0097_ae90, &[Bits(1), Sample(26), Sample(28)]),
                Answer(0x0089_4d60, &[Bits(1)]),
                Answer(0x0089_4cc0, &[Sample(29)]),
                Answer(0x0045_cec0, &[Sample(31), Sample(32)]),
                Answer(0x0098_2460, &[Sample(33)]),
                Answer(0x0067_08b0, &[Sample(34)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcontroller_query_elapsed_limit_paths() {
    Diff::new(
        entry!(0x0097_fa90, combat_behavior::combatcontroller_query_elapsed_limit(Ptr) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Set32(Global(0x0101_7b70), Zero),
                Set32(Global(0x0101_7b74), Zero),
                Answer(0x0043_5dd0, &[Zero, Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(0xbf80_0000)),
                Set32(Global(0x0101_7b70), Zero),
                Set32(Global(0x0101_7b74), Bits(0xbff0_0000)),
                Answer(0x0043_5dd0, &[Bits(0xbf80_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_controller_determine_power_attack_deltas_paths() {
    Diff::new(entry!(
        0x0097_ff60,
        combat_behavior::combat_controller_determine_power_attack_deltas(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x125),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0xd040_2000)),
                Answer(0x0098_0070, &[Sample(1)]),
                Answer(0x0055_24b0, &[Bits(0x3c)]),
                Answer(0x0098_0090, &[Zero, Zero, Zero, Zero, Zero]),
                Answer(
                    0x0097_ae90,
                    &[
                        Sample(7),
                        Sample(10),
                        Sample(14),
                        Sample(17),
                        Sample(21),
                        Sample(24),
                        Sample(28),
                        Sample(31),
                        Sample(35),
                        Sample(38),
                    ],
                ),
                Answer(
                    0x0056_7400,
                    &[Sample(8), Sample(15), Sample(22), Sample(29), Sample(36)],
                ),
                Answer(
                    0x0097_feb0,
                    &[Sample(11), Sample(18), Sample(25), Sample(32), Sample(39)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x125),
                Set32(Global(0x0101_2060), Bits(4)),
                Set32(Global(0x0101_2064), Bits(0x0010_0000)),
                Answer(0x0098_0070, &[Sample(1)]),
                Answer(0x0055_24b0, &[Zero]),
                Answer(0x0098_0090, &[Zero, Zero, Zero, Zero, Zero]),
                Answer(
                    0x0097_ae90,
                    &[Sample(10), Sample(17), Sample(24), Sample(31), Sample(38)],
                ),
                Answer(
                    0x0097_feb0,
                    &[Sample(11), Sample(18), Sample(25), Sample(32), Sample(39)],
                ),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn query_double_1_5_paths() {
    Diff::new(entry!(0x0098_2750, combat_behavior::query_double_1_5(Ptr, f32) -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Global(0x0101_6ff0), Zero),
                    Set32(Global(0x0101_6ff4), Zero),
                    Set8(Member(0, 0), Bits(0x24)),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Global(0x0101_6ff0), Zero),
                    Set32(Global(0x0101_6ff4), Zero),
                    Set8(Member(0, 0), Zero),
                    Answer(0x0047_6b20, &[Sample(5)]),
                    Answer(0x00ec_62c0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3f80_0000)]),
                    Region(0, 4),
                    Set32(Global(0x0101_6ff0), Zero),
                    Set32(Global(0x0101_6ff4), Bits(0x3ff8_0000)),
                    Set8(Member(0, 0), Bits(1)),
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
fn combatcovermap_update_lock_for_write_paths() {
    Diff::new(entry!(
        0x0098_3280,
        combat_behavior::combatcovermap_update_lock_for_write(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 0x6c),
                Answer(0x00aa_6060, &[Sample(3)]),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_8ce0, &[Sample(8)]),
                Answer(0x0098_3400, &[Sample(9)]),
                Answer(0x0084_4700, &[Sample(10)]),
                Answer(0x0098_2e70, &[Sample(11)]),
                Answer(0x0067_fdb0, &[Sample(12)]),
                Answer(0x00aa_62e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 0x6c),
                Answer(0x00aa_6060, &[Sample(3)]),
                Answer(0x0085_3130, &[Bits(1)]),
                Answer(0x0098_2e70, &[Sample(11)]),
                Answer(0x0067_fdb0, &[Sample(12)]),
                Answer(0x00aa_62e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 0x6c),
                Answer(0x00aa_6060, &[Sample(3)]),
                Answer(0x0085_3130, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0098_3380, &[Sample(7)]),
                Answer(0x0067_8ce0, &[Sample(8)]),
                Answer(0x0098_3400, &[Sample(9)]),
                Answer(0x0084_4700, &[Sample(10)]),
                Answer(0x0098_2e70, &[Sample(11)]),
                Answer(0x0067_fdb0, &[Sample(12)]),
                Answer(0x00aa_62e0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatcovermap_test_lock_for_write_paths() {
    Diff::new(entry!(0x0098_3420, combat_behavior::combatcovermap_test_lock_for_write(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,0x6c), Answer(0x00aa_6060, &[Sample(3)]), Answer(0x0085_3130, &[Zero]), Answer(0x0040_1000, &[Zero]), Answer(0x0067_8ce0, &[Sample(8)]), Answer(0x0098_3400, &[Sample(9)]), Answer(0x0084_4700, &[Sample(10)]), Answer(0x0098_2f40, &[Sample(11)]), Answer(0x0067_fdb0, &[Sample(12)]), Answer(0x00aa_62e0, &[Sample(13)])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,0x6c), Answer(0x00aa_6060, &[Sample(3)]), Answer(0x0085_3130, &[Bits(1)]), Answer(0x0098_2f40, &[Sample(11)]), Answer(0x0067_fdb0, &[Sample(12)]), Answer(0x00aa_62e0, &[Sample(13)])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,0x6c), Answer(0x00aa_6060, &[Sample(3)]), Answer(0x0085_3130, &[Zero]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0098_3380, &[Sample(7)]), Answer(0x0067_8ce0, &[Sample(8)]), Answer(0x0098_3400, &[Sample(9)]), Answer(0x0084_4700, &[Sample(10)]), Answer(0x0098_2f40, &[Sample(11)]), Answer(0x0067_fdb0, &[Sample(12)]), Answer(0x00aa_62e0, &[Sample(13)])]], false).run().assert_same();
}

#[test]
fn combat_group_find_target_near_location_paths() {
    Diff::new(entry!(0x0098_9700, combat_behavior::combat_group_find_target_near_location(Ptr, Ptr, f32, bool) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, Bits(1)]), Answer(0x005a_4320, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Zero, Zero]), Region(5,4), Region(10,4), Answer(0x005a_4320, &[Bits(2)]), Answer(0x0098_71c0, &[At(5), At(10)]), Answer(0x0057_5650, &[Sample(8), Sample(13)]), Answer(0x0052_7a40, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1), Zero, Bits(0x80)]), Region(5,4), Region(10,4), Answer(0x005a_4320, &[Bits(2)]), Answer(0x0098_71c0, &[At(5), At(10)]), Answer(0x0098_97a0, &[Bits(1), Bits(1)]), Answer(0x0057_5650, &[Sample(8), Sample(13)]), Answer(0x0052_7a40, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1), Zero, Bits(0x80)]), Region(5,4), Answer(0x005a_4320, &[Bits(2)]), Answer(0x0098_71c0, &[At(5), Bits(0x343a_0000)]), Answer(0x0098_97a0, &[Bits(1), Zero]), Answer(0x0057_5650, &[Sample(8)]), Answer(0x0052_7a40, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(0xbf80_0000), Bits(1)]), Region(5,4), Answer(0x005a_4320, &[Bits(2)]), Answer(0x0098_71c0, &[At(5)]), Answer(0x0098_97a0, &[Bits(1)]), Answer(0x0057_5650, &[Sample(8)]), Answer(0x0052_7a40, &[Bits(0xbf80_0000)])]], true).run().assert_same();
}

#[test]
fn combatgroup_query_member_count_paths() {
    Diff::new(entry!(0x0098_97f0, combat_behavior::combatgroup_query_member_count(Ptr, Ptr, f32, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, Bits(1)]), Answer(0x0099_0890, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Zero, Bits(1)]), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0090_3600, &[Zero, Zero]), Answer(0x0057_5650, &[Sample(6), Sample(9)]), Answer(0x0052_7a40, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1), Zero, Zero]), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0090_3600, &[Bits(2), Zero]), Answer(0x0057_5650, &[Sample(6)]), Answer(0x0052_7a40, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(0xbf80_0000), Zero]), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0090_3600, &[Zero, Bits(1)]), Answer(0x0057_5650, &[Sample(9)]), Answer(0x0052_7a40, &[Bits(0xbf80_0000)])]], true).run().assert_same();
}

#[test]
fn combatgroup_query_member_count_2_paths() {
    Diff::new(entry!(0x0098_98b0, combat_behavior::combatgroup_query_member_count_2(Ptr, Ptr, Ptr, f32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Bits(1), Zero]), Set32(Global(0x0108_d540),Zero), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0090_3600, &[Zero, Zero]), Answer(0x0057_5650, &[Sample(7), Sample(10)]), Answer(0x0052_7a40, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(1), Zero]), Set32(Global(0x0108_d540),Zero), Answer(0x0099_0890, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Bits(4), Zero]), Set32(Global(0x0108_d540),Zero), Answer(0x0099_0890, &[Bits(1)]), Answer(0x0090_3600, &[Bits(4)])], &[Arguments(&[Sample(0), Sample(1), Bits(1), Bits(0x3f80_0000)]), Set32(Global(0x0108_d540),Zero), Answer(0x0099_0890, &[Bits(2)]), Answer(0x0090_3600, &[Zero, Bits(1)]), Answer(0x0057_5650, &[Sample(7)]), Answer(0x0052_7a40, &[Zero])]], true).run().assert_same();
}

#[test]
fn combatgroup_update_form_type_byte_paths() {
    Diff::new(entry!(
        0x0098_b070,
        combat_behavior::combatgroup_update_form_type_byte(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x10),
                Region(0, 0xd4),
                Region(8, 4),
                Region(2, 4),
                Region(12, 4),
                Region(3, 4),
                Set32(Member(1, 0xc), Bits(0x0400_0000)),
                Set32(Member(0, 0xd0), Bits(0x8000)),
                Set32(Global(0x011a_4d3c), Sample(7)),
                Set32(Global(0x011a_4d40), Sample(11)),
                Answer(0x0040_1170, &[Bits(0x39)]),
                Answer(0x0040_3e20, &[At(8), At(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x10),
                Region(0, 0xd4),
                Region(8, 4),
                Region(2, 4),
                Region(12, 4),
                Region(3, 4),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(0, 0xd0), Bits(4)),
                Set32(Global(0x011a_4d48), Sample(7)),
                Set32(Global(0x011a_4d4c), Sample(11)),
                Answer(0x0040_3e20, &[At(8), At(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 0x10),
                Region(0, 0xd4),
                Region(8, 4),
                Region(2, 4),
                Region(12, 4),
                Region(3, 4),
                Set32(Member(1, 0xc), Bits(0x8000_0000)),
                Set32(Member(0, 0xd0), Bits(4)),
                Set32(Global(0x011a_4d48), Sample(7)),
                Set32(Global(0x011a_4d4c), Sample(11)),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0040_3e20, &[At(8), At(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_scope_guard_construct_paths() {
    Diff::new(entry!(
        0x0099_1500,
        combat_behavior::invoke_scope_guard_construct(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0084_d030, &[Sample(3)]),
                Answer(0x0099_15e0, &[Sample(4)]),
                Answer(0x0065_8930, &[Zero]),
                Answer(0x009a_50b0, &[Sample(16)]),
                Answer(0x0040_4ee0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x80)]),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0040_4ee0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Region(6, 8),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0), Bits(0x4000)),
                Set32(Member(6, 4), Bits(1)),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0084_d030, &[Sample(3)]),
                Answer(0x0099_15e0, &[Sample(4)]),
                Answer(0x0065_8930, &[Bits(0x8000_0000), Bits(3), Bits(2)]),
                Answer(0x0098_6c40, &[Zero, Bits(1)]),
                Answer(0x0098_6150, &[Sample(9)]),
                Answer(0x009a_50b0, &[Sample(16)]),
                Answer(0x0040_4ee0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Region(6, 8),
                Set32(Member(0, 4), At(6)),
                Set32(Member(6, 0), Bits(0x4000)),
                Set32(Member(6, 4), Zero),
                Answer(0x0040_4eb0, &[Sample(2)]),
                Answer(0x0084_d030, &[Sample(3)]),
                Answer(0x0099_15e0, &[Sample(4)]),
                Answer(0x0065_8930, &[Bits(0x8000_0000), Bits(3), Bits(2)]),
                Answer(0x0098_6c40, &[Zero]),
                Answer(0x0098_6150, &[Sample(9)]),
                Answer(0x009a_50b0, &[Sample(16)]),
                Answer(0x0040_4ee0, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn query_offset_paths() {
    Diff::new(entry!(0x0099_1d60, combat_behavior::query_offset(Ptr, u32) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x0065_8930, &[Zero])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Region(3, 8),
                    Region(7, 8),
                    Set32(Member(0, 4), At(3)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(3, 4), At(7)),
                    Set32(Member(7, 4), Bits(1)),
                    Answer(0x0065_8930, &[Bits(0x1000_0000), Bits(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_manager_create_combat_group_paths() {
    Diff::new(entry!(0x0099_1e80, combat_behavior::combat_manager_create_combat_group(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0098_5d10, &[Sample(4)]),
                    Answer(0x0099_38d0, &[Zero]),
                    Answer(0x0053_7e90, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0099_38d0, &[Zero]),
                    Answer(0x0053_7e90, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0040_4eb0, &[Sample(1)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0099_38d0, &[Bits(0xc1)]),
                    Answer(0x005b_5e40, &[Sample(6)]),
                    Answer(0x0053_7e90, &[Sample(7)]),
                    Answer(0x0040_4ee0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_manager_load_game_paths() {
    Diff::new(entry!(
        0x0099_3440,
        combat_behavior::combat_manager_load_game(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0086_4980, &[Sample(2)]),
                Answer(0x0086_4a60, &[Zero, Bits(2)]),
                Answer(0x009a_5a70, &[Sample(21)]),
                Answer(0x0086_48e0, &[Sample(23), Sample(26)]),
                Answer(0x0084_4310, &[Sample(25), Sample(27)]),
                Answer(0x009a_5ff0, &[Sample(28)]),
                Answer(0x009a_5f20, &[Sample(29), Sample(30)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(
                    0x0086_4980,
                    &[Sample(2), Sample(4), Sample(5), Sample(12), Sample(13)],
                ),
                Answer(0x0086_4a60, &[Bits(2), Bits(2)]),
                Answer(0x0040_1000, &[Bits(0x20), Bits(1)]),
                Answer(0x0098_5d10, &[Sample(7), Sample(15)]),
                Answer(0x0053_7e90, &[Sample(8), Sample(16)]),
                Answer(0x006e_cd40, &[Sample(9), Sample(17)]),
                Answer(0x0098_e3d0, &[Sample(10), Sample(18)]),
                Answer(0x0047_0000, &[Sample(11), Sample(19)]),
                Answer(0x009a_5a70, &[Sample(21)]),
                Answer(0x0086_48e0, &[Sample(23), Sample(26)]),
                Answer(0x0084_4310, &[Sample(25), Sample(27)]),
                Answer(0x009a_5ff0, &[Sample(28)]),
                Answer(0x009a_5f20, &[Sample(29), Sample(30)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(
                    0x0086_4980,
                    &[Sample(2), Sample(4), Sample(5), Sample(12), Sample(13)],
                ),
                Answer(0x0086_4a60, &[Bits(2), Bits(2)]),
                Answer(0x0040_1000, &[Bits(0x20), Zero]),
                Answer(0x0098_5d10, &[Sample(7)]),
                Answer(0x0053_7e90, &[Sample(8), Sample(16)]),
                Answer(0x006e_cd40, &[Sample(9), Sample(17)]),
                Answer(0x0098_e3d0, &[Sample(10), Sample(18)]),
                Answer(0x0047_0000, &[Sample(11), Sample(19)]),
                Answer(0x009a_5a70, &[Sample(21)]),
                Answer(0x0086_48e0, &[Sample(23), Sample(26)]),
                Answer(0x0084_4310, &[Sample(25), Sample(27)]),
                Answer(0x009a_5ff0, &[Sample(28)]),
                Answer(0x009a_5f20, &[Sample(29), Sample(30)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(
                    0x0086_4980,
                    &[Sample(2), Sample(4), Sample(5), Sample(12), Sample(13)],
                ),
                Answer(0x0086_4a60, &[Bits(2), Zero]),
                Answer(0x0040_1000, &[Bits(0x20), Zero]),
                Answer(0x0098_5d10, &[Sample(7)]),
                Answer(0x0053_7e90, &[Sample(8), Sample(16)]),
                Answer(0x006e_cd40, &[Sample(9), Sample(17)]),
                Answer(0x0098_e3d0, &[Sample(10), Sample(18)]),
                Answer(0x0047_0000, &[Sample(11), Sample(19)]),
                Answer(0x009a_5a70, &[Sample(21)]),
                Answer(0x009a_5ff0, &[Sample(28)]),
                Answer(0x009a_5f20, &[Sample(29), Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatmanager_invoke_group_count_paths() {
    Diff::new(entry!(
        0x0099_3790,
        combat_behavior::combatmanager_invoke_group_count(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0065_8930, &[Zero]),
                Answer(0x009a_5cd0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(3, 8),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Zero),
                Answer(0x0065_8930, &[Bits(0x8000_0000), Bits(3), Bits(1)]),
                Answer(0x0098_eb30, &[Sample(5)]),
                Answer(0x009a_5cd0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatmanager_update_array_set_at_grow_paths() {
    Diff::new(entry!(0x0099_38d0, combat_behavior::combatmanager_update_array_set_at_grow(Ptr, Ptr) -> u32)).family(&AI).with_paths(&[&[Arguments(&[Zero, At(1)]), Region(1,4), Set32(Member(1,0),Zero)], &[Arguments(&[At(0), At(1)]), Region(1,4), Region(0,0xe), Region(4,4), Set32(Member(1,0),Bits(0x8000_0000)), Set16(Member(0,0xa),Bits(1)), Set32(Member(0,4),At(4)), Set32(Member(4,0),Zero)], &[Arguments(&[At(0), At(1)]), Region(1,4), Region(0,0xc), Set32(Member(1,0),Bits(0x8000_0000)), Set16(Member(0,0xa),Zero), Answer(0x0047_0000, &[Sample(8)])], &[Arguments(&[At(0), At(1)]), Region(1,4), Region(0,0xe), Region(4,8), Set32(Member(1,0),Bits(0x8000_0000)), Set16(Member(0,0xa),Bits(0x8000)), Set32(Member(0,4),At(4)), Set32(Member(4,0),Bits(0x0004_0000)), Set32(Member(4,4),Zero)]], false).run().assert_same();
}

#[test]
fn invoke_operator_delete_paths() {
    Diff::new(entry!(
        0x0099_3f70,
        combat_behavior::invoke_operator_delete(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 0), Zero),
                Answer(0x0040_1030, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 0), At(2)),
                Answer(0x0040_1030, &[Sample(4), Sample(6), Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_plan_get_index_for_step_paths() {
    Diff::new(
        entry!(0x0099_4270, combat_behavior::combat_plan_get_index_for_step(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x005b_5e40, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Region(3, 4),
                Set32(Member(0, 4), Bits(0x4000_0000)),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 8),
                Region(3, 4),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), Zero),
                Answer(0x005b_5e40, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Region(3, 8),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(3, 4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn invoke_offset_paths() {
    Diff::new(entry!(
        0x0099_42d0,
        combat_behavior::invoke_offset(Ptr, u32)
    ))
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
                Region(3, 4),
                Region(4, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0), At(3)),
                Set32(Member(3, 0), At(4)),
                Answer(0x0099_4350, &[Zero, Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatplan_test_step_action_paths() {
    Diff::new(entry!(0x0099_4860, combat_behavior::combatplan_test_step_action(Ptr, u32) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0200_0000)]),
                    Region(0, 8),
                    Region(3, 4),
                    Region(4, 4),
                    Set32(Member(0, 4), Bits(0x0020_0000)),
                    Set32(Member(0, 0), At(3)),
                    Set32(Member(3, 0), At(4)),
                    Answer(0x0059_bb30, &[Bits(0x0200_0000)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0200_0000)]),
                    Region(0, 8),
                    Region(3, 4),
                    Region(4, 4),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(0, 0), At(3)),
                    Set32(Member(3, 0), At(4)),
                    Answer(0x0059_bb30, &[Bits(0x0200_0001)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Region(3, 8),
                    Region(4, 4),
                    Region(7, 4),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(0, 0), At(3)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(3, 4), At(7)),
                    Answer(0x0059_bb30, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn update_save_data_paths() {
    Diff::new(entry!(
        0x0099_48f0,
        combat_behavior::update_save_data(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Answer(0x0086_5e50, &[Sample(2), Sample(13), Sample(16)]),
                Answer(0x0082_5c00, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(4, 8),
                Region(5, 4),
                Region(10, 4),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 0), At(4)),
                Set32(Member(4, 0), At(5)),
                Set32(Member(4, 4), At(10)),
                Answer(
                    0x0086_5e50,
                    &[
                        Sample(2),
                        Sample(8),
                        Sample(9),
                        Sample(13),
                        Sample(14),
                        Sample(15),
                        Sample(18),
                    ],
                ),
                Answer(0x0059_bb30, &[Sample(7), Sample(12)]),
                Answer(0x0082_5c00, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn update_load_data_paths() {
    Diff::new(entry!(
        0x0099_49a0,
        combat_behavior::update_load_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Answer(0x0086_4980, &[Sample(2), Sample(16), Sample(17)]),
                Answer(0x0099_3fd0, &[Sample(4)]),
                Answer(0x0099_4a80, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(5, 8),
                Region(6, 0xc),
                Region(13, 0xc),
                Set32(Member(0, 4), Bits(2)),
                Set32(Member(0, 0), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(5, 4), At(13)),
                Answer(
                    0x0086_4980,
                    &[
                        Sample(2),
                        Sample(7),
                        Sample(8),
                        Sample(14),
                        Sample(15),
                        Sample(20),
                        Sample(21),
                    ],
                ),
                Answer(0x0099_3fd0, &[Sample(4)]),
                Answer(0x0098_2070, &[Sample(9), Sample(16)]),
                Answer(0x0099_4a80, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatplanner_invoke_free_paths() {
    Diff::new(entry!(
        0x0099_5910,
        combat_behavior::combatplanner_invoke_free(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Member(0, 0x60), Bits(1)),
                Set32(Member(0, 0x64), Bits(1)),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), Bits(1)),
                Set32(Member(0, 0x70), Bits(1)),
                Set32(Member(0, 0x74), Bits(1)),
                Set32(Member(0, 0x78), Bits(1)),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x84), Bits(1)),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Member(0, 0x8c), Bits(1)),
                Set32(Member(0, 0x90), Bits(1)),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0x98), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0xa0), Bits(1)),
                Set32(Member(0, 0xa4), Bits(1)),
                Set32(Member(0, 0xa8), Bits(1)),
                Set32(Member(0, 0xac), Bits(1)),
                Set32(Member(0, 0xb0), Bits(1)),
                Set32(Member(0, 0xb4), Bits(1)),
                Answer(
                    0x0040_1030,
                    &[
                        Sample(2),
                        Sample(6),
                        Sample(10),
                        Sample(14),
                        Sample(18),
                        Sample(22),
                        Sample(26),
                        Sample(30),
                        Sample(34),
                        Sample(38),
                        Sample(42),
                        Sample(46),
                        Sample(50),
                        Sample(54),
                        Sample(58),
                        Sample(62),
                        Sample(66),
                        Sample(70),
                        Sample(74),
                        Sample(78),
                        Sample(82),
                        Sample(86),
                    ],
                ),
                Answer(
                    0x006d_3370,
                    &[
                        Sample(4),
                        Sample(8),
                        Sample(12),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(28),
                        Sample(32),
                        Sample(36),
                        Sample(40),
                        Sample(44),
                        Sample(48),
                        Sample(52),
                        Sample(56),
                        Sample(60),
                        Sample(64),
                        Sample(68),
                        Sample(72),
                        Sample(76),
                        Sample(80),
                        Sample(84),
                        Sample(88),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Member(0, 0x60), Bits(1)),
                Set32(Member(0, 0x64), Bits(1)),
                Set32(Member(0, 0x68), Bits(1)),
                Set32(Member(0, 0x6c), Bits(1)),
                Set32(Member(0, 0x70), Bits(1)),
                Set32(Member(0, 0x74), Bits(1)),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Set32(Member(0, 0x84), Bits(1)),
                Set32(Member(0, 0x88), Bits(1)),
                Set32(Member(0, 0x8c), Bits(1)),
                Set32(Member(0, 0x90), Bits(1)),
                Set32(Member(0, 0x94), Bits(1)),
                Set32(Member(0, 0x98), Bits(1)),
                Set32(Member(0, 0x9c), Bits(1)),
                Set32(Member(0, 0xa0), Bits(1)),
                Set32(Member(0, 0xa4), Bits(1)),
                Set32(Member(0, 0xa8), Bits(1)),
                Set32(Member(0, 0xac), Bits(1)),
                Set32(Member(0, 0xb0), Bits(1)),
                Set32(Member(0, 0xb4), Bits(1)),
                Answer(
                    0x0040_1030,
                    &[
                        Sample(2),
                        Sample(6),
                        Sample(10),
                        Sample(14),
                        Sample(18),
                        Sample(22),
                        Sample(26),
                        Sample(30),
                        Sample(34),
                        Sample(38),
                        Sample(42),
                        Sample(46),
                        Sample(50),
                        Sample(54),
                        Sample(58),
                        Sample(62),
                        Sample(66),
                        Sample(70),
                        Sample(74),
                        Sample(78),
                        Sample(82),
                        Sample(86),
                    ],
                ),
                Answer(
                    0x006d_3370,
                    &[
                        Sample(4),
                        Sample(8),
                        Sample(12),
                        Sample(16),
                        Sample(20),
                        Sample(24),
                        Sample(32),
                        Sample(36),
                        Sample(40),
                        Sample(44),
                        Sample(48),
                        Sample(52),
                        Sample(56),
                        Sample(60),
                        Sample(64),
                        Sample(68),
                        Sample(72),
                        Sample(76),
                        Sample(80),
                        Sample(84),
                        Sample(88),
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
fn combatplanner_test_step_paths() {
    Diff::new(
        entry!(0x0099_6370, combat_behavior::combatplanner_test_step(Ptr, Ptr, Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), Zero, Zero]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[Zero, At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x24),
                Region(2, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0x20), Bits(0x0400_0000)),
            ],
            &[
                Arguments(&[Zero, At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x24),
                Region(2, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0x20), Zero),
                Answer(0x0099_6840, &[Bits(0xff9f_f7ff)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2), At(3)]),
                Region(1, 4),
                Region(4, 0x24),
                Region(2, 4),
                Region(3, 4),
                Region(0, 0x1c),
                Set32(Member(1, 0), At(4)),
                Set32(Member(4, 0x20), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0099_6840, &[Bits(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_location_update_ref_location_paths() {
    Diff::new(entry!(
        0x0099_7440,
        combat_behavior::combat_location_update_ref_location(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(2, 0x10),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0057_5650, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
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
fn combatstate_update_f_last_attack_time_stamp_paths() {
    Diff::new(entry!(
        0x0099_a5e0,
        combat_behavior::combatstate_update_f_last_attack_time_stamp(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa8),
                Set32(Global(0x0108_df70), Bits(0x3f81_bc40)),
                Answer(0x0043_5dd0, &[Sample(2), Sample(7)]),
                Answer(0x0043_5de0, &[Sample(3), Sample(8)]),
                Answer(0x006a_7f50, &[Bits(0xbf81_bc40)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa0),
                Set32(Global(0x0108_df70), Bits(0x8000_080c)),
                Answer(0x0043_5dd0, &[Sample(2)]),
                Answer(0x0043_5de0, &[Sample(3)]),
                Answer(0x006a_7f50, &[Bits(0x100d)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_update_time_stamp_elapsed_paths() {
    Diff::new(entry!(
        0x0099_a6b0,
        combat_behavior::combatstate_update_time_stamp_elapsed(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd9),
                Set32(Global(0x0101_2070), Zero),
                Set32(Global(0x0101_2074), Bits(0x8980_0805)),
                Set8(Member(0, 0xd8), Zero),
                Answer(0x0043_5e00, &[Bits(0x0040_0210)]),
                Answer(0x009a_0c50, &[Sample(6)]),
                Answer(0x0043_5dd0, &[Sample(7)]),
                Answer(0x0043_5de0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd9),
                Set32(Global(0x0101_2070), Bits(0x8000_0000)),
                Set32(Global(0x0101_2074), Bits(0x5002_a082)),
                Set8(Member(0, 0xd8), Zero),
                Answer(0x0043_5e00, &[Bits(0xefd2_0000)]),
                Answer(0x0043_5dd0, &[Sample(7)]),
                Answer(0x0043_5de0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd9),
                Set32(Global(0x0101_2070), Bits(0x8000_0000)),
                Set32(Global(0x0101_2074), Bits(0x5002_a082)),
                Set8(Member(0, 0xd8), Bits(2)),
                Answer(0x0043_5e00, &[Bits(0xefd2_0000)]),
                Answer(0x0043_5dd0, &[Sample(7)]),
                Answer(0x0043_5de0, &[Sample(8)]),
                Answer(0x009a_1280, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_is_fleeing_paths() {
    Diff::new(entry!(
        0x0099_a7d0,
        combat_behavior::combatstate_is_fleeing(Ptr, u32, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x1c8),
                Answer(0x0098_1990, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x1c8),
                Region(1, 0x24),
                Answer(0x0098_1990, &[Bits(0x80)]),
                Answer(0x0040_1170, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x1c8),
                Region(1, 0x24),
                Answer(0x0098_1990, &[Bits(0x80)]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0043_5dd0, &[Sample(11)]),
                Answer(0x0043_5de0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_check_movement_paths() {
    Diff::new(
        entry!(0x009a_02a0, combat_behavior::combat_state_check_movement(Ptr, u32, u8, u8) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0xc8),
                Set32(Member(0, 0xc4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(1)),
                Answer(0x0046_1580, &[Zero]),
                Answer(0x009a_0be0, &[Zero]),
                Answer(0x0052_7a40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(2)),
                Answer(0x009a_0be0, &[Zero]),
                Answer(0x0052_7a40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Zero]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(3)),
                Answer(0x009a_0be0, &[Zero]),
                Answer(0x0052_7a40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Bits(1)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(3)),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x009a_0f40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Bits(1)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(3)),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x009a_0f40, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero, Bits(1)]),
                Region(0, 0xc8),
                Region(4, 4),
                Set32(Member(0, 0xc4), At(4)),
                Set8(Member(4, 0), Bits(1)),
                Answer(0x0046_1580, &[Zero]),
                Answer(0x009a_0be0, &[Bits(0x3f00_0000)]),
                Answer(0x0052_7a40, &[Bits(0x3f00_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_invoke_get_world_location_paths() {
    Diff::new(entry!(
        0x009a_0c50,
        combat_behavior::combatstate_invoke_get_world_location(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc8),
                Region(2, 4),
                Set32(Member(0, 0xc4), At(2)),
                Set8(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0xc4), Zero),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x0098_0070, &[Sample(5)]),
                Answer(0x0050_7b00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc8),
                Region(2, 4),
                Set32(Member(0, 0xc4), At(2)),
                Set8(Member(2, 0), Bits(3)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1c8),
                Region(2, 4),
                Region(10, 4),
                Set32(Member(0, 0xc4), At(2)),
                Set8(Member(2, 0), Bits(3)),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x0098_0070, &[Sample(5)]),
                Answer(0x0050_7b00, &[Bits(0x3f80_0000)]),
                Answer(0x0097_ae90, &[Sample(9)]),
                Answer(0x0040_3e20, &[At(10)]),
                Answer(0x0057_5650, &[Sample(12)]),
                Answer(0x009a_0910, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_add_unreachable_cover_location_paths() {
    Diff::new(entry!(
        0x009a_0d00,
        combat_behavior::combat_state_add_unreachable_cover_location(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000)]),
                Region(3, 4),
                Region(7, 8),
                Answer(0x0084_5460, &[Sample(2)]),
                Answer(0x0069_50d0, &[At(3), At(7)]),
                Answer(0x0043_5dd0, &[Sample(5)]),
                Answer(0x0043_5de0, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_is_location_unreachable_paths() {
    Diff::new(entry!(0x009a_0f40, combat_behavior::combat_state_is_location_unreachable(Ptr, u32, f32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x180), Set32(Global(0x0101_a6b0),Zero), Set32(Global(0x0101_a6b4),Zero), Set32(Global(0x0106_6510),Bits(0xc180_0042)), Set32(Member(0,0x17c),Bits(2)), Set32(Global(0x0102_0758),Zero), Set32(Global(0x0102_075c),Zero), Answer(0x006d_ad90, &[Sample(7), Sample(13)]), Answer(0x0043_5e00, &[Zero, Zero]), Answer(0x0052_7a40, &[Zero, Zero])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x180), Set32(Global(0x0101_a6b0),Zero), Set32(Global(0x0101_a6b4),Zero), Set32(Global(0x0106_6510),Bits(0xc180_0042)), Set32(Member(0,0x17c),Zero)], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x180), Set32(Global(0x0101_a6b0),Zero), Set32(Global(0x0101_a6b4),Zero), Set32(Global(0x0106_6510),Bits(0x4180_0042)), Set32(Member(0,0x17c),Bits(1)), Set32(Global(0x0102_0758),Zero), Set32(Global(0x0102_075c),Zero), Answer(0x006d_ad90, &[Sample(7)]), Answer(0x0043_5e00, &[Zero]), Answer(0x0052_7a40, &[Zero])], &[Arguments(&[At(0), Sample(1), Bits(0x3f80_0000)]), Region(0,0x180), Set32(Global(0x0101_a6b0),Zero), Set32(Global(0x0101_a6b4),Zero), Set32(Member(0,0x17c),Zero)], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x180), Set32(Global(0x0101_a6b0),Zero), Set32(Global(0x0101_a6b4),Zero), Set32(Global(0x0106_6510),Bits(0xbf84_9c29)), Set32(Member(0,0x17c),Bits(1)), Set32(Global(0x0102_0758),Zero), Set32(Global(0x0102_075c),Zero), Answer(0x006d_ad90, &[Sample(7), Sample(13)]), Answer(0x0043_5e00, &[Bits(0x3f80_0000), Zero]), Answer(0x0098_f1f0, &[Sample(11)]), Answer(0x0052_7a40, &[Zero])]], true).run().assert_same();
}

#[test]
fn combatstate_test_c_current_confidence_paths() {
    Diff::new(
        entry!(0x009a_1380, combat_behavior::combatstate_test_c_current_confidence(Ptr) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Answer(0x0040_30b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x0047_eeb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x0047_eeb0, &[Bits(0x3f80_0000)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_init_load_game_paths() {
    Diff::new(entry!(
        0x009a_2a30,
        combat_behavior::combat_state_init_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Bits(1)),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Bits(1)),
                Set32(Member(0, 0x18c), Zero),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x228), Zero),
                Answer(0x009a_3220, &[Sample(3)]),
                Answer(0x0048_39c0, &[Sample(16), Sample(26)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x0056_4db0, &[Sample(18)]),
                Answer(0x009a_1400, &[Sample(35)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Bits(1)),
                Set32(Member(0, 0x18c), Zero),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x228), Zero),
                Answer(0x0048_39c0, &[Sample(16), Sample(26)]),
                Answer(0x00ec_43fb, &[Bits(0x0b02_1801), Zero]),
                Answer(0x0056_4db0, &[Sample(18)]),
                Answer(0x009a_1400, &[Sample(35)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Zero),
                Set32(Member(0, 0x18c), Zero),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x228), Zero),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Bits(0x0b02_1801)]),
                Answer(0x0056_4db0, &[Sample(18)]),
                Answer(0x009a_1400, &[Sample(35)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Zero),
                Set32(Member(0, 0x18c), Bits(8)),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x228), Zero),
                Answer(0x0048_39c0, &[Sample(16)]),
                Answer(0x00ec_43fb, &[Bits(0x0b02_1801)]),
                Answer(0x0056_4db0, &[Sample(18)]),
                Answer(0x009a_2cc0, &[Sample(30)]),
                Answer(0x009a_1400, &[Sample(35)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Bits(0x2000_0000)),
                Set32(Member(0, 0x18c), Zero),
                Set32(Member(0, 0x1c0), Bits(0x20)),
                Set32(Member(0, 0x228), Zero),
                Answer(0x0048_39c0, &[Sample(16), Sample(26), Sample(32)]),
                Answer(
                    0x00ec_43fb,
                    &[Bits(0x0b02_1801), Bits(0x0400_0000), Sample(33)],
                ),
                Answer(0x0056_4db0, &[Sample(18), Sample(28)]),
                Answer(0x009a_1400, &[Sample(35)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x22c),
                Region(14, 4),
                Region(24, 4),
                Set32(Member(0, 0xc4), Zero),
                Set32(Member(0, 0x190), Zero),
                Set32(Member(0, 0x194), Zero),
                Set32(Member(0, 0x198), At(14)),
                Set32(Member(14, 0), Bits(2)),
                Set32(Member(0, 0x19c), Zero),
                Set32(Member(0, 0x1a0), At(24)),
                Set32(Member(24, 0), Bits(0x2000_0000)),
                Set32(Member(0, 0x18c), Bits(4)),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x228), Bits(u32::MAX)),
                Answer(0x0048_39c0, &[Sample(16), Sample(26)]),
                Answer(0x00ec_43fb, &[Bits(0x0b02_1801), Bits(1)]),
                Answer(0x0056_4db0, &[Sample(18), Sample(28)]),
                Answer(0x009a_2cc0, &[Sample(30)]),
                Answer(
                    0x0040_4010,
                    &[
                        Sample(38),
                        Sample(40),
                        Sample(42),
                        Sample(44),
                        Sample(46),
                        Sample(48),
                        Sample(50),
                    ],
                ),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn update_offset_paths() {
    Diff::new(entry!(
        0x009a_4690,
        combat_behavior::update_offset(Ptr, u32, f32, f32, f32, f32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Zero,
                ]),
                Region(0, 0x14),
                Answer(0x0043_5dd0, &[Sample(9), Sample(12)]),
                Answer(0x0043_5de0, &[Sample(10), Sample(13)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Bits(1),
                ]),
                Region(0, 0x14),
                Answer(0x0043_5dd0, &[Sample(12)]),
                Answer(0x0043_5de0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_start_sounds_paths() {
    Diff::new(entry!(
        0x009b_1090,
        combat_behavior::explosion_start_sounds(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(5, 0x10),
                Answer(0x009b_11c0, &[Sample(1)]),
                Answer(0x0041_81e0, &[Sample(2), Sample(4), Sample(10)]),
                Answer(0x004f_d3c0, &[Bits(1), At(5)]),
                Answer(0x0093_3150, &[Sample(7)]),
                Answer(0x0041_8900, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(9)]),
                Answer(0x0091_85e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x009b_11c0, &[Sample(1)]),
                Answer(0x0041_81e0, &[Sample(2), Sample(10)]),
                Answer(0x004f_d3c0, &[Zero]),
                Answer(0x0091_85e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(13, 0x10),
                Answer(0x009b_11c0, &[Sample(1)]),
                Answer(0x0041_81e0, &[Sample(2), Sample(10), Sample(12)]),
                Answer(0x004f_d3c0, &[Zero]),
                Answer(0x0091_85e0, &[Bits(0x8000_0000), At(13)]),
                Answer(0x0093_3150, &[Sample(15)]),
                Answer(0x0041_8900, &[Sample(16)]),
                Answer(0x0048_3710, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_get_step_paths() {
    Diff::new(entry!(0x009b_1720, combat_behavior::explosion_get_step(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Bits(0xffff_ff5c), Bits(1)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xac),
                    Region(2, 8),
                    Region(6, 4),
                    Set32(Member(0, 0xa8), At(2)),
                    Set32(Member(0, 0xa4), Zero),
                    Set32(Member(2, 4), Bits(0x3435_0000)),
                    Set32(Member(2, 0), At(6)),
                    Set32(Member(6, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn explosion_update_offset_2_paths() {
    Diff::new(entry!(
        0x009b_2040,
        combat_behavior::explosion_update_offset_2(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe4),
                Region(25, 0x24),
                Set32(Member(0, 0xd0), Zero),
                Set32(Member(0, 0xdc), At(25)),
                Set32(Member(25, 0x18), Bits(1)),
                Set32(Member(25, 0x1c), Bits(1)),
                Answer(0x0093_2880, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(24),
                        Sample(26),
                    ],
                ),
                Answer(
                    0x0086_5df0,
                    &[Sample(17), Sample(19), Sample(21), Sample(34)],
                ),
                Answer(0x0040_a1e0, &[Sample(28)]),
                Answer(0x0086_5db0, &[Sample(29), Sample(32)]),
                Answer(0x0082_54c0, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe4),
                Region(25, 0x24),
                Set32(Member(0, 0xd0), Bits(1)),
                Set32(Member(0, 0xdc), At(25)),
                Set32(Member(25, 0x18), Bits(1)),
                Set32(Member(25, 0x1c), Bits(1)),
                Answer(0x0093_2880, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(24),
                        Sample(26),
                    ],
                ),
                Answer(
                    0x0086_5df0,
                    &[Sample(17), Sample(19), Sample(21), Sample(34)],
                ),
                Answer(0x0082_5c00, &[Sample(23)]),
                Answer(0x0040_a1e0, &[Sample(28)]),
                Answer(0x0086_5db0, &[Sample(29), Sample(32)]),
                Answer(0x0082_54c0, &[Sample(31)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe4),
                Set32(Member(0, 0xd0), Zero),
                Set32(Member(0, 0xdc), Zero),
                Answer(0x0093_2880, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(24),
                        Sample(26),
                    ],
                ),
                Answer(0x0086_5df0, &[Sample(17), Sample(19), Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe4),
                Region(25, 0x24),
                Set32(Member(0, 0xd0), Zero),
                Set32(Member(0, 0xdc), At(25)),
                Set32(Member(25, 0x18), Zero),
                Set32(Member(25, 0x1c), Zero),
                Answer(0x0093_2880, &[Sample(2)]),
                Answer(
                    0x0086_5e50,
                    &[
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
                        Sample(24),
                        Sample(26),
                    ],
                ),
                Answer(
                    0x0086_5df0,
                    &[Sample(17), Sample(19), Sample(21), Sample(34)],
                ),
                Answer(0x0086_5db0, &[Sample(29), Sample(32)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn explosion_clear_paths() {
    Diff::new(entry!(
        0x009b_28a0,
        combat_behavior::explosion_clear(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xd0),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x009a_cce0, &[Zero]),
                Answer(0x0040_30d0, &[Sample(3)]),
                Answer(0x0056_c7d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xd0),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xa8), Zero),
                Set32(Member(0, 0xa4), Zero),
                Answer(0x009a_cce0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xd0),
                Region(7, 4),
                Region(6, 8),
                Region(11, 4),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xa8), At(6)),
                Set32(Member(0, 0xa4), At(7)),
                Set32(Member(7, 0), Bits(1)),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Answer(0x009a_cce0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xd0),
                Region(6, 8),
                Region(11, 4),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xa8), At(6)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Answer(0x009a_cce0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xd0),
                Region(6, 8),
                Region(11, 7),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xa8), At(6)),
                Set32(Member(0, 0xa4), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), At(11)),
                Set32(Member(11, 0), Bits(1)),
                Answer(0x009a_cce0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn vats_get_paths() {
    Diff::new(entry!(0x009c_71f0, combat_behavior::vats_get(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 8),
                    Region(3, 8),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 4), At(3)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(3, 4), Zero),
                    Set32(Member(3, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(1, 0), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn vats_read_global_playing_back_flag_paths() {
    Diff::new(entry!(0x009c_8ef0, combat_behavior::vats_read_global_playing_back_flag() -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x0126_77cc), Zero),
                    Set32(Global(0x011a_fe74), Sample(1)),
                ],
                &[
                    Arguments(&[]),
                    Set8(Global(0x0126_77cc), Bits(1)),
                    Set32(Global(0x011a_fe78), Sample(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_calculate_targeted_point_paths() {
    Diff::new(entry!(0x009c_b6e0, combat_behavior::combat_procedure_attack_grenade_calculate_targeted_point(Ptr, Ptr) -> Ptr)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x15), Region(1,0xc), Set8(Member(0,0x14),Zero), Set32(Global(0x011f_426c),Sample(4)), Set32(Global(0x011f_4270),Sample(6)), Set32(Global(0x011f_4274),Sample(8)), Answer(0x0099_6e00, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(0,0x31), Region(15,4), Region(20,0xc), Region(1,0xc), Set8(Member(0,0x14),Bits(0x80)), Set8(Member(0,0x30),Bits(1)), Answer(0x0070_31c0, &[Sample(11)]), Answer(0x0099_6de0, &[Sample(12), Sample(21)]), Answer(0x0052_5a90, &[Sample(13)]), Answer(0x0040_3e20, &[At(15)]), Answer(0x0069_ef80, &[Sample(17)]), Answer(0x009a_8d80, &[Bits(0x3444_0000)])], &[Arguments(&[At(0), At(1)]), Region(0,0x31), Region(20,0xc), Region(1,0xc), Set8(Member(0,0x14),Bits(0x80)), Set8(Member(0,0x30),Zero), Answer(0x0070_31c0, &[Sample(11)]), Answer(0x0099_6de0, &[Sample(12), Sample(21)]), Answer(0x0052_5a90, &[Sample(13)]), Answer(0x0069_ef80, &[Sample(17)]), Answer(0x009a_8d80, &[Bits(0x3444_0000)])], &[Arguments(&[At(0), At(1)]), Region(0,0x31), Region(20,0xc), Region(1,0xc), Set8(Member(0,0x14),Zero), Set8(Member(0,0x30),Zero), Answer(0x0099_6e00, &[Bits(0x2000_0000), Sample(18)]), Answer(0x0070_31c0, &[Sample(11)]), Answer(0x0099_6de0, &[Sample(12), Sample(19)]), Answer(0x0052_5a90, &[Sample(13)]), Answer(0x0069_ef80, &[Sample(17)]), Answer(0x009a_8bf0, &[At(20)])]], true).run().assert_same();
}

#[test]
fn calculate_targeted_point_paths() {
    Diff::new(entry!(0x009d_1c90, combat_behavior::calculate_targeted_point(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1), Sample(2)]),
                    Region(1, 0xc),
                    Set32(Global(0x011f_426c), Sample(4)),
                    Set32(Global(0x011f_4270), Sample(6)),
                    Set32(Global(0x011f_4274), Sample(8)),
                    Answer(0x0099_6e00, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 8),
                    Region(1, 0xc),
                    Answer(0x0099_6e00, &[Bits(0x8000_0000)]),
                    Answer(0x0070_31c0, &[Sample(11)]),
                    Answer(0x0099_6de0, &[Sample(12), Sample(14)]),
                    Answer(0x0052_5a90, &[Sample(13)]),
                    Answer(0x009a_8bf0, &[Sample(15)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn get_targeted_point_paths() {
    Diff::new(entry!(0x009d_1d30, combat_behavior::get_targeted_point(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(0x8000_0003)),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(0xb)),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x20),
                    Region(4, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0x10), Bits(2)),
                    Answer(0x009d_1c90, &[At(4)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x20),
                    Region(1, 0xc),
                    Set32(Member(0, 0x10), Bits(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn door_in_path_filter_can_cross_edge_paths() {
    Diff::new(entry!(0x009e_26d0, combat_behavior::door_in_path_filter_can_cross_edge(Ptr, u32, u16, u32, u32, u16, u32) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Zero, Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Set32(Member(0,4),Bits(1)), Set32(Member(9,0),Bits(1)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Zero]), Answer(0x0069_9af0, &[At(9)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Zero]), Answer(0x0069_9af0, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Set32(Member(0,4),Zero), Set32(Member(9,0),Bits(1)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Zero]), Answer(0x0069_9af0, &[At(9)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Region(14,4), Set32(Member(0,4),Zero), Set32(Member(9,0),Zero), Set32(Member(14,0),Bits(0x0400_0000)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), At(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Set32(Member(0,4),Zero), Set32(Member(9,0),Zero), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Region(14,4), Set32(Member(0,4),Zero), Set32(Member(9,0),Zero), Set32(Member(14,0),Zero), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), At(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Region(14,4), Set32(Member(0,4),Bits(0x2000_0000)), Set32(Member(9,0),Zero), Set32(Member(14,0),Bits(0x2000_0000)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), At(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Region(14,4), Set32(Member(0,4),Bits(0x2080_0000)), Set32(Member(9,0),Zero), Set32(Member(14,0),Bits(0x2000_0000)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), At(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0xb), Region(9,4), Region(14,4), Set32(Member(0,4),Bits(0x2000_0000)), Set32(Member(9,0),Bits(0x2000_0000)), Set32(Member(14,0),Bits(0x2000_8000)), Answer(0x0055_82f0, &[Sample(7), Sample(12)]), Answer(0x0069_1140, &[Bits(0x20), Bits(0x40)]), Answer(0x0069_9af0, &[At(9), At(14)])]], false).run().assert_same();
}

#[test]
fn spectator_threat_info_update_set_targeted_paths() {
    Diff::new(entry!(
        0x009f_7230,
        combat_behavior::spectator_threat_info_update_set_targeted(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), Zero),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3), Sample(6)]),
                Answer(0x00ec_43fb, &[Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(2)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3), Sample(6)]),
                Answer(0x00ec_43fb, &[Bits(1), Zero]),
                Answer(0x0056_4db0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 0), Bits(0xfffb_fffc)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3), Sample(6)]),
                Answer(0x00ec_43fb, &[Zero, Bits(0x8000_0000)]),
                Answer(0x0056_4db0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatgroup_construct_paths() {
    Diff::new(entry!(
        0x0098_bbc0,
        combat_behavior::combatgroup_construct(Ptr)
    ))
    .family(&AI)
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

#[test]
fn combatgroup_initialize_paths() {
    Diff::new(entry!(
        0x0098_ddd0,
        combat_behavior::combatgroup_initialize(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0xc)]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_location_set_ref_paths() {
    Diff::new(entry!(
        0x0099_7400,
        combat_behavior::combat_location_set_ref(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Region(3, 0x10),
            Answer(0x0057_5650, &[At(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_update_f_radius_paths() {
    Diff::new(entry!(
        0x0099_75c0,
        combat_behavior::combatstate_update_f_radius(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            Set32(Global(0x0108_df70), Sample(2)),
            Answer(0x0043_5de0, &[Sample(3)]),
            Answer(0x006d_bde0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combatstate_update_f_last_attack_time_stamp_2_paths() {
    Diff::new(entry!(
        0x0099_a680,
        combat_behavior::combatstate_update_f_last_attack_time_stamp_2(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xa0),
            Answer(0x0043_5dd0, &[Sample(2)]),
            Answer(0x0043_5de0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_state_add_unreachable_location_paths() {
    Diff::new(entry!(
        0x009a_0ec0,
        combat_behavior::combat_state_add_unreachable_location(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x10),
            Region(3, 0x10),
            Region(14, 0x14),
            Answer(0x0078_81d0, &[Sample(2)]),
            Answer(0x006b_3160, &[At(3), At(14)]),
            Answer(0x0043_5dd0, &[Sample(12)]),
            Answer(0x0043_5de0, &[Sample(13)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn combat_procedure_attack_grenade_construct_paths() {
    Diff::new(
        entry!(0x009c_adf0, combat_behavior::combat_procedure_attack_grenade_construct(Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x31),
            Set32(Global(0x011f_426c), Sample(5)),
            Set32(Global(0x011f_4270), Sample(7)),
            Set32(Global(0x011f_4274), Sample(9)),
            Answer(0x009c_a680, &[Sample(1)]),
            Answer(0x0090_6f60, &[Sample(15)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn combatprocedureattackgrenade_construct_paths() {
    Diff::new(entry!(0x009c_aee0, combat_behavior::combatprocedureattackgrenade_construct(Ptr, Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2)]), Region(0,0x31), Region(1,0xc), Set32(Global(0x011f_426c),Sample(13)), Set32(Global(0x011f_4270),Sample(15)), Set32(Global(0x011f_4274),Sample(17)), Answer(0x009c_a680, &[Sample(3)]), Answer(0x0090_6f60, &[Sample(20)])]], false).run().assert_same();
}

#[test]
fn construct_paths() {
    Diff::new(entry!(0x009d_3a00, combat_behavior::construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Global(0x011f_426c), Sample(13)),
                Set32(Global(0x011f_4270), Sample(15)),
                Set32(Global(0x011f_4274), Sample(17)),
                Set32(Global(0x0109_14d0), Sample(21)),
                Answer(0x009c_a680, &[Sample(1)]),
                Answer(0x0090_6f60, &[Sample(7), Sample(8)]),
                Answer(0x0097_ede0, &[Sample(19), Sample(20)]),
                Answer(0x0043_5de0, &[Sample(22)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn spectator_threat_info_initialize_source_position_paths() {
    Diff::new(entry!(0x009f_7050, combat_behavior::spectator_threat_info_initialize_source_position(Ptr, Ptr) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x20), Region(1,0xc)]], false).run().assert_same();
}

#[test]
fn spectator_threat_info_initialize_target_position_paths() {
    Diff::new(entry!(0x009f_7080, combat_behavior::spectator_threat_info_initialize_target_position(Ptr, Ptr) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(0,0x2c), Region(1,0xc)]], false).run().assert_same();
}

#[test]
fn explosion_invoke_global_paths() {
    Diff::new(entry!(
        0x009a_fca0,
        combat_behavior::explosion_invoke_global(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x0126_8430), Bits(0x00ff_3d00)),
            Answer(0x00ff_3d00, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
