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

use engine_typed::cell_refs::{reference_streams, CELL_REFS};

#[test]
fn queued_tree_use_distant_3d_paths() {
    Diff::new(entry!(
        0x0044_0fd0,
        reference_streams::queued_tree_use_distant_3d(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x24),
                Set32(Member(0, 0x28), At(1)),
                Answer(0x0051_cba0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x24),
                Region(3, 0xa4),
                Region(4, 4),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(3, 0xa0), At(4)),
                Answer(0x0051_cba0, &[At(3)]),
                Answer(0x0054_95f0, &[Sample(6)]),
                Answer(0x00a6_7050, &[Sample(7)]),
                Answer(0x0044_10d0, &[Sample(8)]),
                Answer(0x0044_10f0, &[Sample(9)]),
                Answer(0x00b5_7e30, &[Sample(10)]),
                Answer(0x00a5_9d30, &[Zero]),
                Slot(0, 0x34, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x24),
                Region(3, 0xa4),
                Region(4, 4),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(3, 0xa0), At(4)),
                Answer(0x0051_cba0, &[At(3)]),
                Answer(0x0054_95f0, &[Sample(6)]),
                Answer(0x00a6_7050, &[Sample(7)]),
                Answer(0x0044_10d0, &[Sample(8)]),
                Answer(0x0044_10f0, &[Sample(9)]),
                Answer(0x00b5_7e30, &[Sample(10)]),
                Answer(0x00a5_9d30, &[Bits(1), Sample(12)]),
                Answer(0x0044_1110, &[Zero]),
                Slot(0, 0x34, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x24),
                Region(3, 0xa4),
                Region(4, 4),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(3, 0xa0), At(4)),
                Answer(0x0051_cba0, &[At(3)]),
                Answer(0x0054_95f0, &[Sample(6)]),
                Answer(0x00a6_7050, &[Sample(7)]),
                Answer(0x0044_10d0, &[Sample(8)]),
                Answer(0x0044_10f0, &[Sample(9)]),
                Answer(0x00b5_7e30, &[Sample(10)]),
                Answer(0x00a5_9d30, &[Bits(1), Sample(12), Zero]),
                Answer(0x0044_1110, &[Bits(0xb)]),
                Slot(0, 0x34, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 0x24),
                Region(3, 0xa4),
                Region(4, 4),
                Set32(Member(0, 0x28), At(1)),
                Set32(Member(3, 0xa0), At(4)),
                Answer(0x0051_cba0, &[At(3)]),
                Answer(0x0054_95f0, &[Sample(6)]),
                Answer(0x00a6_7050, &[Sample(7)]),
                Answer(0x0044_10d0, &[Sample(8)]),
                Answer(0x0044_10f0, &[Sample(9)]),
                Answer(0x00b5_7e30, &[Sample(10)]),
                Answer(0x00a5_9d30, &[Bits(1), Sample(12), Bits(1)]),
                Answer(0x0044_1110, &[Bits(0xb)]),
                Answer(0x0044_1130, &[Sample(15), Sample(16)]),
                Slot(0, 0x34, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn biped_anim_load_face_gen_model_paths() {
    const SLOTS: &[&[Setup]] = &[
        &[
            Arguments(&[At(0), Bits(1)]),
            Region(0, 0x44),
            Region(3, 4),
            Set32(Member(0, 0x40), At(3)),
            Answer(0x0045_38a0, &[Sample(2)]),
            Answer(0x0040_37b0, &[Sample(4)]),
            Answer(0x0040_6d30, &[Sample(5)]),
            Slot(3, 0x14, &[Sample(6)]),
            Answer(0x0040_6d50, &[Sample(7)]),
            Answer(0x0065_3520, &[Sample(8)]),
            Answer(0x0065_1b50, &[Sample(9)]),
            Answer(0x0040_37d0, &[Sample(10)]),
            Answer(0x0045_38c0, &[Sample(11)]),
        ],
        &[
            Arguments(&[At(0), Bits(1)]),
            Region(0, 0x44),
            Set32(Member(0, 0x40), Zero),
            Answer(0x0045_38a0, &[Sample(2)]),
            Answer(0x0045_38c0, &[Sample(11)]),
        ],
    ];
    Diff::new(
        entry!(0x004a_e790, reference_streams::biped_anim_load_face_gen_model(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(SEEDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        if case.word(2) != 0 {
            e.ext_free::<engine_core::extend::PartLockBeforeFaceGen>();
        }
        world(e, SLOTS[case.word(0) as usize], case.word(1))
    })
    .run()
    .assert_same();
}

#[test]
fn biped_anim_clone_helmet_paths() {
    Diff::new(
        entry!(0x004a_e910, reference_streams::biped_anim_clone_helmet(Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(1), Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x44), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero, Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x44), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x44), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x44), Zero),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x44), Zero),
                Set32(Global(0x011d_ea10), Sample(8)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Bits(0x80)]),
                Answer(0x0045_7ba0, &[Sample(9)]),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(16, 4),
                Region(19, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), At(16)),
                Set32(Member(0, 0x3c), At(19)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Bits(1)]),
                Answer(0x00b4_dec0, &[Sample(13)]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(16, 0x1c, &[Bits(1)]),
                Answer(0x0048_afe0, &[Sample(18)]),
                Slot(19, 0xac, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(16, 4),
                Region(19, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), At(16)),
                Set32(Member(0, 0x3c), At(19)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(16, 0x1c, &[Bits(1)]),
                Answer(0x0048_afe0, &[Sample(18)]),
                Slot(19, 0xac, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(19, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x3c), At(19)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(19, 0xac, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(16, 4),
                Region(19, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), At(16)),
                Set32(Member(0, 0x3c), At(19)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(16, 0x1c, &[Zero]),
                Slot(19, 0xac, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(16, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), At(16)),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(16, 0x1c, &[Zero]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0400_0000), Bits(8), Bits(1)]),
                Region(0, 0x48),
                Region(16, 4),
                Region(19, 4),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x40), At(16)),
                Set32(Member(0, 0x3c), At(19)),
                Answer(0x004a_d050, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x004b_5bf0, &[Zero]),
                Answer(0x00a5_d2c0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0044_0460, &[Sample(14)]),
                Answer(0x0043_fa80, &[Sample(15)]),
                Slot(16, 0x1c, &[Zero]),
                Slot(19, 0xac, &[Bits(1)]),
                Answer(0x004b_7660, &[Sample(21)]),
                Answer(0x0045_cec0, &[Sample(22)]),
                Answer(0x004a_d270, &[Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bipedanim_test_string_copy_paths() {
    Diff::new(
        entry!(0x004a_f950, reference_streams::bipedanim_test_string_copy(Ptr, Ptr, Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Slot(1, 0x14, &[Sample(3)]),
                Answer(0x0040_6d30, &[Sample(4)]),
                Answer(0x0040_ab30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(5, 4),
                Slot(1, 0x14, &[Sample(3)]),
                Answer(0x0040_6d30, &[Sample(4)]),
                Answer(0x0040_ab30, &[At(5)]),
                Answer(0x0040_6d50, &[Sample(7)]),
                Answer(0x0040_6d00, &[Sample(8)]),
                Answer(0x0045_6a20, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_form_type_paths() {
    Diff::new(entry!(
        0x0054_53b0,
        reference_streams::tesobjectcell_invoke_form_type(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc8),
                Set32(Member(0, 0xc4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc8),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 4),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Region(4, 4),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Slot(1, 0x1d0, &[Bits(0x4000_0000), At(4)]),
                Answer(0x0040_1170, &[Bits(0x1e)]),
                Slot(4, 0xc, &[Sample(7)]),
                Answer(0x0084_4700, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Region(13, 4),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Slot(1, 0x1d0, &[Bits(0x4000_0000), Bits(0x3434_0000)]),
                Answer(0x0040_1170, &[Bits(0x1000_001e)]),
                Answer(0x00b5_7c60, &[Sample(9)]),
                Answer(0x00a5_a040, &[Sample(10)]),
                Answer(0x0056_9580, &[Bits(0x343d_0000)]),
                Slot(13, 0xc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Region(13, 4),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Set32(Global(0x011d_ea3c), Sample(12)),
                Slot(1, 0x1d0, &[Bits(0x4000_0000), Bits(0x3434_0000)]),
                Answer(0x0040_1170, &[Bits(0x1000_001e)]),
                Answer(0x00b5_7c60, &[Sample(9)]),
                Answer(0x00a5_a040, &[Sample(10)]),
                Answer(0x0056_9580, &[Zero]),
                Answer(0x0054_54d0, &[At(13)]),
                Slot(13, 0xc0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Set32(Global(0x011d_ea3c), Sample(12)),
                Slot(1, 0x1d0, &[Bits(0x4000_0000), Bits(0x3434_0000)]),
                Answer(0x0040_1170, &[Bits(0x1000_001e)]),
                Answer(0x00b5_7c60, &[Sample(9)]),
                Answer(0x00a5_a040, &[Sample(10)]),
                Answer(0x0056_9580, &[Zero]),
                Answer(0x0054_54d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Region(13, 4),
                Set32(Member(0, 0xc4), Bits(0x4000_0000)),
                Set32(Global(0x011d_ea3c), Sample(12)),
                Slot(1, 0x1d0, &[Bits(0x4000_0000), Bits(0x3434_0000)]),
                Answer(0x0040_1170, &[Bits(0x1000_001e)]),
                Answer(0x00b5_7c60, &[Sample(9)]),
                Answer(0x00a5_a040, &[Sample(10)]),
                Answer(0x0056_9580, &[Zero]),
                Answer(0x0054_54d0, &[At(13)]),
                Slot(13, 0xc0, &[Bits(0x8000_0000)]),
                Answer(0x00a5_9d30, &[Sample(15)]),
                Answer(0x00b5_5480, &[Sample(16)]),
                Answer(0x0084_4700, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_cell_get_int_seen_section_paths() {
    Diff::new(entry!(0x0055_6ef0, reference_streams::tes_object_cell_get_int_seen_section(Ptr, i32, i32, u8) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Zero, Zero, Zero, Bits(1)]), Answer(0x0042_5fd0, &[Zero])], &[Arguments(&[Zero, Zero, Zero, Zero]), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Zero, Zero, Zero, Zero]), Region(6,0x2c), Region(9,0x2c), Set8(Member(6,0x24),Bits(4)), Set8(Member(6,0x25),Zero), Set32(Member(6,0x28),At(9)), Set8(Member(9,0x24),Zero), Set8(Member(9,0x25),Bits(2)), Set32(Member(9,0x28),Zero), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[At(6)])], &[Arguments(&[Zero, Zero, Zero, Zero]), Region(6,0x2c), Region(9,0x26), Set8(Member(6,0x24),Bits(4)), Set8(Member(6,0x25),Zero), Set32(Member(6,0x28),At(9)), Set8(Member(9,0x24),Zero), Set8(Member(9,0x25),Zero), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[At(6)])], &[Arguments(&[Zero, Zero, Zero, Bits(8)]), Region(6,0x2c), Region(9,0x2c), Set8(Member(6,0x24),Bits(4)), Set8(Member(6,0x25),Zero), Set32(Member(6,0x28),At(9)), Set8(Member(9,0x24),Bits(4)), Set8(Member(9,0x25),Bits(1)), Set32(Member(9,0x28),Zero), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[At(6)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0087_a100, &[Sample(14)])], &[Arguments(&[Zero, Zero, Zero, Bits(8)]), Region(6,0x2c), Region(9,0x2c), Set8(Member(6,0x24),Bits(4)), Set8(Member(6,0x25),Zero), Set32(Member(6,0x28),At(9)), Set8(Member(9,0x24),Bits(4)), Set8(Member(9,0x25),Bits(1)), Set32(Member(9,0x28),Zero), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[At(6)]), Answer(0x0040_1000, &[Zero])], &[Arguments(&[At(0), Zero, Zero, Bits(8)]), Region(0,4), Answer(0x0042_5fd0, &[Bits(1)]), Answer(0x0055_5bc0, &[Sample(5)]), Answer(0x00ec_43fb, &[Zero]), Answer(0x0040_1000, &[Bits(0x80)]), Answer(0x0087_a100, &[Sample(14)]), Answer(0x0046_10d0, &[Sample(15)]), Answer(0x0042_1940, &[Sample(16)]), Slot(0,0x48, &[Sample(17)])]], false).run().assert_same();
}

#[test]
fn tes_object_refr_set_marker_reserved_paths() {
    Diff::new(entry!(
        0x0056_8150,
        reference_streams::tes_object_refr_set_marker_reserved(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Region(5, 0x10),
                Set32(Member(5, 0xc), Zero),
                Slot(0, 0x48, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(8)]),
                Answer(0x0041_0220, &[At(5)]),
                Answer(0x0043_2fc0, &[Sample(6)]),
                Answer(0x0041_0020, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Slot(0, 0x48, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_0220, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Region(5, 0x10),
                Set32(Member(5, 0xc), Bits(1)),
                Slot(0, 0x48, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_0220, &[At(5)]),
                Answer(0x0043_2fc0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Slot(0, 0x48, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(12)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0040_ff60, &[Sample(13)]),
                Answer(0x0043_2fc0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Slot(0, 0x48, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(12)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0043_2f50, &[Sample(11)]),
                Answer(0x0040_ff60, &[Sample(13)]),
                Answer(0x0043_2fc0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_actor_field_108_paths() {
    Diff::new(
        entry!(0x0056_8ad0, reference_streams::tesobjectrefr_query_actor_field_108(Ptr) -> f32),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Set32(Global(0x0101_2054), Sample(1)),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x004f_8960, &[Zero]),
                SlotAt(Member(0, 0xa4), 128, 8, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0101_2054), Sample(1)),
                Slot(0, 0x100, &[Zero]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0101_2054), Sample(1)),
                Set32(Global(0x0101_6410), Sample(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Answer(0x004f_8960, &[Bits(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(7, 4),
                Set32(Global(0x0101_2054), Sample(1)),
                Slot(0, 0x100, &[Zero]),
                Answer(0x00ec_43fb, &[At(7)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[Zero]),
                Slot(7, 0x10, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(9, 0x10),
                Set32(Global(0x0101_2054), Sample(1)),
                Slot(0, 0x100, &[Zero]),
                Answer(0x00ec_43fb, &[Bits(0x3437_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[At(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn set_reference_health_paths() {
    Diff::new(entry!(
        0x0056_8bd0,
        reference_streams::set_reference_health(Ptr, f32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xbf80_0200)]),
                Region(0, 0x24),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xbf80_0200)]),
                Region(0, 0x24),
                Region(3, 4),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(10)]),
                Answer(0x0041_0220, &[Zero]),
                Slot(3, 0x10, &[Bits(0x2403_82ff)]),
                Answer(0x0041_9970, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xcac0_0000)]),
                Region(0, 0x24),
                Region(3, 4),
                Region(5, 0x10),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_0220, &[At(5)]),
                Slot(3, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4d91_5808)]),
                Region(0, 0x24),
                Region(3, 4),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x005d_43c0, &[Sample(4), Sample(7)]),
                Answer(0x0041_0220, &[Bits(0x3435_0000)]),
                Slot(3, 0x10, &[Bits(0x122b_0100)]),
                Answer(0x0041_0020, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4d91_5808)]),
                Region(0, 0x24),
                Region(3, 4),
                Answer(0x00ec_43fb, &[At(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_0220, &[Zero]),
                Slot(3, 0x10, &[Bits(0x122b_0100)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_add_teleport_paths() {
    Diff::new(entry!(0x0056_8e70, reference_streams::tes_object_refr_add_teleport(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0056_8e50, &[Zero]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0043_a160, &[Sample(3)]),
                    Answer(0x005d_43c0, &[Sample(4)]),
                    Answer(0x0041_9120, &[Sample(5)]),
                    Slot(0, 0x48, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0056_8e50, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0056_8e50, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005d_43c0, &[Sample(4)]),
                    Answer(0x0041_9120, &[Sample(5)]),
                    Slot(0, 0x48, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_remove_teleport_paths() {
    Diff::new(entry!(
        0x0056_8f30,
        reference_streams::tes_object_refr_remove_teleport(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(4, 0x10),
                Region(0, 4),
                Set32(Member(4, 0xc), Bits(1)),
                Answer(0x005d_43c0, &[Sample(1), Sample(3), Sample(7)]),
                Answer(0x0041_ae90, &[Sample(2)]),
                Answer(0x0042_e2a0, &[At(4)]),
                Answer(0x0045_34f0, &[Sample(6)]),
                Answer(0x0042_e730, &[Sample(8)]),
                Slot(0, 0x4c, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(1), Sample(3)]),
                Answer(0x0041_ae90, &[Sample(2)]),
                Answer(0x0042_e2a0, &[Zero]),
                Slot(0, 0x4c, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(4, 0x10),
                Region(0, 4),
                Set32(Member(4, 0xc), Zero),
                Answer(0x005d_43c0, &[Sample(1), Sample(3), Sample(7)]),
                Answer(0x0041_ae90, &[Sample(2)]),
                Answer(0x0042_e2a0, &[At(4)]),
                Answer(0x0042_e730, &[Sample(8)]),
                Slot(0, 0x4c, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_set_parent_cell_paths() {
    Diff::new(entry!(
        0x0057_5bb0,
        reference_streams::tes_object_refr_set_parent_cell(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x64), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Bits(0x0010_0000)]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x0101_5f5c), Sample(8)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Zero]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x0101_5f5c), Sample(8)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400)]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Bits(0x80)]),
                Answer(0x0054_71e0, &[Sample(7)]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400)]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x3430_0000)),
                Set32(Member(0, 0x68), Zero),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Bits(0x80)]),
                Answer(0x0054_71e0, &[Sample(7)]),
                Answer(0x0057_5c90, &[Sample(11)]),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400)]),
                Region(0, 0x68),
                Region(5, 0xc),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x3430_0000)),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Bits(0x80)]),
                Answer(0x0054_71e0, &[Sample(7)]),
                Answer(0x0057_5c90, &[Sample(11)]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400)]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Region(13, 4),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x3430_0000)),
                Set32(Member(0, 0x68), At(13)),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Bits(0x80)]),
                Answer(0x0054_71e0, &[Sample(7)]),
                Answer(0x0057_5c90, &[Sample(11)]),
                Slot(0, 0x100, &[Bits(2)]),
                Slot(13, 0x6ac, &[Sample(14)]),
                Answer(0x0093_1850, &[Zero]),
                Slot(0, 0x240, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x400)]),
                Region(0, 0x6c),
                Region(5, 0xc),
                Region(13, 4),
                Set32(Member(0, 0x64), At(5)),
                Set32(Global(0x011d_ea3c), Bits(0x3430_0000)),
                Set32(Member(0, 0x68), At(13)),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_f1d0, &[Zero]),
                Answer(0x0045_18e0, &[Bits(0x80)]),
                Answer(0x0054_71e0, &[Sample(7)]),
                Answer(0x0057_5c90, &[Sample(11)]),
                Slot(0, 0x100, &[Bits(2)]),
                Slot(13, 0x6ac, &[Sample(14)]),
                Answer(0x0093_1850, &[Bits(0x800)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_get_interior_paths() {
    Diff::new(entry!(0x0057_5d10, reference_streams::tes_object_refr_get_interior(Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Answer(0x008d_6f30, &[Bits(1)]),
                    Answer(0x0042_5fd0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Answer(0x008d_6f30, &[Zero]),
                    SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Answer(0x008d_6f30, &[Zero]),
                    SlotAt(Member(0, 0x18), 128, 0, &[Bits(1)]),
                    Answer(0x0054_ddd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Answer(0x008d_6f30, &[Zero]),
                    SlotAt(Member(0, 0x18), 128, 0, &[Bits(1)]),
                    Answer(0x0054_ddd0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_world_space_paths() {
    Diff::new(entry!(0x0057_5d70, reference_streams::tes_object_refr_get_world_space(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Answer(0x008d_6f30, &[Zero]),
                    SlotAt(Member(0, 0x18), 128, 0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x008d_6f30, &[Bits(0x8000_0000)]),
                    Answer(0x0054_ddd0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn non_actor_magic_caster_query_argument_paths() {
    Diff::new(
        entry!(0x0057_5e30, reference_streams::non_actor_magic_caster_query_argument(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(1), Sample(6)]),
                Answer(0x0041_0220, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_5ad0, &[Zero]),
                Answer(0x0040_ff60, &[Sample(7)]),
                Slot(0, 0x48, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_0220, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(1), Sample(6)]),
                Answer(0x0041_0220, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0040_ff60, &[Sample(7)]),
                Slot(0, 0x48, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn non_actor_magic_target_query_argument_paths() {
    Diff::new(
        entry!(0x0057_5f30, reference_streams::non_actor_magic_target_query_argument(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0057_6040, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(8)]),
                Answer(0x0041_0220, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0040_ff60, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0057_6040, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0057_6040, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_0220, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0057_6040, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(8)]),
                Answer(0x0041_0220, &[Sample(4)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_5fd0, &[Zero]),
                Answer(0x0040_ff60, &[Sample(9)]),
                Slot(0, 0x48, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_get_extra_list_paths() {
    Diff::new(entry!(
        0x0057_7390,
        reference_streams::tesobjectrefr_update_get_extra_list(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Bits(0x8000_0000)]),
                Answer(0x0056_c7f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(3, 4),
                Region(0, 0x24),
                Set32(Global(0x0101_df44), Sample(6)),
                Set32(Member(0, 0x20), Zero),
                Set32(Global(0x011c_a240), Zero),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[At(3)]),
                Answer(0x0056_c7f0, &[Bits(0x8000_0000)]),
                Answer(0x0041_3f90, &[Sample(5)]),
                Slot(3, 8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(3, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Set32(Global(0x011c_a240), Zero),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[At(3)]),
                Answer(0x0056_c7f0, &[Bits(0x8000_0000)]),
                Answer(0x0041_3f90, &[Sample(5)]),
                Slot(3, 8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(3, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Global(0x011c_a240), Zero),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[At(3)]),
                Answer(0x0056_c7f0, &[Bits(0x8000_0000)]),
                Answer(0x0041_3f90, &[Sample(5)]),
                Slot(3, 8, &[Sample(7)]),
                Slot(0, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(3, 4),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Global(0x011c_a240), Zero),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[At(3)]),
                Answer(0x0056_c7f0, &[Bits(0x8000_0000)]),
                Answer(0x0041_3f90, &[Sample(5)]),
                Slot(3, 8, &[Sample(7)]),
                Slot(0, 0x1d0, &[Bits(0x4000_0000), Sample(11)]),
                Answer(0x0045_0f90, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn check_within_multi_bound_task_run_paths() {
    Diff::new(entry!(
        0x0057_a9f0,
        reference_streams::check_within_multi_bound_task_run(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Slot(1, 0x10, &[Bits(1)]),
                Answer(0x009a_d610, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 4),
                Set32(Member(0, 0x1c), At(1)),
                Slot(1, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 4),
                Region(4, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x18), At(4)),
                Slot(1, 0x10, &[Bits(2)]),
                Answer(0x009a_d610, &[Bits(0x8000_0000)]),
                Slot(4, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Region(1, 4),
                Region(4, 4),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(0, 0x18), At(4)),
                Slot(1, 0x10, &[Bits(2)]),
                Answer(0x009a_d610, &[Bits(0x8000_0000)]),
                Slot(4, 0x1d0, &[Bits(1)]),
                Answer(0x0056_9670, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_update_p_loaded_data_paths() {
    Diff::new(entry!(
        0x0057_b0d0,
        reference_streams::tesobjectrefr_update_p_loaded_data(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Set32(Global(0x0101_5f5c), Sample(15)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_f030, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Region(3, 0xc),
                Region(5, 4),
                Region(7, 0xc),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_f030, &[At(5)]),
                Slot(5, 0x1f4, &[At(7)]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_f030, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(11), Sample(13)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0054_71e0, &[Sample(14)]),
                Slot(0, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_f030, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(11), Sample(13)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0054_71e0, &[Sample(14)]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x0093_06d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x68),
                Region(3, 0xc),
                Set32(Member(0, 0x64), At(3)),
                Set32(Member(3, 0), Bits(1)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_f030, &[Zero]),
                Answer(0x008d_6f30, &[Bits(0x8000_0000), Sample(11), Sample(13)]),
                Answer(0x0045_18e0, &[Bits(1)]),
                Answer(0x0054_71e0, &[Sample(14)]),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x0093_06d0, &[Bits(0x0400_0000)]),
                Answer(0x0057_b0a0, &[Sample(18)]),
                Answer(0x0057_b1d0, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn model_loader_copy_filename_list_paths() {
    Diff::new(entry!(0x0044_7850, reference_streams::model_loader_copy_filename_list(Ptr, u32, u32) -> u32))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), Zero]),
                    Region(1, 8),
                    Set32(Member(1, 4), Zero),
                    Answer(0x0040_1000, &[Bits(0x0004_0000), Sample(7)]),
                    Answer(0x0096_a2d0, &[Sample(4)]),
                    Answer(0x0044_a670, &[Sample(6)]),
                    Answer(0x0040_6d30, &[Sample(8)]),
                    Answer(0x005a_e3d0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Bits(0x800)]),
                    Region(1, 8),
                    Set32(Member(1, 4), Zero),
                    Answer(0x0044_a670, &[Sample(6)]),
                    Answer(0x0040_1000, &[Sample(7)]),
                    Answer(0x0040_6d30, &[Sample(8)]),
                    Answer(0x005a_e3d0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Zero]),
                    Region(1, 8),
                    Set32(Member(1, 4), Zero),
                    Answer(0x0040_1000, &[Zero, Sample(7)]),
                    Answer(0x0044_a670, &[Sample(6)]),
                    Answer(0x0040_6d30, &[Sample(8)]),
                    Answer(0x005a_e3d0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Zero]),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Zero]),
                    Region(1, 8),
                    Region(10, 8),
                    Set32(Member(1, 4), At(10)),
                    Set32(Member(10, 4), Zero),
                    Answer(0x0040_1000, &[Zero, Sample(7), Sample(13)]),
                    Answer(0x0044_a670, &[Sample(6), Sample(12)]),
                    Answer(0x0040_6d30, &[Sample(8), Sample(14)]),
                    Answer(0x005a_e3d0, &[Sample(9), Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bgsprimitive_query_get_size_413_fc0_paths() {
    Diff::new(
        entry!(0x004a_4d40, reference_streams::bgsprimitive_query_get_size_413_fc0(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(6, 0xc),
                Region(8, 4),
                Set32(Global(0x0101_62c0), Sample(1)),
                Set32(Member(0, 4), Bits(3)),
                Answer(0x0041_3fc0, &[Sample(3), At(6), At(8)]),
                Answer(0x0045_bb20, &[Sample(4)]),
                Answer(0x0041_3f90, &[Sample(5), Sample(11)]),
                Answer(0x0045_2dc0, &[Sample(10)]),
                Answer(0x004a_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_62c0), Sample(1)),
                Set32(Member(0, 4), Bits(0x8000_0003)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_62c0), Sample(1)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0041_3fc0, &[Sample(13)]),
                Answer(0x0045_bb20, &[Sample(14)]),
                Answer(0x0041_3f90, &[Sample(15)]),
                Answer(0x004a_5040, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_62c0), Sample(1)),
                Set32(Member(0, 4), Bits(2)),
                Answer(0x0041_3f90, &[Sample(17)]),
                Answer(0x004a_7bd0, &[Sample(18)]),
                Answer(0x004a_5100, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bipedanim_invoke_body_mod_texture_name_paths() {
    Diff::new(entry!(
        0x004a_bfe0,
        reference_streams::bipedanim_invoke_body_mod_texture_name(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2), Sample(3)])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x004a_c110, &[Sample(10), Sample(12)]),
                Answer(0x0061_47e0, &[Sample(11)]),
                Answer(0x0061_48f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0002), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x004a_c130, &[Sample(7)]),
                Answer(0x004a_c110, &[Sample(10), Sample(12)]),
                Answer(0x0061_47e0, &[Sample(11)]),
                Answer(0x0061_48f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0006), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x004a_c130, &[Sample(7), Sample(8)]),
                Answer(0x004a_c110, &[Sample(10), Sample(12)]),
                Answer(0x0061_47e0, &[Sample(11)]),
                Answer(0x0061_48f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_000c), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x004a_c130, &[Sample(8), Sample(9)]),
                Answer(0x004a_c110, &[Sample(10), Sample(12)]),
                Answer(0x0061_47e0, &[Sample(11)]),
                Answer(0x0061_48f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_000a), Sample(2), Sample(3)]),
                Region(0, 0x2b4),
                Region(4, 0x24),
                Set32(Member(0, 0x2b0), At(4)),
                Set32(Global(0x011c_3b3c), Sample(14)),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x004a_c130, &[Sample(7), Sample(9)]),
                Answer(0x004a_c110, &[Sample(10), Sample(12)]),
                Answer(0x0061_47e0, &[Sample(11)]),
                Answer(0x0061_48f0, &[Bits(1)]),
                Answer(0x0044_36c0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn ni_pointer_read_global_paths() {
    Diff::new(entry!(0x004a_f8a0, reference_streams::ni_pointer_read_global() -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0x11a4),
                    Set32(Global(0x011d_59e8), At(0)),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_59e8), Zero),
                    Answer(0x0063_3c90, &[Sample(2)]),
                    Answer(0x0045_cec0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn bipedanim_query_path_table_paths() {
    Diff::new(
        entry!(0x004a_fa50, reference_streams::bipedanim_query_path_table(Ptr, u32, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[
                Sample(0),
                Bits(0x0a9e_d028),
                Bits(0xffff_e0d0),
            ])],
            &[
                Arguments(&[Sample(0), Bits(0x1549_7c0a), Zero]),
                Answer(0x004a_f950, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1549_7c0a), Zero]),
                Answer(0x004a_f950, &[Bits(1)]),
                Answer(0x004a_fa20, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bipedanim_update_ni_pointer_differs_paths() {
    Diff::new(entry!(
        0x004a_fe50,
        reference_streams::bipedanim_update_ni_pointer_differs(Ptr)
    ))
    .family(&CELL_REFS)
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
                Set16(Member(0, 0xa), Bits(0x2000)),
                Answer(0x0063_3c90, &[Sample(3), Sample(6)]),
                Answer(0x0063_1820, &[Zero, Bits(1)]),
                Answer(0x0045_cec0, &[Sample(5), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_form_type_2_paths() {
    Diff::new(entry!(
        0x0054_54f0,
        reference_streams::tesobjectcell_invoke_form_type_2(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc8),
                Set32(Member(0, 0xc4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Set32(Member(0, 0xc4), Bits(1)),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0056_9580, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Set32(Member(0, 0xc4), Bits(1)),
                Answer(0x0040_1170, &[Bits(0x1e)]),
                Answer(0x0040_5430, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc8),
                Region(1, 0x24),
                Set32(Member(0, 0xc4), Bits(1)),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0056_9580, &[Bits(1)]),
                Answer(0x0040_5430, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_get_p_loaded_data_paths() {
    Diff::new(entry!(0x0054_5710, reference_streams::tesobjectcell_get_p_loaded_data(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc8),
                    Set32(Member(0, 0xc4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc8),
                    Set32(Member(0, 0xc4), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectcell_update_cell_empty_call_paths() {
    Diff::new(entry!(
        0x0055_5570,
        reference_streams::tesobjectcell_update_cell_empty_call(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x26),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Zero]),
                Answer(0x0055_5be0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x4000_0000)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Zero]),
                Answer(0x0054_6b10, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_invoke_cell_call_with_two_words_paths() {
    Diff::new(entry!(
        0x0055_55d0,
        reference_streams::tesobjectcell_invoke_cell_call_with_two_words(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(8), Sample(2)]),
                Answer(0x008d_0600, &[Sample(3)]),
                Answer(0x0054_6a40, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x008d_0600, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(8), Sample(2)]),
                Answer(0x008d_0600, &[Sample(3)]),
                Answer(0x0054_6a40, &[Bits(1)]),
                Answer(0x0048_39c0, &[Sample(5)]),
                Answer(0x0054_6bf0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectcell_query_cell_is_interior_paths() {
    Diff::new(
        entry!(0x0055_5ad0, reference_streams::tesobjectcell_query_cell_is_interior(Ptr) -> f32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0046_10d0, &[Sample(2)]),
                Answer(0x0042_1a40, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0042_5fd0, &[Zero])],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn vector_to_ni_reaches_replaced_entity_getter() {
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = calls.clone();
    Diff::new(entry!(
        0x0056_0d50,
        reference_streams::tesobjectrefr_invoke_vector_to_ni(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::collision::COLLISION)
    .inputs(&[Input::Of(SEEDS)])
    .setup(move |e, case| {
        let proxy = 0x3210_0000;
        let dest = 0x3210_0100;
        let replacement = case.word(0);
        e.register_double(0x004a_e750, move |_, _| Ret {
            eax: proxy,
            ..Ret::default()
        });
        let count = seen.clone();
        e.register_double(0x0056_0dc0, move |_, a| {
            assert_eq!(a, [proxy]);
            count.set(count.get() + 1);
            Ret {
                eax: replacement,
                ..Ret::default()
            }
        });
        e.register_double(0x0045_8620, move |_, a| {
            assert_eq!(a, [dest, replacement]);
            Ret::default()
        });
        vec![0x3210_0200, dest]
    })
    .run()
    .assert_same();
    assert_ne!(calls.get(), 0);
}

#[test]
fn tesobjectrefr_invoke_vector_to_ni_paths() {
    Diff::new(entry!(
        0x0056_0d50,
        reference_streams::tesobjectrefr_invoke_vector_to_ni(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
                Answer(0x0045_8b20, &[Sample(3)]),
                Answer(0x0045_8620, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x009d_9f40, &[Sample(4)]),
                Answer(0x0045_c650, &[Sample(5)]),
                Answer(0x0045_8620, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_vector_to_ni_velocity_paths() {
    Diff::new(entry!(
        0x0056_0de0,
        reference_streams::tesobjectrefr_invoke_vector_to_ni_velocity(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
                Answer(0x0045_8b20, &[Sample(3)]),
                Answer(0x004a_3970, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x009d_9f40, &[Sample(4), Sample(5)]),
                Answer(0x004a_3970, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_get_radius_paths() {
    Diff::new(entry!(0x0056_8cb0, reference_streams::tes_object_refr_get_radius(Ptr) -> f32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x0080_0001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x0004_0000)),
                    Answer(0x0040_1170, &[Bits(0x1e)]),
                    Answer(0x004f_d400, &[Sample(5)]),
                    Answer(0x005d_43c0, &[Sample(6)]),
                    Answer(0x0042_2320, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x0004_0000)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x0020_0000)),
                    Set32(Global(0x011c_a224), Bits(0x2000_0000)),
                    Set32(Global(0x011c_a228), Bits(0x0020_0000)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x0020_0000)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x0020_0000)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                    Answer(0x005d_43c0, &[Sample(10)]),
                    Answer(0x0042_2320, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Region(16, 4),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x400)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x0020_0000)),
                    Set32(Global(0x011c_a224), Bits(0x400)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                    Answer(0x005d_43c0, &[Sample(13)]),
                    Answer(0x0042_2320, &[Sample(14)]),
                    Answer(0x0040_eb10, &[Bits(1)]),
                    Answer(0x0043_d4d0, &[At(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x400)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x0020_0000)),
                    Set32(Global(0x011c_a224), Bits(0x400)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                    Answer(0x005d_43c0, &[Sample(13)]),
                    Answer(0x0042_2320, &[Sample(14)]),
                    Answer(0x0040_eb10, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x0020_0000)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x2020_0000)),
                    Set32(Global(0x011c_a224), Bits(0x400)),
                    Set32(Global(0x011c_a228), Bits(0x0020_0000)),
                    Set32(Global(0x0103_0020), Sample(22)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                    Answer(0x005d_43c0, &[Sample(19)]),
                    Answer(0x0042_2320, &[Sample(20)]),
                    Answer(0x0040_eb10, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0x10),
                    Set32(Member(0, 0x64), At(1)),
                    Set32(Member(1, 0xc), Bits(0x7f80_0001)),
                    Set32(Member(0, 0x20), Bits(0x0020_0000)),
                    Set32(Global(0x0101_7d00), Sample(8)),
                    Set32(Global(0x011c_a264), Bits(0x2020_0000)),
                    Set32(Global(0x011c_a224), Bits(0x400)),
                    Set32(Global(0x011c_a228), Bits(0x0020_0000)),
                    Answer(0x0040_1170, &[Bits(0x20)]),
                    Answer(0x005d_43c0, &[Sample(19)]),
                    Answer(0x0042_2320, &[Sample(20)]),
                    Answer(0x0040_eb10, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_linked_door_teleport_rotation_paths() {
    Diff::new(
        entry!(0x0056_9000, reference_streams::tes_object_refr_get_linked_door_teleport_rotation(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Member(1, 0), Zero),
                Answer(0x0056_8e50, &[At(1)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0056_8e50, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0056_8e50, &[At(1), Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0056_8e50, &[At(1), Bits(1)]),
                Answer(0x0046_0140, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_add_lock_paths() {
    Diff::new(entry!(0x0056_90a0, reference_streams::tes_object_refr_add_lock(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0056_9140, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x005d_43c0, &[Sample(4)]),
                    Answer(0x0041_9050, &[Sample(5)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0056_9140, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0056_9140, &[Zero]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0041_1b00, &[Sample(3)]),
                    Answer(0x005d_43c0, &[Sample(4)]),
                    Answer(0x0041_9050, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_x_target_paths() {
    Diff::new(
        entry!(0x0056_93d0, reference_streams::tesobjectrefr_query_extra_get_x_target(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Global(0x011c_a244), Zero),
                Set32(Global(0x011c_a248), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Set32(Global(0x011c_a244), Zero),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_1b40, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Bits(1)),
                Set32(Global(0x011c_a244), Zero),
                Set32(Global(0x011c_a248), Bits(1)),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_1b40, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_has_multi_bound_data_paths() {
    Diff::new(entry!(0x0056_9840, reference_streams::tesobjectrefr_query_has_multi_bound_data(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0043_9f90, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0043_9f90, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0042_1f00, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_multi_bound_half_extent_paths() {
    Diff::new(
        entry!(0x0056_9880, reference_streams::tes_object_refr_get_multi_bound_half_extent(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_9840, &[Zero]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Zero]),
                Answer(0x0056_9910, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_9840, &[Zero]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Bits(1)]),
                Answer(0x0050_0940, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_9840, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_9840, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Bits(1)]),
                Answer(0x0041_3fc0, &[Sample(5)]),
                Answer(0x0043_9090, &[Zero]),
                Answer(0x0050_0940, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_9840, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(2)]),
                Answer(0x0041_fbe0, &[Bits(1)]),
                Answer(0x0041_3fc0, &[Sample(5), Sample(7)]),
                Answer(0x0043_9090, &[Bits(1)]),
                Answer(0x0098_ddd0, &[Sample(8)]),
                Answer(0x0050_0940, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_get_multi_bound_paths() {
    Diff::new(entry!(0x0056_9920, reference_streams::tes_object_refr_get_multi_bound(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0043_9f90, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0043_9f90, &[Bits(0x80)]),
                    Answer(0x005d_43c0, &[Sample(3), Sample(6)]),
                    Answer(0x0042_2020, &[Zero]),
                    Answer(0x0043_9490, &[Sample(5)]),
                    Answer(0x0042_2050, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x20)),
                    Answer(0x0043_9f90, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0043_9f90, &[Bits(0x80)]),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0042_2020, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_multi_bound_room_paths() {
    Diff::new(
        entry!(0x0056_99b0, reference_streams::tes_object_refr_get_multi_bound_room(Ptr) -> u32),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0043_9f90, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x20)),
                Answer(0x0043_9f90, &[Bits(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(5)]),
                Answer(0x0042_0810, &[Bits(1)]),
                Answer(0x0042_0ed0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_0810, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(11, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(11, 8), Bits(1)),
                Set32(Member(11, 0xc), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(
                    0x005d_43c0,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(8),
                        Sample(10),
                        Sample(13),
                        Sample(15),
                    ],
                ),
                Answer(0x0042_0810, &[Bits(0x10)]),
                Answer(0x0042_0ed0, &[Zero]),
                Answer(0x0043_96e0, &[Sample(7)]),
                Answer(0x0042_0f00, &[Sample(9)]),
                Answer(0x0042_07e0, &[At(11)]),
                Answer(0x0042_0c10, &[Sample(14), Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(5), Sample(8), Sample(10)]),
                Answer(0x0042_0810, &[Bits(0x10)]),
                Answer(0x0042_0ed0, &[Zero]),
                Answer(0x0043_96e0, &[Sample(7)]),
                Answer(0x0042_0f00, &[Sample(9)]),
                Answer(0x0042_07e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(0x005d_43c0, &[Sample(3), Sample(5), Sample(8), Sample(10)]),
                Answer(0x0042_0810, &[Bits(0x10)]),
                Answer(0x0042_0ed0, &[Zero]),
                Answer(0x0043_96e0, &[Sample(7)]),
                Answer(0x0042_0f00, &[Sample(9)]),
                Answer(0x0042_07e0, &[Bits(0xffff_fff8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(11, 0x10),
                Region(17, 8),
                Set32(Member(0, 8), Zero),
                Set32(Member(11, 8), Bits(1)),
                Set32(Member(11, 0xc), At(17)),
                Set32(Member(17, 0), Bits(1)),
                Set32(Member(17, 4), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(
                    0x005d_43c0,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(8),
                        Sample(10),
                        Sample(13),
                        Sample(15),
                        Sample(19),
                        Sample(21),
                    ],
                ),
                Answer(0x0042_0810, &[Bits(0x10)]),
                Answer(0x0042_0ed0, &[Zero]),
                Answer(0x0043_96e0, &[Sample(7)]),
                Answer(0x0042_0f00, &[Sample(9)]),
                Answer(0x0042_07e0, &[At(11)]),
                Answer(
                    0x0042_0c10,
                    &[Sample(14), Sample(16), Sample(20), Sample(22)],
                ),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(11, 0x10),
                Region(17, 4),
                Set32(Member(0, 8), Zero),
                Set32(Member(11, 8), Bits(1)),
                Set32(Member(11, 0xc), At(17)),
                Set32(Member(17, 0), Zero),
                Answer(0x0043_9f90, &[Bits(8)]),
                Answer(
                    0x005d_43c0,
                    &[
                        Sample(3),
                        Sample(5),
                        Sample(8),
                        Sample(10),
                        Sample(13),
                        Sample(15),
                    ],
                ),
                Answer(0x0042_0810, &[Bits(0x10)]),
                Answer(0x0042_0ed0, &[Zero]),
                Answer(0x0043_96e0, &[Sample(7)]),
                Answer(0x0042_0f00, &[Sample(9)]),
                Answer(0x0042_07e0, &[At(11)]),
                Answer(0x0042_0c10, &[Sample(14), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_has_multi_bound_data_paths() {
    Diff::new(entry!(
        0x0056_9ae0,
        reference_streams::tesobjectrefr_invoke_has_multi_bound_data(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0043_9f90, &[Zero])],
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Bits(0x0008_0000), Bits(1)]),
                Answer(0x0043_9f90, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_1e40, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_extra_set_link_b_paths() {
    Diff::new(entry!(
        0x0056_9b40,
        reference_streams::tesobjectrefr_invoke_extra_set_link_b(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0056_53d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_e250, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_extra_set_link_c_paths() {
    Diff::new(entry!(
        0x0056_9ba0,
        reference_streams::tesobjectrefr_invoke_extra_set_link_c(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0056_53d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_e440, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_redraw_activate_ref_links_paths() {
    Diff::new(entry!(
        0x0056_a1e0,
        reference_streams::tes_object_refr_redraw_activate_ref_links(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x0056_9df0, &[Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0056_9df0, &[Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(6, 4),
                Region(5, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x0056_9df0, &[Sample(2), Sample(8)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(6, 4),
                Set32(Member(4, 4), Zero),
                Set32(Member(4, 0), At(6)),
                Answer(0x0056_9df0, &[Sample(2), Sample(8)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(6, 4),
                Region(5, 8),
                Region(10, 4),
                Region(9, 8),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(5, 4), At(9)),
                Set32(Member(5, 0), At(10)),
                Set32(Member(9, 4), Zero),
                Set32(Member(9, 0), Zero),
                Answer(0x0056_9df0, &[Sample(2), Sample(8), Sample(12)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Region(6, 4),
                Region(5, 8),
                Region(10, 4),
                Set32(Member(4, 4), At(5)),
                Set32(Member(4, 0), At(6)),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), At(10)),
                Answer(0x0056_9df0, &[Sample(2), Sample(8), Sample(12)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_eda0, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_extra_set_three_words_paths() {
    Diff::new(entry!(
        0x0056_a470,
        reference_streams::tesobjectrefr_invoke_extra_set_three_words(Ptr, u32, u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2), Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_f080, &[Sample(5)]),
            ],
            &[Arguments(&[Sample(0), Zero, Sample(2), Sample(3)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_child_cell_query_get_ref_persists_paths() {
    Diff::new(
        entry!(0x0057_5dc0, reference_streams::tes_child_cell_query_get_ref_persists(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x20)]),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0056_53d0, &[Zero]),
                Answer(0x0040_77c0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x20)]),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_d460, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x20)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_d460, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x20)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0056_53d0, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_rigid_body_gethk_max_linear_velocity_paths() {
    Diff::new(entry!(0x0057_7b50, reference_streams::bhk_rigid_body_gethk_max_linear_velocity(Ptr) -> f32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x00ca_86c0, &[Zero]),
                    Answer(0x0057_7c10, &[Sample(5)]),
                    Answer(0x0057_7bd0, &[Sample(6)]),
                    Answer(0x0057_7bf0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x00ca_86c0, &[Bits(1)]),
                    Answer(0x0046_0140, &[Sample(3)]),
                    Answer(0x0057_7bf0, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tes_object_refr_get_relevant_water_height_paths() {
    Diff::new(entry!(0x0057_b0a0, reference_streams::tes_object_refr_get_relevant_water_height(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Global(0x0101_5f5c), Sample(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 0xc),
                    Set32(Member(0, 0x64), At(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn tesworldspace_test_record_type_check_paths() {
    Diff::new(
        entry!(0x0058_8a60, reference_streams::tesworldspace_test_record_type_check(u8) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Bits(0x39)])],
            &[Arguments(&[Zero]), Answer(0x0055_48a0, &[Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn bipedanim_invoke_queue_object_init_paths() {
    Diff::new(entry!(
        0x004a_ede0,
        reference_streams::bipedanim_invoke_queue_object_init(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x0052_8cb0, &[Sample(4)]),
            Answer(0x004a_ee60, &[Sample(5)]),
            Answer(0x0044_cbf0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_set_extra_paths() {
    Diff::new(entry!(
        0x0056_8bb0,
        reference_streams::tes_object_refr_set_extra(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x005d_43c0, &[Sample(2)]),
            Answer(0x0041_1ec0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_link_paths() {
    Diff::new(
        entry!(0x0056_8e50, reference_streams::tesobjectrefr_query_extra_get_link(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_8460, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_get_map_marker_data_paths() {
    Diff::new(
        entry!(0x0056_9060, reference_streams::tes_object_refr_get_map_marker_data(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_8490, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_unnamed_b_paths() {
    Diff::new(
        entry!(0x0056_9080, reference_streams::tesobjectrefr_query_extra_get_unnamed_b(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_84c0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_invoke_extra_set_multi_bound_paths() {
    Diff::new(entry!(
        0x0056_9990,
        reference_streams::tesobjectrefr_invoke_extra_set_multi_bound(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0042_2050, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_link_a_paths() {
    Diff::new(
        entry!(0x0056_9ac0, reference_streams::tesobjectrefr_query_extra_get_link_a(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0042_1e10, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_link_b_paths() {
    Diff::new(
        entry!(0x0056_9b20, reference_streams::tesobjectrefr_query_extra_get_link_b(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_e220, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_query_extra_get_link_c_paths() {
    Diff::new(
        entry!(0x0056_9b80, reference_streams::tesobjectrefr_query_extra_get_link_c(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_e410, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tes_object_refr_is_activating_children_paths() {
    Diff::new(
        entry!(0x0056_a250, reference_streams::tes_object_refr_is_activating_children(Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x0101_2060), Sample(3)),
            Set32(Global(0x0101_2064), Sample(4)),
            Answer(0x005d_43c0, &[Sample(1)]),
            Answer(0x0041_f020, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn bhk_shape_phantom_set_transform_paths() {
    const VECTOR_SCALE: u32 = 0x011c_582c;
    const OBJECT: u32 = 8;
    const APPLY: u32 = 0x00c9_e910;
    let applied = std::rc::Rc::new(std::cell::Cell::new(0));
    let calls = applied.clone();
    Diff::new(entry!(
        0x0056_df20,
        reference_streams::bhk_shape_phantom_set_transform(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::crt::CRT)
    .family(&LEAVES)
    .translation_calls_plainly(&[0x004a_3e90])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(SEEDS)])
    .setup(move |e, c| {
        let phantom = e.mem.alloc(OBJECT + WORD);
        let object = e.mem.alloc(WORD);
        e.mem.set_u32(phantom + OBJECT, object);
        e.map(VECTOR_SCALE, WORD);
        e.set_global(VECTOR_SCALE, 0.5f32);
        let source = e.mem.alloc(13 * WORD);
        let x = if c.word(0) == 0 { 2.0 } else { -2.0 };
        for (i, value) in [1., x, 3., 4., 5., 6., 7., 8., 9., 10., 12., 14., 1.]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(source + i as u32 * WORD, value);
        }
        let calls = calls.clone();
        e.register_double(APPLY, move |e, args| {
            assert_eq!(args[0], object);
            for (i, value) in [
                1., 4., 7., 0., x, 5., 8., 0., 3., 6., 9., 0., 5., 6., 7., 0.,
            ]
            .into_iter()
            .enumerate()
            {
                assert_eq!(e.mem.f32(args[1] + i as u32 * WORD), value);
            }
            calls.set(calls.get() + 1);
            Ret::default()
        });
        vec![phantom, source]
    })
    .run()
    .assert_same();
    assert!(applied.get() > 0);
}

#[test]
fn is_magic_target_form_paths() {
    Diff::new(entry!(0x0057_6040, reference_streams::is_magic_target_form(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_invoke_block_bytes_paths() {
    Diff::new(entry!(
        0x0057_7110,
        reference_streams::tesobjectrefr_invoke_block_bytes(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0053_8f40, &[Sample(1)]),
            Answer(0x004b_4cf0, &[Sample(2), Sample(4), Sample(6)]),
            Answer(0x004a_3f10, &[Sample(3), Sample(5), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_test_block_bytes_paths() {
    Diff::new(entry!(0x0057_ab50, reference_streams::tesobjectrefr_test_block_bytes(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0085_3130, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn hk_u_float8_update_block_bytes_paths() {
    Diff::new(
        entry!(0x0057_7bd0, reference_streams::hk_u_float8_update_block_bytes(Ptr, f32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00ca_9360, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn hk_u_float8_update_block_bytes_2_paths() {
    Diff::new(entry!(
        0x0057_7c70,
        reference_streams::hk_u_float8_update_block_bytes_2(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009d_9f40, &[Sample(2)]),
            Answer(0x0046_0140, &[Sample(3)]),
            Answer(0x00ca_9360, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn tesobjectrefr_construct_paths() {
    Diff::new(entry!(0x0057_c7e0, reference_streams::tesobjectrefr_construct(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn tesobjectrefr_construct_2_paths() {
    Diff::new(entry!(0x0057_c960, reference_streams::tesobjectrefr_construct_2(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn vector_to_ni_reaches_replaced_body_getter() {
    const BODY: u32 = 0x0056_0d80;
    const CONVERT: u32 = 0x0045_8620;
    let reached = super::reached::Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0056_0d50,
        reference_streams::tesobjectrefr_invoke_vector_to_ni(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::collision::COLLISION)
    .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
    .inputs(&[Input::Of(SEEDS)])
    .setup(move |e, case| {
        let body = e.mem.alloc(0x100);
        let dest = e.mem.alloc(12);
        let replacement = case.word(0);
        e.register(0x004a_e750, |_, _| Ret::default());
        e.register(0x0045_8b20, |_, _| super::ret(0x3210_0100));
        seen.expect(
            e,
            vec![(BODY, vec![body]), (CONVERT, vec![dest, replacement])],
        );
        seen.stand_in(e, BODY, move |_, _| super::ret(replacement));
        seen.stand_in(e, CONVERT, |_, _| Ret::default());
        vec![body, dest]
    })
    .run();
    reached.check();
    report.assert_same();
}
